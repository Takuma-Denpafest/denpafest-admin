use std::collections::BTreeSet;

use jiff::civil::{Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Entity;
use crate::{
    change::Change,
    error::AppError,
    model::{BoothSession, EntityType, EventSession, Festival, FestivalDay},
    proto::denpafest::admin::v1::ErrorReason,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FestivalDayContent {
    pub date: Date,
    pub opens_at: Time,
    pub closes_at: Time,
}

impl Entity for FestivalDayContent {
    const TYPE: EntityType = EntityType::FestivalDay;

    fn name(&self) -> String {
        self.date.to_string()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let day = FestivalDay::filter_by_id(id)
            .filter(FestivalDay::fields().festival_id().eq(change.festival_id))
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(day.map(|day| (day.version, (&day).into())))
    }

    async fn check(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        if self.closes_at <= self.opens_at {
            return Err(AppError::invalid("closes_at", ErrorReason::EndsBeforeStart));
        }
        let festival = Festival::get_by_id(&mut change.tx, change.festival_id).await?;
        if i32::from(self.date.year()) != festival.year {
            return Err(AppError::invalid("date", ErrorReason::OutsideFestivalYear));
        }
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
        Ok(())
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
        Ok(())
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
        let booths = booths
            .into_iter()
            .map(|session| session.booth.into_inner().name);
        let events = events
            .into_iter()
            .map(|session| session.event.into_inner().title);
        let names: BTreeSet<_> = booths.chain(events).collect();
        Ok(names.into_iter().collect())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        FestivalDay::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl From<&FestivalDay> for FestivalDayContent {
    fn from(day: &FestivalDay) -> Self {
        Self {
            date: day.date,
            opens_at: day.opens_at,
            closes_at: day.closes_at,
        }
    }
}
