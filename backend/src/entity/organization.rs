use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Entity, check_name};
use crate::{
    change::Change,
    credential,
    error::AppError,
    model::{
        Booth, Credential, EntityType, Event, Karaoke, LoginSession, News, Organization,
        OrganizationType,
    },
    proto::denpafest::admin::v1::ErrorReason,
};

/// 団体。パスワードは監査ログに残さないので、復元したときは新しく発行する。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrganizationContent {
    pub name: String,
    pub org_type: OrganizationType,
}

impl Entity for OrganizationContent {
    const TYPE: EntityType = EntityType::Organization;

    fn name(&self) -> String {
        self.name.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        let organization = Organization::filter_by_id(id)
            .filter(Organization::fields().festival_id().eq(change.festival_id))
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(organization.map(|organization| (organization.version, (&organization).into())))
    }

    fn keep_restricted(&mut self, current: &Self) {
        self.org_type = current.org_type;
    }

    async fn check(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        check_name("name", &self.name)?;
        // 実行委員会は年度に1つで、年度と一緒に作る。ほかの団体との間で種類は変えられない。
        let current = Self::load(change, id).await?.map(|(_, content)| content);
        let was_admin = current.is_some_and(|c| c.org_type == OrganizationType::Admin);
        if was_admin != (self.org_type == OrganizationType::Admin) {
            return Err(AppError::invalid("type", ErrorReason::InvalidValue));
        }
        if self.org_type == OrganizationType::NoBooth {
            let booth = Booth::filter_by_organization_id(id)
                .first()
                .exec(&mut change.tx)
                .await?;
            if let Some(booth) = booth {
                let used_by = vec![booth.name];
                return Err(AppError::InUse { used_by });
            }
        }
        Ok(())
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let (credential_id, _) = credential::issue(&mut change.tx, &change.secret).await?;
        toasty::create!(Organization {
            id: id,
            version: change.version,
            festival_id: change.festival_id,
            credential_id: credential_id,
            name: &self.name,
            org_type: self.org_type,
        })
        .exec(&mut change.tx)
        .await?;
        Ok(())
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        let mut organization = Organization::get_by_id(&mut change.tx, id).await?;
        organization
            .update()
            .version(change.version)
            .name(&self.name)
            .org_type(self.org_type)
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }

    async fn used_by(&self, change: &mut Change<'_>, id: Uuid) -> Result<Vec<String>, AppError> {
        let booth = Booth::filter_by_organization_id(id)
            .first()
            .exec(&mut change.tx)
            .await?;
        let events = Event::filter_by_organization_id(id)
            .exec(&mut change.tx)
            .await?;
        let news = News::filter_by_organization_id(id)
            .exec(&mut change.tx)
            .await?;
        let karaoke = Karaoke::filter_by_organization_id(id)
            .first()
            .exec(&mut change.tx)
            .await?;
        let booth = booth.into_iter().map(|booth| booth.name);
        let events = events.into_iter().map(|event| event.title);
        Ok(booth
            .chain(events)
            .chain(news.into_iter().map(|news| news.title))
            .chain(karaoke.map(|karaoke| karaoke.title))
            .collect())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        // 実行委員会を消すと、だれも入れなくなる。
        if self.org_type == OrganizationType::Admin {
            return Err(AppError::PermissionDenied);
        }
        let organization = Organization::get_by_id(&mut change.tx, id).await?;
        LoginSession::filter_by_credential_id(organization.credential_id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Organization::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Credential::filter_by_id(organization.credential_id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl From<&Organization> for OrganizationContent {
    fn from(organization: &Organization) -> Self {
        Self {
            name: organization.name.clone(),
            org_type: organization.org_type,
        }
    }
}
