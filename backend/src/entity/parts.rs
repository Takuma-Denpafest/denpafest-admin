//! いくつかの種類のデータに共通する項目の検査

use std::collections::{HashMap, HashSet};

use jiff::civil::{Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    change::Change,
    error::AppError,
    model::{Festival, FestivalDay, Image, Location, Organization, OrganizationType},
    proto::denpafest::admin::v1::ErrorReason,
};

const MAX_SESSIONS: usize = 50;
const MAX_IMAGES: usize = 10;

/// 開催日の中の、始まりと終わりの時刻
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionContent {
    pub festival_day_id: Uuid,
    pub starts_at: Time,
    pub ends_at: Time,
}

impl SessionContent {
    /// 日付と時刻の順に並べる。
    pub fn sorted(sessions: impl Iterator<Item = (Date, Self)>) -> Vec<Self> {
        let mut sessions: Vec<_> = sessions.collect();
        sessions.sort_by_key(|(date, session)| (*date, session.starts_at));
        sessions.into_iter().map(|(_, session)| session).collect()
    }
}

pub fn check_sessions(sessions: &[SessionContent]) -> Result<(), AppError> {
    if sessions.len() > MAX_SESSIONS {
        return Err(AppError::invalid("sessions", ErrorReason::TooLong));
    }
    for (i, session) in sessions.iter().enumerate() {
        if session.ends_at <= session.starts_at {
            let field = format!("sessions.{i}.ends_at");
            return Err(AppError::invalid(field, ErrorReason::EndsBeforeStart));
        }
    }
    Ok(())
}

/// 開催日があり、その開場時間に収まっているかを確かめる。
pub async fn check_festival_days(
    change: &mut Change<'_>,
    sessions: &[SessionContent],
) -> Result<(), AppError> {
    let days: HashMap<_, _> = FestivalDay::filter_by_festival_id(change.festival_id)
        .exec(&mut change.tx)
        .await?
        .into_iter()
        .map(|day| (day.id, day))
        .collect();
    for (i, session) in sessions.iter().enumerate() {
        let Some(day) = days.get(&session.festival_day_id) else {
            let field = format!("sessions.{i}.festival_day_id");
            return Err(change.missing(field, session.festival_day_id).await);
        };
        let outside = if session.starts_at < day.opens_at {
            "starts_at"
        } else if session.ends_at > day.closes_at {
            "ends_at"
        } else {
            continue;
        };
        let field = format!("sessions.{i}.{outside}");
        return Err(AppError::invalid(field, ErrorReason::OutsideOpeningHours));
    }
    Ok(())
}

/// 年度の中から、持ち主の団体を探す。
pub async fn owner(change: &mut Change<'_>, id: Uuid) -> Result<Organization, AppError> {
    let organization = Organization::filter_by_id(id)
        .filter(Organization::fields().festival_id().eq(change.festival_id))
        .first()
        .exec(&mut change.tx)
        .await?;
    match organization {
        Some(organization) => Ok(organization),
        None => Err(change.missing("organization_id".to_owned(), id).await),
    }
}

/// 場所が年度の中にあるかを確かめる。未定でもよい。
pub async fn check_location(change: &mut Change<'_>, id: Option<Uuid>) -> Result<(), AppError> {
    let Some(id) = id else { return Ok(()) };
    let location = Location::filter_by_id(id)
        .filter(Location::fields().festival_id().eq(change.festival_id))
        .first()
        .exec(&mut change.tx)
        .await?;
    if location.is_none() {
        return Err(change.missing("location_id".to_owned(), id).await);
    }
    Ok(())
}

/// 写真の枚数と重なりを調べる。
pub fn check_images(images: &[Uuid]) -> Result<(), AppError> {
    if images.len() > MAX_IMAGES {
        return Err(AppError::invalid("image_ids", ErrorReason::TooLong));
    }
    let distinct: HashSet<_> = images.iter().collect();
    if distinct.len() != images.len() {
        return Err(AppError::invalid("image_ids", ErrorReason::InvalidValue));
    }
    Ok(())
}

pub async fn use_images(
    change: &mut Change<'_>,
    organization_id: Uuid,
    images: &[Uuid],
) -> Result<(), AppError> {
    for id in images {
        use_image(change, organization_id, "image_ids".to_owned(), *id).await?;
    }
    Ok(())
}

/// 写真が団体のものかを確かめ、掃除で消えないように印を付ける。
pub async fn use_image(
    change: &mut Change<'_>,
    organization_id: Uuid,
    field: String,
    id: Uuid,
) -> Result<(), AppError> {
    // 先に印を付けることで、同時に動いている掃除を待たせるか、消えたことに気づける。
    Image::filter_by_id(id)
        .filter(Image::fields().organization_id().eq(organization_id))
        .update()
        .used(true)
        .exec(&mut change.tx)
        .await?;
    let image = Image::filter_by_id(id)
        .filter(Image::fields().organization_id().eq(organization_id))
        .first()
        .exec(&mut change.tx)
        .await?;
    if image.is_none() {
        return Err(AppError::invalid(field, ErrorReason::ImageNotFound));
    }
    Ok(())
}

/// 協賛企業のように、団体が持たないデータの写真。どの実行委員会がアップロードしたものでもよい。
pub async fn use_admin_image(
    change: &mut Change<'_>,
    field: &'static str,
    id: Uuid,
) -> Result<(), AppError> {
    let owner = match Image::filter_by_id(id).first().exec(&mut change.tx).await? {
        Some(image) => {
            Organization::filter_by_id(image.organization_id)
                .filter(Organization::fields().festival_id().eq(change.festival_id))
                .filter(
                    Organization::fields()
                        .org_type()
                        .eq(OrganizationType::Admin),
                )
                .first()
                .exec(&mut change.tx)
                .await?
        }
        None => None,
    };
    let Some(owner) = owner else {
        return Err(AppError::invalid(field, ErrorReason::ImageNotFound));
    };
    use_image(change, owner.id, field.to_owned(), id).await
}

/// 日付が開催年の中にあるかを確かめる。
pub async fn check_year(
    change: &mut Change<'_>,
    field: &'static str,
    date: Date,
) -> Result<(), AppError> {
    let festival = Festival::get_by_id(&mut change.tx, change.festival_id).await?;
    if i32::from(date.year()) == festival.year {
        Ok(())
    } else {
        Err(AppError::invalid(field, ErrorReason::OutsideFestivalYear))
    }
}

/// 番号の順に並べた写真のID
pub fn sorted_images(images: impl Iterator<Item = (i32, Uuid)>) -> Vec<Uuid> {
    let mut images: Vec<_> = images.collect();
    images.sort_unstable();
    images.into_iter().map(|(_, id)| id).collect()
}
