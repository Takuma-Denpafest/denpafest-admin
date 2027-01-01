use std::collections::HashSet;

use jiff::civil::{Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Entity, check_name};
use crate::{
    change::Change,
    error::AppError,
    model::{BusDirection, BusRoute, BusTrip, EntityType, FestivalDay},
    proto::denpafest::admin::v1::ErrorReason,
};

const MIN_STOPS: usize = 2;
const MAX_STOPS: usize = 20;
const MAX_TRIPS: usize = 200;

/// バスの路線。対象のIDには年度のIDを使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusContent {
    pub name: String,
    /// 往路
    pub outbound: BusDirectionContent,
    /// 復路
    pub inbound: BusDirectionContent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusDirectionContent {
    /// 通る順
    pub stops: Vec<String>,
    /// 発車の早い順
    pub trips: Vec<BusTripContent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BusTripContent {
    pub festival_day_id: Uuid,
    /// 停留所と同じ順、同じ数
    pub times: Vec<Time>,
}

impl BusContent {
    fn directions(&self) -> [(&'static str, BusDirection, &BusDirectionContent); 2] {
        [
            ("outbound", BusDirection::Outbound, &self.outbound),
            ("inbound", BusDirection::Inbound, &self.inbound),
        ]
    }

    async fn insert_trips(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        for (_, direction, content) in self.directions() {
            for trip in &content.trips {
                toasty::create!(BusTrip {
                    id: Uuid::now_v7(),
                    bus_route_id: id,
                    festival_day_id: trip.festival_day_id,
                    direction: direction,
                    times: trip.times.clone(),
                })
                .exec(&mut change.tx)
                .await?;
            }
        }
        Ok(())
    }

    async fn remove_trips(change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        BusTrip::filter_by_bus_route_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl BusDirectionContent {
    fn check(&self, name: &str) -> Result<(), AppError> {
        let fail =
            |field: String, reason| Err(AppError::invalid(format!("{name}.{field}"), reason));
        if self.stops.len() > MAX_STOPS {
            return fail("stops".to_owned(), ErrorReason::TooLong);
        }
        for (i, stop) in self.stops.iter().enumerate() {
            check_name(&format!("{name}.stops.{i}"), stop)?;
        }
        if self.stops.len() < MIN_STOPS {
            return fail("stops".to_owned(), ErrorReason::Required);
        }
        if self.trips.len() > MAX_TRIPS {
            return fail("trips".to_owned(), ErrorReason::TooLong);
        }
        for (i, trip) in self.trips.iter().enumerate() {
            if trip.times.is_empty() || trip.times.len() != self.stops.len() {
                return fail(format!("trips.{i}.times"), ErrorReason::InvalidValue);
            }
            if let Some(j) = trip.times.windows(2).position(|pair| pair[1] < pair[0]) {
                let field = format!("trips.{i}.times.{}", j + 1);
                return fail(field, ErrorReason::BeforePreviousStop);
            }
        }
        Ok(())
    }

    fn sorted(stops: &[String], trips: impl Iterator<Item = (Date, BusTripContent)>) -> Self {
        let mut trips: Vec<_> = trips.collect();
        trips.sort_by(|(a_date, a), (b_date, b)| (a_date, &a.times).cmp(&(b_date, &b.times)));
        Self {
            stops: stops.to_vec(),
            trips: trips.into_iter().map(|(_, trip)| trip).collect(),
        }
    }
}

impl Entity for BusContent {
    const TYPE: EntityType = EntityType::Bus;

    fn name(&self) -> String {
        self.name.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        if id != change.festival_id {
            return Ok(None);
        }
        let route = BusRoute::filter_by_id(id)
            .include(BusRoute::fields().trips().festival_day())
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(route.map(|route| (route.version, (&route).into())))
    }

    async fn check(&self, change: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        check_name("name", &self.name)?;
        for (name, _, content) in self.directions() {
            content.check(name)?;
        }
        let days: HashSet<_> = FestivalDay::filter_by_festival_id(change.festival_id)
            .exec(&mut change.tx)
            .await?
            .into_iter()
            .map(|day| day.id)
            .collect();
        for (name, _, content) in self.directions() {
            for (i, trip) in content.trips.iter().enumerate() {
                if !days.contains(&trip.festival_day_id) {
                    let field = format!("{name}.trips.{i}.festival_day_id");
                    return Err(change.missing(field, trip.festival_day_id).await);
                }
            }
        }
        Ok(())
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        toasty::create!(BusRoute {
            id: id,
            version: change.version,
            name: &self.name,
            outbound_stops: self.outbound.stops.clone(),
            inbound_stops: self.inbound.stops.clone(),
        })
        .exec(&mut change.tx)
        .await?;
        self.insert_trips(change, id).await
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        BusRoute::filter_by_id(id)
            .update()
            .version(change.version)
            .name(&self.name)
            .outbound_stops(self.outbound.stops.clone())
            .inbound_stops(self.inbound.stops.clone())
            .exec(&mut change.tx)
            .await?;
        Self::remove_trips(change, id).await?;
        self.insert_trips(change, id).await
    }

    async fn used_by(&self, _: &mut Change<'_>, _: Uuid) -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Self::remove_trips(change, id).await?;
        BusRoute::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

/// `trips`（開催日も）を読み込んだ路線から作る。
impl From<&BusRoute> for BusContent {
    fn from(route: &BusRoute) -> Self {
        let direction = |direction: BusDirection, stops: &[String]| {
            let trips = route.trips.get().iter();
            let trips = trips
                .filter(|trip| trip.direction == direction)
                .map(|trip| {
                    let content = BusTripContent {
                        festival_day_id: trip.festival_day_id,
                        times: trip.times.clone(),
                    };
                    (trip.festival_day.get().date, content)
                });
            BusDirectionContent::sorted(stops, trips)
        };
        Self {
            name: route.name.clone(),
            outbound: direction(BusDirection::Outbound, &route.outbound_stops),
            inbound: direction(BusDirection::Inbound, &route.inbound_stops),
        }
    }
}
