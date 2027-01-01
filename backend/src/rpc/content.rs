//! 保存する内容と、APIの型の変換

use jiff::civil::{Date, Time};
use uuid::Uuid;

use super::parse_id;
use crate::{
    entity::{
        BoothContent, EventContent, FestivalContent, FestivalDayContent, LocationContent,
        MenuItemContent, NewsContent, OrganizationContent, SessionContent, TimetableItemContent,
        optional,
    },
    error::AppError,
    model::{OrganizationType, PublishStatus},
    opening_hours::{DayUse, NewSessions},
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
        timetable: timetable(&content.timetable)?,
    })
}

fn timetable(items: &[pb::TimetableItem]) -> Result<Vec<TimetableItemContent>, AppError> {
    let mut timetable = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            Ok(TimetableItemContent {
                starts_at: parse_time(format!("timetable.{i}.starts_at"), &item.starts_at)?,
                label: item.label.trim().to_owned(),
                color: item.color.to_ascii_lowercase(),
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    timetable.sort_unstable();
    Ok(timetable)
}

/// 1日の時刻の、新しい値
pub fn day_sessions(items: &[pb::DaySessions]) -> Result<Vec<NewSessions>, AppError> {
    items
        .iter()
        .map(|item| {
            let time = |value: &str| parse_time("sessions".to_owned(), value);
            Ok(NewSessions {
                id: parse_id("id", &item.id)?,
                version: item.version,
                sessions: item
                    .times
                    .iter()
                    .map(|session| Ok((time(&session.starts_at)?, time(&session.ends_at)?)))
                    .collect::<Result<_, AppError>>()?,
            })
        })
        .collect()
}

pub fn festival(content: Option<pb::FestivalContent>) -> Result<FestivalContent, AppError> {
    let content = required(content)?;
    Ok(FestivalContent {
        edition: content.edition,
        name: content.name.trim().to_owned(),
        theme: optional(&content.theme),
        theme_description: optional(&content.theme_description),
        greeting_student: optional(&content.greeting_student),
        greeting_principal: optional(&content.greeting_principal),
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

fn publish_status(value: Option<pb::PublishStatus>) -> Result<PublishStatus, AppError> {
    match value {
        Some(pb::PublishStatus::Draft) => Ok(PublishStatus::Draft),
        Some(pb::PublishStatus::Published) => Ok(PublishStatus::Published),
        _ => Err(AppError::invalid("status", ErrorReason::InvalidValue)),
    }
}

fn location_id(value: &str) -> Result<Option<Uuid>, AppError> {
    optional(value)
        .map(|id| parse_id("location_id", &id))
        .transpose()
}

fn images(ids: &[String]) -> Result<Vec<Uuid>, AppError> {
    ids.iter().map(|id| parse_id("image_ids", id)).collect()
}

fn sessions(sessions: &[pb::Session]) -> Result<Vec<SessionContent>, AppError> {
    sessions
        .iter()
        .enumerate()
        .map(|(i, session)| {
            Ok(SessionContent {
                festival_day_id: parse_id("sessions", &session.festival_day_id)?,
                starts_at: parse_time(format!("sessions.{i}.starts_at"), &session.starts_at)?,
                ends_at: parse_time(format!("sessions.{i}.ends_at"), &session.ends_at)?,
            })
        })
        .collect()
}

pub fn booth(content: Option<pb::BoothContent>) -> Result<BoothContent, AppError> {
    let content = required(content)?;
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
        location_id: location_id(&content.location_id)?,
        status: publish_status(content.status.as_known())?,
        sessions: sessions(&content.sessions)?,
        menu,
        images: images(&content.image_ids)?,
    })
}

pub fn event(content: Option<pb::EventContent>) -> Result<EventContent, AppError> {
    let content = required(content)?;
    Ok(EventContent {
        organization_id: parse_id("organization_id", &content.organization_id)?,
        title: content.title.trim().to_owned(),
        description: optional(&content.description),
        location_id: location_id(&content.location_id)?,
        status: publish_status(content.status.as_known())?,
        sessions: sessions(&content.sessions)?,
        images: images(&content.image_ids)?,
    })
}

pub fn news(content: Option<pb::NewsContent>) -> Result<NewsContent, AppError> {
    let content = required(content)?;
    Ok(NewsContent {
        organization_id: parse_id("organization_id", &content.organization_id)?,
        title: content.title.trim().to_owned(),
        body: optional(&content.body),
        important: content.important,
        status: publish_status(content.status.as_known())?,
        images: images(&content.image_ids)?,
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
            timetable: content
                .timetable
                .iter()
                .map(|item| pb::TimetableItem {
                    starts_at: format_time(item.starts_at),
                    label: item.label.clone(),
                    color: item.color.clone(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
}

impl From<&FestivalContent> for pb::FestivalContent {
    fn from(content: &FestivalContent) -> Self {
        let text = |text: &Option<String>| text.clone().unwrap_or_default();
        Self {
            edition: content.edition,
            name: content.name.clone(),
            theme: text(&content.theme),
            theme_description: text(&content.theme_description),
            greeting_student: text(&content.greeting_student),
            greeting_principal: text(&content.greeting_principal),
            ..Default::default()
        }
    }
}

impl From<DayUse> for pb::get_festival_day_response::Use {
    fn from(used: DayUse) -> Self {
        let times = used
            .sessions
            .iter()
            .map(|(starts_at, ends_at)| pb::day_sessions::Time {
                starts_at: format_time(*starts_at),
                ends_at: format_time(*ends_at),
                ..Default::default()
            })
            .collect();
        Self {
            sessions: Some(pb::DaySessions {
                id: used.id.to_string(),
                version: used.version,
                times,
                ..Default::default()
            })
            .into(),
            name: used.name,
            organization_name: used.organization_name,
            status: pb::PublishStatus::from(used.status).into(),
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

/// なければ空
fn id(id: Option<Uuid>) -> String {
    id.map(|id| id.to_string()).unwrap_or_default()
}

fn ids(ids: &[Uuid]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}

impl From<&SessionContent> for pb::Session {
    fn from(session: &SessionContent) -> Self {
        Self {
            festival_day_id: session.festival_day_id.to_string(),
            starts_at: format_time(session.starts_at),
            ends_at: format_time(session.ends_at),
            ..Default::default()
        }
    }
}

impl From<&BoothContent> for pb::BoothContent {
    fn from(content: &BoothContent) -> Self {
        Self {
            organization_id: content.organization_id.to_string(),
            name: content.name.clone(),
            description: content.description.clone().unwrap_or_default(),
            location_id: id(content.location_id),
            status: pb::PublishStatus::from(content.status).into(),
            image_ids: ids(&content.images),
            sessions: content.sessions.iter().map(Into::into).collect(),
            menu: content
                .menu
                .iter()
                .map(|item| pb::MenuItem {
                    name: item.name.clone(),
                    price: item.price,
                    description: item.description.clone().unwrap_or_default(),
                    image_id: id(item.image),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
}

impl From<&EventContent> for pb::EventContent {
    fn from(content: &EventContent) -> Self {
        Self {
            organization_id: content.organization_id.to_string(),
            title: content.title.clone(),
            description: content.description.clone().unwrap_or_default(),
            location_id: id(content.location_id),
            status: pb::PublishStatus::from(content.status).into(),
            sessions: content.sessions.iter().map(Into::into).collect(),
            image_ids: ids(&content.images),
            ..Default::default()
        }
    }
}

impl From<&NewsContent> for pb::NewsContent {
    fn from(content: &NewsContent) -> Self {
        Self {
            organization_id: content.organization_id.to_string(),
            title: content.title.clone(),
            body: content.body.clone().unwrap_or_default(),
            important: content.important,
            status: pb::PublishStatus::from(content.status).into(),
            image_ids: ids(&content.images),
            ..Default::default()
        }
    }
}
