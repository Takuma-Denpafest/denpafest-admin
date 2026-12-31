//! 保存する内容と、APIの型の変換

use jiff::civil::{Date, Time};

use super::parse_id;
use crate::{
    entity::{
        BoothContent, FestivalDayContent, LocationContent, MenuItemContent, OrganizationContent,
        SessionContent, optional,
    },
    error::AppError,
    model::{OrganizationType, PublishStatus},
    proto::denpafest::admin::v1::{self as pb, ErrorReason},
};

fn required<T>(content: Option<T>) -> Result<T, AppError> {
    content.ok_or_else(|| AppError::invalid("content", ErrorReason::Required))
}

fn parse_time(field: String, value: &str) -> Result<Time, AppError> {
    if value.is_empty() {
        return Err(AppError::invalid(field, ErrorReason::Required));
    }
    Time::strptime("%H:%M", value).map_err(|_| AppError::invalid(field, ErrorReason::InvalidValue))
}

fn format_time(time: Time) -> String {
    time.strftime("%H:%M").to_string()
}

pub fn location(content: Option<pb::LocationContent>) -> Result<LocationContent, AppError> {
    Ok(LocationContent {
        name: required(content)?.name.trim().to_owned(),
    })
}

pub fn festival_day(
    content: Option<pb::FestivalDayContent>,
) -> Result<FestivalDayContent, AppError> {
    let content = required(content)?;
    let date = if content.date.is_empty() {
        return Err(AppError::invalid("date", ErrorReason::Required));
    } else {
        Date::strptime("%Y-%m-%d", &content.date)
            .map_err(|_| AppError::invalid("date", ErrorReason::InvalidValue))?
    };
    Ok(FestivalDayContent {
        date,
        opens_at: parse_time("opens_at".to_owned(), &content.opens_at)?,
        closes_at: parse_time("closes_at".to_owned(), &content.closes_at)?,
    })
}

pub fn organization(
    content: Option<pb::OrganizationContent>,
) -> Result<OrganizationContent, AppError> {
    let content = required(content)?;
    Ok(OrganizationContent {
        name: content.name.trim().to_owned(),
        org_type: organization_type(content.r#type.as_known())?,
    })
}

pub fn organization_type(
    value: Option<pb::OrganizationType>,
) -> Result<OrganizationType, AppError> {
    let reason = match value {
        Some(pb::OrganizationType::Commercial) => return Ok(OrganizationType::Commercial),
        Some(pb::OrganizationType::NonCommercial) => return Ok(OrganizationType::NonCommercial),
        Some(pb::OrganizationType::NoBooth) => return Ok(OrganizationType::NoBooth),
        Some(pb::OrganizationType::Admin) => return Ok(OrganizationType::Admin),
        Some(pb::OrganizationType::Unspecified) => ErrorReason::Required,
        None => ErrorReason::InvalidValue,
    };
    Err(AppError::invalid("type", reason))
}

pub fn booth(content: Option<pb::BoothContent>) -> Result<BoothContent, AppError> {
    let content = required(content)?;
    let status = match content.status.as_known() {
        Some(pb::PublishStatus::Draft) => PublishStatus::Draft,
        Some(pb::PublishStatus::Published) => PublishStatus::Published,
        _ => return Err(AppError::invalid("status", ErrorReason::InvalidValue)),
    };
    let mut sessions = Vec::with_capacity(content.sessions.len());
    for (i, session) in content.sessions.iter().enumerate() {
        sessions.push(SessionContent {
            festival_day_id: parse_id("sessions", &session.festival_day_id)?,
            starts_at: parse_time(format!("sessions.{i}.starts_at"), &session.starts_at)?,
            ends_at: parse_time(format!("sessions.{i}.ends_at"), &session.ends_at)?,
        });
    }
    let images = content
        .image_ids
        .iter()
        .map(|id| parse_id("image_ids", id))
        .collect::<Result<_, _>>()?;
    let mut menu = Vec::with_capacity(content.menu.len());
    for item in content.menu {
        menu.push(MenuItemContent {
            name: item.name.trim().to_owned(),
            price: item.price,
            description: optional(&item.description),
            image: optional(&item.image_id)
                .map(|id| parse_id("menu", &id))
                .transpose()?,
        });
    }
    Ok(BoothContent {
        organization_id: parse_id("organization_id", &content.organization_id)?,
        name: content.name.trim().to_owned(),
        description: optional(&content.description),
        location_id: optional(&content.location_id)
            .map(|id| parse_id("location_id", &id))
            .transpose()?,
        status,
        sessions,
        menu,
        images,
    })
}

impl From<&LocationContent> for pb::LocationContent {
    fn from(content: &LocationContent) -> Self {
        Self {
            name: content.name.clone(),
            ..Default::default()
        }
    }
}

impl From<&FestivalDayContent> for pb::FestivalDayContent {
    fn from(content: &FestivalDayContent) -> Self {
        Self {
            date: content.date.to_string(),
            opens_at: format_time(content.opens_at),
            closes_at: format_time(content.closes_at),
            ..Default::default()
        }
    }
}

impl From<&OrganizationContent> for pb::OrganizationContent {
    fn from(content: &OrganizationContent) -> Self {
        Self {
            name: content.name.clone(),
            r#type: pb::OrganizationType::from(content.org_type).into(),
            ..Default::default()
        }
    }
}

impl From<PublishStatus> for pb::PublishStatus {
    fn from(status: PublishStatus) -> Self {
        match status {
            PublishStatus::Draft => Self::Draft,
            PublishStatus::Published => Self::Published,
        }
    }
}

impl From<&BoothContent> for pb::BoothContent {
    fn from(content: &BoothContent) -> Self {
        Self {
            organization_id: content.organization_id.to_string(),
            name: content.name.clone(),
            description: content.description.clone().unwrap_or_default(),
            location_id: content
                .location_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            status: pb::PublishStatus::from(content.status).into(),
            image_ids: content.images.iter().map(ToString::to_string).collect(),
            sessions: content
                .sessions
                .iter()
                .map(|session| pb::BoothSession {
                    festival_day_id: session.festival_day_id.to_string(),
                    starts_at: format_time(session.starts_at),
                    ends_at: format_time(session.ends_at),
                    ..Default::default()
                })
                .collect(),
            menu: content
                .menu
                .iter()
                .map(|item| pb::MenuItem {
                    name: item.name.clone(),
                    price: item.price,
                    description: item.description.clone().unwrap_or_default(),
                    image_id: item.image.map(|id| id.to_string()).unwrap_or_default(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
}
