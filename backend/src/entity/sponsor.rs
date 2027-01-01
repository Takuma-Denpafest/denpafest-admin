use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Entity, check_name, check_text, parts::use_admin_image};
use crate::{
    change::Change,
    error::AppError,
    model::{EntityType, PublishStatus, Sponsor},
    proto::denpafest::admin::v1::ErrorReason,
};

const MAX_URL_CHARS: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SponsorContent {
    pub name: String,
    pub name_en: Option<String>,
    pub url: Option<String>,
    pub business: Option<String>,
    pub banner: Option<Uuid>,
    pub person_name: Option<String>,
    pub person_role: Option<String>,
    pub person_photo: Option<Uuid>,
    pub catch: Option<String>,
    pub origin: Option<String>,
    pub business_intro: Option<String>,
    pub belief: Option<String>,
    pub to_students: Option<String>,
    pub status: PublishStatus,
}

impl SponsorContent {
    /// 企業名だけの下書き
    pub fn draft(name: String) -> Self {
        Self {
            name,
            name_en: None,
            url: None,
            business: None,
            banner: None,
            person_name: None,
            person_role: None,
            person_photo: None,
            catch: None,
            origin: None,
            business_intro: None,
            belief: None,
            to_students: None,
            status: PublishStatus::Draft,
        }
    }
}

impl Entity for SponsorContent {
    const TYPE: EntityType = EntityType::Sponsor;

    fn name(&self) -> String {
        self.name.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let sponsor = Sponsor::filter_by_id(id)
            .filter(Sponsor::fields().festival_id().eq(change.festival_id))
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(sponsor.map(|sponsor| (sponsor.version, (&sponsor).into())))
    }

    fn images(&self) -> Vec<Uuid> {
        self.banner.into_iter().chain(self.person_photo).collect()
    }

    fn drop_missing_images(&mut self, existing: &HashSet<Uuid>) {
        for image in [&mut self.banner, &mut self.person_photo] {
            *image = image.filter(|id| existing.contains(id));
        }
    }

    async fn check(&self, change: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        check_name("name", &self.name)?;
        for (field, line) in [
            ("name_en", &self.name_en),
            ("person_name", &self.person_name),
            ("person_role", &self.person_role),
            ("catch", &self.catch),
        ] {
            if let Some(line) = line {
                check_name(field, line)?;
            }
        }
        for (field, text) in [
            ("business", &self.business),
            ("origin", &self.origin),
            ("business_intro", &self.business_intro),
            ("belief", &self.belief),
            ("to_students", &self.to_students),
        ] {
            check_text(field, text.as_deref())?;
        }
        if let Some(url) = &self.url {
            check_url(url)?;
        }
        for (field, image) in [
            ("banner_image_id", self.banner),
            ("person_photo_id", self.person_photo),
        ] {
            if let Some(id) = image {
                use_admin_image(change, field, id).await?;
            }
        }
        Ok(())
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let last = Sponsor::filter_by_festival_id(change.festival_id)
            .order_by(Sponsor::fields().position().desc())
            .first()
            .exec(&mut change.tx)
            .await?;
        toasty::create!(Sponsor {
            id: id,
            version: change.version,
            festival_id: change.festival_id,
            name: &self.name,
            name_en: self.name_en.clone(),
            url: self.url.clone(),
            business: self.business.clone(),
            banner_image_id: self.banner,
            person_name: self.person_name.clone(),
            person_role: self.person_role.clone(),
            person_photo_id: self.person_photo,
            catch: self.catch.clone(),
            origin: self.origin.clone(),
            business_intro: self.business_intro.clone(),
            belief: self.belief.clone(),
            to_students: self.to_students.clone(),
            status: self.status,
            position: last.map_or(0, |last| last.position + 1),
        })
        .exec(&mut change.tx)
        .await?;
        Ok(())
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Sponsor::filter_by_id(id)
            .update()
            .version(change.version)
            .name(&self.name)
            .name_en(self.name_en.clone())
            .url(self.url.clone())
            .business(self.business.clone())
            .banner_image_id(self.banner)
            .person_name(self.person_name.clone())
            .person_role(self.person_role.clone())
            .person_photo_id(self.person_photo)
            .catch(self.catch.clone())
            .origin(self.origin.clone())
            .business_intro(self.business_intro.clone())
            .belief(self.belief.clone())
            .to_students(self.to_students.clone())
            .status(self.status)
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }

    async fn used_by(&self, _: &mut Change<'_>, _: Uuid) -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Sponsor::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

/// 公開する側でリンクになるので、Webのアドレスだけを受け付ける。
fn check_url(url: &str) -> Result<(), AppError> {
    let reason = if url.chars().count() > MAX_URL_CHARS {
        ErrorReason::TooLong
    } else if url.contains(|c: char| c.is_whitespace() || c.is_control())
        || !["https://", "http://"].iter().any(|scheme| {
            url.strip_prefix(scheme)
                .is_some_and(|rest| !rest.is_empty())
        })
    {
        ErrorReason::InvalidValue
    } else {
        return Ok(());
    };
    Err(AppError::invalid("url", reason))
}

impl From<&Sponsor> for SponsorContent {
    fn from(sponsor: &Sponsor) -> Self {
        Self {
            name: sponsor.name.clone(),
            name_en: sponsor.name_en.clone(),
            url: sponsor.url.clone(),
            business: sponsor.business.clone(),
            banner: sponsor.banner_image_id,
            person_name: sponsor.person_name.clone(),
            person_role: sponsor.person_role.clone(),
            person_photo: sponsor.person_photo_id,
            catch: sponsor.catch.clone(),
            origin: sponsor.origin.clone(),
            business_intro: sponsor.business_intro.clone(),
            belief: sponsor.belief.clone(),
            to_students: sponsor.to_students.clone(),
            status: sponsor.status,
        }
    }
}
