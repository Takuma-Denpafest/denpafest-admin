use std::collections::BTreeSet;

use jiff::civil::{Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Entity, check_name, parts::check_year};
use crate::{
    change::Change,
    error::AppError,
    model::{
        BoothSession, BusRoute, BusTrip, EntityType, EventSession, FestivalDay, TimetableItem,
    },
    proto::denpafest::admin::v1::ErrorReason,
};

const MAX_TIMETABLE_ITEMS: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FestivalDayContent {
    pub date: Date,
    pub opens_at: Time,
    pub closes_at: Time,
    /// 早い順。タイムテーブルを扱う前の監査ログにはない
    #[serde(default)]
    pub timetable: Vec<TimetableItemContent>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TimetableItemContent {
    pub starts_at: Time,
    pub label: String,
    /// `#rrggbb`
    pub color: String,
}

impl FestivalDayContent {
    fn check_timetable(&self) -> Result<(), AppError> {
        if self.timetable.len() > MAX_TIMETABLE_ITEMS {
            return Err(AppError::invalid("timetable", ErrorReason::TooLong));
        }
        for (i, item) in self.timetable.iter().enumerate() {
            check_name(&format!("timetable.{i}.label"), &item.label)?;
            let hex = item.color.strip_prefix('#').unwrap_or_default();
            if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                let field = format!("timetable.{i}.color");
                return Err(AppError::invalid(field, ErrorReason::InvalidValue));
            }
        }
        Ok(())
    }

    async fn insert_timetable(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        for item in &self.timetable {
            toasty::create!(TimetableItem {
                id: Uuid::now_v7(),
                festival_day_id: id,
                starts_at: item.starts_at,
                label: &item.label,
                color: &item.color,
            })
            .exec(&mut change.tx)
            .await?;
        }
        Ok(())
    }

    async fn remove_timetable(change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        TimetableItem::filter_by_festival_day_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl Entity for FestivalDayContent {
    const TYPE: EntityType = EntityType::FestivalDay;

    fn name(&self) -> String {
        self.date.to_string()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let day = FestivalDay::filter_by_id(id)
            .filter(FestivalDay::fields().festival_id().eq(change.festival_id))
            .include(FestivalDay::fields().timetable())
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(day.map(|day| (day.version, (&day).into())))
    }

    async fn check(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        if self.closes_at <= self.opens_at {
            return Err(AppError::invalid("closes_at", ErrorReason::EndsBeforeStart));
        }
        self.check_timetable()?;
        check_year(change, "date", self.date).await?;
        let same_date = FestivalDay::filter_by_festival_id(change.festival_id)
            .filter(FestivalDay::fields().date().eq(self.date))
            .filter(FestivalDay::fields().id().ne(id))
            .first()
            .exec(&mut change.tx)
            .await?;
        if same_date.is_some() {
            return Err(AppError::invalid("date", ErrorReason::AlreadyExists));
        }
        Ok(())
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        toasty::create!(FestivalDay {
            id: id,
            version: change.version,
            festival_id: change.festival_id,
            date: self.date,
            opens_at: self.opens_at,
            closes_at: self.closes_at,
        })
        .exec(&mut change.tx)
        .await?;
        self.insert_timetable(change, id).await
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let mut day = FestivalDay::get_by_id(&mut change.tx, id).await?;
        day.update()
            .version(change.version)
            .date(self.date)
            .opens_at(self.opens_at)
            .closes_at(self.closes_at)
            .exec(&mut change.tx)
            .await?;
        change.changed_days.push(id);
        Self::remove_timetable(change, id).await?;
        self.insert_timetable(change, id).await
    }

    async fn used_by(&self, change: &mut Change<'_>, id: Uuid) -> Result<Vec<String>, AppError> {
        let booths = BoothSession::filter_by_festival_day_id(id)
            .include(BoothSession::fields().booth())
            .exec(&mut change.tx)
            .await?;
        let events = EventSession::filter_by_festival_day_id(id)
            .include(EventSession::fields().event())
            .exec(&mut change.tx)
            .await?;
        let bus = BusTrip::filter_by_festival_day_id(id)
            .first()
            .exec(&mut change.tx)
            .await?;
        let bus = match bus {
            Some(trip) => Some(
                BusRoute::get_by_id(&mut change.tx, trip.bus_route_id)
                    .await?
                    .name,
            ),
            None => None,
        };
        let booths = booths
            .into_iter()
            .map(|session| session.booth.into_inner().name);
        let events = events
            .into_iter()
            .map(|session| session.event.into_inner().title);
        let names: BTreeSet<_> = booths.chain(events).chain(bus).collect();
        Ok(names.into_iter().collect())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Self::remove_timetable(change, id).await?;
        FestivalDay::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

/// `timetable` を読み込んだ開催日から作る。
impl From<&FestivalDay> for FestivalDayContent {
    fn from(day: &FestivalDay) -> Self {
        let mut timetable: Vec<_> = day
            .timetable
            .get()
            .iter()
            .map(|item| TimetableItemContent {
                starts_at: item.starts_at,
                label: item.label.clone(),
                color: item.color.clone(),
            })
            .collect();
        timetable.sort_unstable();
        Self {
            date: day.date,
            opens_at: day.opens_at,
            closes_at: day.closes_at,
            timetable,
        }
    }
}
