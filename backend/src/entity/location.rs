use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Entity, check_name};
use crate::{
    change::Change,
    error::AppError,
    model::{Booth, EntityType, Event, Karaoke, Location},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocationContent {
    pub name: String,
}

impl Entity for LocationContent {
    const TYPE: EntityType = EntityType::Location;

    fn name(&self) -> String {
        self.name.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let location = Location::filter_by_id(id)
            .filter(Location::fields().festival_id().eq(change.festival_id))
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(location.map(|location| (location.version, (&location).into())))
    }

    async fn check(&self, _: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        check_name("name", &self.name)
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let last = Location::filter_by_festival_id(change.festival_id)
            .order_by(Location::fields().position().desc())
            .first()
            .exec(&mut change.tx)
            .await?;
        toasty::create!(Location {
            id: id,
            version: change.version,
            festival_id: change.festival_id,
            name: &self.name,
            position: last.map_or(0, |last| last.position + 1),
        })
        .exec(&mut change.tx)
        .await?;
        Ok(())
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let mut location = Location::get_by_id(&mut change.tx, id).await?;
        location
            .update()
            .version(change.version)
            .name(&self.name)
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }

    async fn used_by(&self, change: &mut Change<'_>, id: Uuid) -> Result<Vec<String>, AppError> {
        let booths = Booth::filter(Booth::fields().location_id().eq(id))
            .exec(&mut change.tx)
            .await?;
        let events = Event::filter(Event::fields().location_id().eq(id))
            .exec(&mut change.tx)
            .await?;
        let karaoke = Karaoke::filter(Karaoke::fields().location_id().eq(id))
            .first()
            .exec(&mut change.tx)
            .await?;
        let booths = booths.into_iter().map(|booth| booth.name);
        Ok(booths
            .chain(events.into_iter().map(|event| event.title))
            .chain(karaoke.map(|karaoke| karaoke.title))
            .collect())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Location::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl From<&Location> for LocationContent {
    fn from(location: &Location) -> Self {
        Self {
            name: location.name.clone(),
        }
    }
}
