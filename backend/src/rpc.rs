mod audit;
mod auth;
mod booth;
mod bus;
mod content;
mod credential;
mod event;
mod festival;
mod festival_day;
mod karaoke;
mod live;
mod location;
mod news;
mod organization;
mod sponsor;
mod status;
mod storage;
mod sync;

use std::{collections::HashSet, sync::Arc};

use connectrpc::Router;
use uuid::Uuid;

use crate::{
    access::Access, error::AppError, images::ImageStore, model, proto::denpafest::admin::v1 as pb,
    publish::Publisher,
};

/// すべてのRPCをまとめる。
pub fn router(access: &Access, images: &ImageStore, publisher: &Publisher) -> Router {
    Router::new()
        .add_service(Arc::new(status::Status(access.clone())))
        .add_service(Arc::new(auth::Auth::new(access.clone())))
        .add_service(Arc::new(festival::Festivals(access.clone())))
        .add_service(Arc::new(festival_day::FestivalDays(access.clone())))
        .add_service(Arc::new(organization::Organizations(access.clone())))
        .add_service(Arc::new(credential::Credentials(access.clone())))
        .add_service(Arc::new(location::Locations(access.clone())))
        .add_service(Arc::new(booth::Booths(access.clone())))
        .add_service(Arc::new(event::Events(access.clone())))
        .add_service(Arc::new(news::NewsRpc(access.clone())))
        .add_service(Arc::new(sponsor::Sponsors(access.clone())))
        .add_service(Arc::new(karaoke::KaraokeRpc(access.clone())))
        .add_service(Arc::new(bus::BusRpc(access.clone())))
        .add_service(Arc::new(audit::Audit(access.clone())))
        .add_service(Arc::new(sync::Sync {
            access: access.clone(),
            publisher: publisher.clone(),
        }))
        .add_service(Arc::new(storage::Storage {
            access: access.clone(),
            images: images.clone(),
        }))
}

fn parse_id(field: &'static str, value: &str) -> Result<Uuid, AppError> {
    value
        .parse()
        .map_err(|_| AppError::invalid(field, pb::ErrorReason::InvalidValue))
}

/// 並べ替えの指定が、今あるものをちょうど1回ずつ含むか。
///
/// 並べ替えている間に追加や削除があれば、最新の一覧でやり直してもらう。
fn check_order(ids: &[Uuid], current: impl Iterator<Item = Uuid>) -> Result<(), AppError> {
    let requested: HashSet<_> = ids.iter().copied().collect();
    if requested.len() == ids.len() && requested == current.collect() {
        Ok(())
    } else {
        Err(AppError::Conflict)
    }
}

fn timestamp(value: jiff::Timestamp) -> buffa_types::google::protobuf::Timestamp {
    buffa_types::google::protobuf::Timestamp {
        seconds: value.as_second(),
        nanos: value.subsec_nanosecond(),
        ..Default::default()
    }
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
