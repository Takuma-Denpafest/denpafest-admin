mod auth;
mod credential;
mod organization;
mod status;

use std::sync::Arc;

use connectrpc::Router;
use uuid::Uuid;

use crate::{
    access::Access, error::AppError, model, proto::denpafest::admin::v1 as pb, secret::SecretKey,
};

/// すべてのRPCをまとめる。
pub fn router(access: &Access, secret: &SecretKey) -> Router {
    Router::new()
        .add_service(Arc::new(status::Status {
            access: access.clone(),
        }))
        .add_service(Arc::new(auth::Auth::new(access.clone(), secret.clone())))
        .add_service(Arc::new(organization::Organizations {
            access: access.clone(),
            secret: secret.clone(),
        }))
        .add_service(Arc::new(credential::Credentials {
            access: access.clone(),
            secret: secret.clone(),
        }))
}

fn parse_id(field: &'static str, value: &str) -> Result<Uuid, AppError> {
    value.parse().map_err(|_| AppError::InvalidInput {
        field,
        reason: pb::ErrorReason::InvalidValue,
    })
}

/// 一覧の並び。Toastyは関連先の列で並べ替えられないので、読み込んでから並べる。
fn by_name(a: &model::Credential, b: &model::Credential) -> std::cmp::Ordering {
    a.organization.get().name.cmp(&b.organization.get().name)
}

impl From<&model::Organization> for pb::Organization {
    fn from(organization: &model::Organization) -> Self {
        Self {
            id: organization.id.to_string(),
            name: organization.name.clone(),
            r#type: pb::OrganizationType::from(organization.org_type).into(),
            ..Default::default()
        }
    }
}

impl From<model::OrganizationType> for pb::OrganizationType {
    fn from(org_type: model::OrganizationType) -> Self {
        match org_type {
            model::OrganizationType::Commercial => Self::Commercial,
            model::OrganizationType::NonCommercial => Self::NonCommercial,
            model::OrganizationType::Admin => Self::Admin,
            model::OrganizationType::NoBooth => Self::NoBooth,
        }
    }
}
