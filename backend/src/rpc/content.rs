//! 保存する内容と、APIの型の変換

use jiff::civil::{Date, Time};
use uuid::Uuid;

use super::parse_id;
use crate::{
    entity::{
        BoothContent, BusContent, BusDirectionContent, BusTripContent, EventContent,
        FestivalContent, FestivalDayContent, KaraokeContent, KaraokeEntryContent,
        KaraokeSongContent, LocationContent, MenuItemContent, NewsContent, OrganizationContent,
        SessionContent, SponsorContent, TimetableItemContent, optional,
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

fn parse_date(value: &str) -> Result<Date, AppError> {
    if value.is_empty() {
        return Err(AppError::invalid("date", ErrorReason::Required));
    }
    Date::strptime("%Y-%m-%d", value)
        .map_err(|_| AppError::invalid("date", ErrorReason::InvalidValue))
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
    Ok(FestivalDayContent {
        date: parse_date(&content.date)?,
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

fn optional_id(field: &'static str, value: &str) -> Result<Option<Uuid>, AppError> {
    optional(value).map(|id| parse_id(field, &id)).transpose()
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
            image: optional_id("menu", &item.image_id)?,
        });
    }
    Ok(BoothContent {
        organization_id: parse_id("organization_id", &content.organization_id)?,
        name: content.name.trim().to_owned(),
        description: optional(&content.description),
        location_id: optional_id("location_id", &content.location_id)?,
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
        location_id: optional_id("location_id", &content.location_id)?,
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

pub fn sponsor(content: Option<pb::SponsorContent>) -> Result<SponsorContent, AppError> {
    let content = required(content)?;
    Ok(SponsorContent {
        name: content.name.trim().to_owned(),
        name_en: optional(&content.name_en),
        url: optional(&content.url),
        business: optional(&content.business),
        banner: optional_id("banner_image_id", &content.banner_image_id)?,
        person_name: optional(&content.person_name),
        person_role: optional(&content.person_role),
        person_photo: optional_id("person_photo_id", &content.person_photo_id)?,
        catch: optional(&content.catch),
        origin: optional(&content.origin),
        business_intro: optional(&content.business_intro),
        belief: optional(&content.belief),
        to_students: optional(&content.to_students),
        status: publish_status(content.status.as_known())?,
    })
}

pub fn karaoke(content: Option<pb::KaraokeContent>) -> Result<KaraokeContent, AppError> {
    let content = required(content)?;
    let mut entries = content
        .entries
        .into_iter()
        .enumerate()
        .map(|(i, entry)| {
            Ok(KaraokeEntryContent {
                starts_at: parse_time(format!("entries.{i}.starts_at"), &entry.starts_at)?,
                ends_at: parse_time(format!("entries.{i}.ends_at"), &entry.ends_at)?,
                song: entry.song.into_option().map(|song| KaraokeSongContent {
                    title: song.title.trim().to_owned(),
                    artist: song.artist.trim().to_owned(),
                    singers: song
                        .singers
                        .iter()
                        .filter_map(|name| optional(name))
                        .collect(),
                }),
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    entries.sort_unstable();
    Ok(KaraokeContent {
        title: content.title.trim().to_owned(),
        description: optional(&content.description),
        organization_id: parse_id("organization_id", &content.organization_id)?,
        location_id: optional_id("location_id", &content.location_id)?,
        date: parse_date(&content.date)?,
        starts_at: parse_time("starts_at".to_owned(), &content.starts_at)?,
        ends_at: parse_time("ends_at".to_owned(), &content.ends_at)?,
        entries,
    })
}

pub fn bus(content: Option<pb::BusContent>) -> Result<BusContent, AppError> {
    let content = required(content)?;
    Ok(BusContent {
        name: content.name.trim().to_owned(),
        outbound: bus_direction("outbound", &content.outbound)?,
        inbound: bus_direction("inbound", &content.inbound)?,
    })
}

fn bus_direction(
    name: &'static str,
    direction: &pb::BusDirection,
) -> Result<BusDirectionContent, AppError> {
    let trips = direction.trips.iter().enumerate().map(|(i, trip)| {
        let times = trip.times.iter().enumerate();
        Ok(BusTripContent {
            festival_day_id: parse_id(name, &trip.festival_day_id)?,
            times: times
                .map(|(j, time)| parse_time(format!("{name}.trips.{i}.times.{j}"), time))
                .collect::<Result<_, AppError>>()?,
        })
    });
    Ok(BusDirectionContent {
        stops: direction
            .stops
            .iter()
            .map(|stop| stop.trim().to_owned())
            .collect(),
        trips: trips.collect::<Result<_, AppError>>()?,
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

impl From<&SponsorContent> for pb::SponsorContent {
    fn from(content: &SponsorContent) -> Self {
        let text = |text: &Option<String>| text.clone().unwrap_or_default();
        Self {
            name: content.name.clone(),
            name_en: text(&content.name_en),
            url: text(&content.url),
            business: text(&content.business),
            banner_image_id: id(content.banner),
            person_name: text(&content.person_name),
            person_role: text(&content.person_role),
            person_photo_id: id(content.person_photo),
            catch: text(&content.catch),
            origin: text(&content.origin),
            business_intro: text(&content.business_intro),
            belief: text(&content.belief),
            to_students: text(&content.to_students),
            status: pb::PublishStatus::from(content.status).into(),
            ..Default::default()
        }
    }
}

impl From<&KaraokeContent> for pb::KaraokeContent {
    fn from(content: &KaraokeContent) -> Self {
        Self {
            title: content.title.clone(),
            description: content.description.clone().unwrap_or_default(),
            organization_id: content.organization_id.to_string(),
            location_id: id(content.location_id),
            date: content.date.to_string(),
            starts_at: format_time(content.starts_at),
            ends_at: format_time(content.ends_at),
            entries: content.entries.iter().map(Into::into).collect(),
            ..Default::default()
        }
    }
}

impl From<&KaraokeEntryContent> for pb::KaraokeEntry {
    fn from(entry: &KaraokeEntryContent) -> Self {
        let song = entry.song.as_ref().map(|song| pb::KaraokeSong {
            title: song.title.clone(),
            artist: song.artist.clone(),
            singers: song.singers.clone(),
            ..Default::default()
        });
        Self {
            starts_at: format_time(entry.starts_at),
            ends_at: format_time(entry.ends_at),
            song: song.into(),
            ..Default::default()
        }
    }
}

impl From<&BusContent> for pb::BusContent {
    fn from(content: &BusContent) -> Self {
        Self {
            name: content.name.clone(),
            outbound: Some((&content.outbound).into()).into(),
            inbound: Some((&content.inbound).into()).into(),
            ..Default::default()
        }
    }
}

impl From<&BusDirectionContent> for pb::BusDirection {
    fn from(direction: &BusDirectionContent) -> Self {
        Self {
            stops: direction.stops.clone(),
            trips: direction
                .trips
                .iter()
                .map(|trip| pb::BusTrip {
                    festival_day_id: trip.festival_day_id.to_string(),
                    times: trip.times.iter().copied().map(format_time).collect(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }
}
