use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    Entity, SessionContent, check_name, check_text,
    parts::{
        check_festival_days, check_images, check_location, check_sessions, owner, sorted_images,
        use_images,
    },
};
use crate::{
    change::Change,
    error::AppError,
    model::{EntityType, Event, EventImage, EventSession, PublishStatus},
    proto::denpafest::admin::v1::ErrorReason,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventContent {
    pub organization_id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub location_id: Option<Uuid>,
    pub status: PublishStatus,
    pub sessions: Vec<SessionContent>,
    /// 先頭が代表の写真
    pub images: Vec<Uuid>,
}

impl EventContent {
    /// 企画名だけの下書き
    pub fn draft(organization_id: Uuid, title: String) -> Self {
        Self {
            organization_id,
            title,
            description: None,
            location_id: None,
            status: PublishStatus::Draft,
            sessions: Vec::new(),
            images: Vec::new(),
        }
    }

    async fn insert_children(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        for session in &self.sessions {
            toasty::create!(EventSession {
                id: Uuid::now_v7(),
                event_id: id,
                festival_day_id: session.festival_day_id,
                starts_at: session.starts_at,
                ends_at: session.ends_at,
            })
            .exec(&mut change.tx)
            .await?;
        }
        for (position, image_id) in (0..).zip(&self.images) {
            toasty::create!(EventImage {
                id: Uuid::now_v7(),
                event_id: id,
                image_id: *image_id,
                position: position,
            })
            .exec(&mut change.tx)
            .await?;
        }
        Ok(())
    }

    async fn remove_children(change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        EventSession::filter_by_event_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        EventImage::filter_by_event_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl Entity for EventContent {
    const TYPE: EntityType = EntityType::Event;

    fn name(&self) -> String {
        self.title.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let event = Event::filter_by_id(id)
            .filter(
                Event::fields()
                    .organization()
                    .festival_id()
                    .eq(change.festival_id),
            )
            .include(Event::fields().sessions().festival_day())
            .include(Event::fields().images())
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(event.map(|event| (event.version, (&event).into())))
    }

    fn keep_restricted(&mut self, current: &Self) {
        self.location_id = current.location_id;
    }

    fn images(&self) -> Vec<Uuid> {
        self.images.clone()
    }

    fn drop_missing_images(&mut self, existing: &HashSet<Uuid>) {
        self.images.retain(|id| existing.contains(id));
    }

    async fn check(&self, change: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        check_name("title", &self.title)?;
        check_text("description", self.description.as_deref())?;
        check_sessions(&self.sessions)?;
        check_images(&self.images)?;
        if self.status == PublishStatus::Published && self.sessions.is_empty() {
            return Err(AppError::invalid("sessions", ErrorReason::Required));
        }
        owner(change, self.organization_id).await?;
        check_location(change, self.location_id).await?;
        check_festival_days(change, &self.sessions).await?;
        use_images(change, self.organization_id, &self.images).await
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        toasty::create!(Event {
            id: id,
            version: change.version,
            organization_id: self.organization_id,
            location_id: self.location_id,
            title: &self.title,
            description: self.description.clone(),
            status: self.status,
        })
        .exec(&mut change.tx)
        .await?;
        self.insert_children(change, id).await
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let mut event = Event::get_by_id(&mut change.tx, id).await?;
        event
            .update()
            .version(change.version)
            .title(&self.title)
            .description(self.description.clone())
            .location_id(self.location_id)
            .status(self.status)
            .exec(&mut change.tx)
            .await?;
        Self::remove_children(change, id).await?;
        self.insert_children(change, id).await
    }

    async fn used_by(&self, _: &mut Change<'_>, _: Uuid) -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Self::remove_children(change, id).await?;
        Event::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

/// `sessions`（開催日も）と `images` を読み込んだ企画から作る。
impl From<&Event> for EventContent {
    fn from(event: &Event) -> Self {
        let sessions = event.sessions.get().iter().map(|session| {
            let content = SessionContent {
                festival_day_id: session.festival_day_id,
                starts_at: session.starts_at,
                ends_at: session.ends_at,
            };
            (session.festival_day.get().date, content)
        });
        let images = event.images.get().iter();
        Self {
            organization_id: event.organization_id,
            title: event.title.clone(),
            description: event.description.clone(),
            location_id: event.location_id,
            status: event.status,
            sessions: SessionContent::sorted(sessions),
            images: sorted_images(images.map(|image| (image.position, image.image_id))),
        }
    }
}
