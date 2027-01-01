use std::collections::HashSet;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    Entity, check_name, check_text,
    parts::{check_images, owner, sorted_images, use_images},
};
use crate::{
    change::Change,
    error::AppError,
    model::{AuditLog, EntityType, News, NewsImage, PublishStatus},
    proto::denpafest::admin::v1::ErrorReason,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsContent {
    pub organization_id: Uuid,
    pub title: String,
    pub body: Option<String>,
    pub important: bool,
    pub status: PublishStatus,
    /// 先頭が代表の写真
    pub images: Vec<Uuid>,
}

impl NewsContent {
    /// 見出しだけの下書き
    pub fn draft(organization_id: Uuid, title: String) -> Self {
        Self {
            organization_id,
            title,
            body: None,
            important: false,
            status: PublishStatus::Draft,
            images: Vec::new(),
        }
    }

    async fn insert_images(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        for (position, image_id) in (0..).zip(&self.images) {
            toasty::create!(NewsImage {
                id: Uuid::now_v7(),
                news_id: id,
                image_id: *image_id,
                position: position,
            })
            .exec(&mut change.tx)
            .await?;
        }
        Ok(())
    }

    async fn remove_images(change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        NewsImage::filter_by_news_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl Entity for NewsContent {
    const TYPE: EntityType = EntityType::News;

    fn name(&self) -> String {
        self.title.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let news = News::filter_by_id(id)
            .filter(
                News::fields()
                    .organization()
                    .festival_id()
                    .eq(change.festival_id),
            )
            .include(News::fields().images())
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(news.map(|news| (news.version, (&news).into())))
    }

    fn keep_restricted(&mut self, current: &Self) {
        self.important = current.important;
    }

    fn images(&self) -> Vec<Uuid> {
        self.images.clone()
    }

    fn drop_missing_images(&mut self, existing: &HashSet<Uuid>) {
        self.images.retain(|id| existing.contains(id));
    }

    async fn check(&self, change: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        check_name("title", &self.title)?;
        check_text("body", self.body.as_deref())?;
        check_images(&self.images)?;
        if self.status == PublishStatus::Published && self.body.is_none() {
            return Err(AppError::invalid("body", ErrorReason::Required));
        }
        owner(change, self.organization_id).await?;
        use_images(change, self.organization_id, &self.images).await
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let now = Timestamp::now();
        // 削除したものを戻すときは、初めに作った日時のままにする。
        let first = AuditLog::filter_by_entity_id(id)
            .order_by(AuditLog::fields().id().asc())
            .first()
            .exec(&mut change.tx)
            .await?;
        toasty::create!(News {
            id: id,
            version: change.version,
            organization_id: self.organization_id,
            title: &self.title,
            body: self.body.clone(),
            important: self.important,
            status: self.status,
            created_at: first.map_or(now, |log| log.occurred_at),
            updated_at: now,
        })
        .exec(&mut change.tx)
        .await?;
        self.insert_images(change, id).await
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let mut news = News::get_by_id(&mut change.tx, id).await?;
        news.update()
            .version(change.version)
            .title(&self.title)
            .body(self.body.clone())
            .important(self.important)
            .status(self.status)
            .updated_at(Timestamp::now())
            .exec(&mut change.tx)
            .await?;
        Self::remove_images(change, id).await?;
        self.insert_images(change, id).await
    }

    async fn used_by(&self, _: &mut Change<'_>, _: Uuid) -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Self::remove_images(change, id).await?;
        News::filter_by_id(id).delete().exec(&mut change.tx).await?;
        Ok(())
    }
}

/// `images` を読み込んだお知らせから作る。
impl From<&News> for NewsContent {
    fn from(news: &News) -> Self {
        let images = news.images.get().iter();
        Self {
            organization_id: news.organization_id,
            title: news.title.clone(),
            body: news.body.clone(),
            important: news.important,
            status: news.status,
            images: sorted_images(images.map(|image| (image.position, image.image_id))),
        }
    }
}
