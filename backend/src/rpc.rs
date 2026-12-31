mod auth;
mod credential;
mod festival;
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
        .add_service(Arc::new(festival::Festivals {
            access: access.clone(),
            secret: secret.clone(),
        }))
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

const MAX_NAME_CHARS: usize = 100;

fn validate_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    let reason = if name.is_empty() {
        pb::ErrorReason::Required
    } else if name.chars().count() > MAX_NAME_CHARS {
        pb::ErrorReason::TooLong
    } else if name.chars().any(char::is_control) {
        pb::ErrorReason::InvalidValue
    } else {
        return Ok(name);
    };
    Err(AppError::InvalidInput {
        field: "name",
        reason,
    })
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

impl From<&model::Festival> for pb::Festival {
    fn from(festival: &model::Festival) -> Self {
        Self {
            year: festival.year,
            edition: festival.edition,
            name: festival.name.clone(),
            status: pb::FestivalStatus::from(festival.status).into(),
            ..Default::default()
        }
    }
}

impl From<model::FestivalStatus> for pb::FestivalStatus {
    fn from(status: model::FestivalStatus) -> Self {
        match status {
            model::FestivalStatus::Preparing => Self::Preparing,
            model::FestivalStatus::Published => Self::Published,
            model::FestivalStatus::Closed => Self::Closed,
        }
    }
}
