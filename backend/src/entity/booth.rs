use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    Entity, SessionContent, check_name, check_text,
    parts::{
        check_festival_days, check_images, check_location, check_sessions, owner, sorted_images,
        use_image, use_images,
    },
};
use crate::{
    change::Change,
    error::AppError,
    model::{
        Booth, BoothImage, BoothSession, EntityType, MenuItem, OrganizationType, PublishStatus,
    },
    proto::denpafest::admin::v1::ErrorReason,
};

const MAX_MENU_ITEMS: usize = 100;
const MAX_PRICE: i32 = 1_000_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoothContent {
    pub organization_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub location_id: Option<Uuid>,
    pub status: PublishStatus,
    pub sessions: Vec<SessionContent>,
    pub menu: Vec<MenuItemContent>,
    /// 先頭が代表の写真。写真を扱う前の監査ログにはない
    #[serde(default)]
    pub images: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuItemContent {
    pub name: String,
    pub price: i32,
    pub description: Option<String>,
    #[serde(default)]
    pub image: Option<Uuid>,
}

impl BoothContent {
    /// 名前だけの下書き
    pub fn draft(organization_id: Uuid, name: String) -> Self {
        Self {
            organization_id,
            name,
            description: None,
            location_id: None,
            status: PublishStatus::Draft,
            sessions: Vec::new(),
            menu: Vec::new(),
            images: Vec::new(),
        }
    }

    fn check_values(&self) -> Result<(), AppError> {
        check_name("name", &self.name)?;
        check_text("description", self.description.as_deref())?;
        check_sessions(&self.sessions)?;
        if self.menu.len() > MAX_MENU_ITEMS {
            return Err(AppError::invalid("menu", ErrorReason::TooLong));
        }
        for (i, item) in self.menu.iter().enumerate() {
            check_name(&format!("menu.{i}.name"), &item.name)?;
            check_text(
                &format!("menu.{i}.description"),
                item.description.as_deref(),
            )?;
            if !(0..=MAX_PRICE).contains(&item.price) {
                let field = format!("menu.{i}.price");
                return Err(AppError::invalid(field, ErrorReason::InvalidValue));
            }
        }
        check_images(&self.images)?;
        if self.status == PublishStatus::Published && self.sessions.is_empty() {
            return Err(AppError::invalid("sessions", ErrorReason::Required));
        }
        Ok(())
    }

    /// 年度の中にない参照先を探す。
    async fn check_references(&self, change: &mut Change<'_>) -> Result<(), AppError> {
        let owner = owner(change, self.organization_id).await?;
        if owner.org_type == OrganizationType::NoBooth {
            return Err(AppError::invalid(
                "organization_id",
                ErrorReason::InvalidValue,
            ));
        }
        check_location(change, self.location_id).await?;
        check_festival_days(change, &self.sessions).await?;
        use_images(change, self.organization_id, &self.images).await?;
        for (i, item) in self.menu.iter().enumerate() {
            if let Some(id) = item.image {
                let field = format!("menu.{i}.image_id");
                use_image(change, self.organization_id, field, id).await?;
            }
        }
        Ok(())
    }

    async fn insert_children(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        for session in &self.sessions {
            toasty::create!(BoothSession {
                id: Uuid::now_v7(),
                booth_id: id,
                festival_day_id: session.festival_day_id,
                starts_at: session.starts_at,
                ends_at: session.ends_at,
            })
            .exec(&mut change.tx)
            .await?;
        }
        for (position, item) in (0..).zip(&self.menu) {
            toasty::create!(MenuItem {
                id: Uuid::now_v7(),
                booth_id: id,
                name: &item.name,
                price: item.price,
                description: item.description.clone(),
                image_id: item.image,
                position: position,
            })
            .exec(&mut change.tx)
            .await?;
        }
        for (position, image_id) in (0..).zip(&self.images) {
            toasty::create!(BoothImage {
                id: Uuid::now_v7(),
                booth_id: id,
                image_id: *image_id,
                position: position,
            })
            .exec(&mut change.tx)
            .await?;
        }
        Ok(())
    }

    async fn remove_children(change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        BoothSession::filter_by_booth_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        BoothImage::filter_by_booth_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        MenuItem::filter_by_booth_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl Entity for BoothContent {
    const TYPE: EntityType = EntityType::Booth;

    fn name(&self) -> String {
        self.name.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let booth = Booth::filter_by_id(id)
            .filter(
                Booth::fields()
                    .organization()
                    .festival_id()
                    .eq(change.festival_id),
            )
            .include(Booth::fields().sessions().festival_day())
            .include(Booth::fields().menu())
            .include(Booth::fields().images())
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(booth.map(|booth| (booth.version, (&booth).into())))
    }

    fn keep_restricted(&mut self, current: &Self) {
        self.location_id = current.location_id;
    }

    fn images(&self) -> Vec<Uuid> {
        let menu = self.menu.iter().filter_map(|item| item.image);
        self.images.iter().copied().chain(menu).collect()
    }

    fn drop_missing_images(&mut self, existing: &HashSet<Uuid>) {
        self.images.retain(|id| existing.contains(id));
        for item in &mut self.menu {
            item.image = item.image.filter(|id| existing.contains(id));
        }
    }

    async fn check(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        self.check_values()?;
        self.check_references(change).await?;
        // 追加だけでなく、削除した出展を戻すときにも起こる。
        let current = Booth::filter_by_organization_id(self.organization_id)
            .first()
            .exec(&mut change.tx)
            .await?;
        match current {
            Some(booth) if booth.id != id => Err(AppError::BoothExists { name: booth.name }),
            _ => Ok(()),
        }
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let last = Booth::filter(
            Booth::fields()
                .organization()
                .festival_id()
                .eq(change.festival_id),
        )
        .order_by(Booth::fields().position().desc())
        .first()
        .exec(&mut change.tx)
        .await?;
        toasty::create!(Booth {
            id: id,
            version: change.version,
            organization_id: self.organization_id,
            location_id: self.location_id,
            name: &self.name,
            description: self.description.clone(),
            status: self.status,
            position: last.map_or(0, |last| last.position + 1),
        })
        .exec(&mut change.tx)
        .await?;
        self.insert_children(change, id).await
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let mut booth = Booth::get_by_id(&mut change.tx, id).await?;
        booth
            .update()
            .version(change.version)
            .name(&self.name)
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
        Booth::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

/// `sessions`（開催日も）と `menu` を読み込んだ出展から作る。
impl From<&Booth> for BoothContent {
    fn from(booth: &Booth) -> Self {
        let sessions = booth.sessions.get().iter().map(|session| {
            let content = SessionContent {
                festival_day_id: session.festival_day_id,
                starts_at: session.starts_at,
                ends_at: session.ends_at,
            };
            (session.festival_day.get().date, content)
        });
        let mut menu: Vec<_> = booth.menu.get().iter().collect();
        menu.sort_by_key(|item| item.position);
        let images = booth.images.get().iter();
        Self {
            organization_id: booth.organization_id,
            name: booth.name.clone(),
            description: booth.description.clone(),
            location_id: booth.location_id,
            status: booth.status,
            sessions: SessionContent::sorted(sessions),
            images: sorted_images(images.map(|image| (image.position, image.image_id))),
            menu: menu
                .into_iter()
                .map(|item| MenuItemContent {
                    name: item.name.clone(),
                    price: item.price,
                    description: item.description.clone(),
                    image: item.image_id,
                })
                .collect(),
        }
    }
}
