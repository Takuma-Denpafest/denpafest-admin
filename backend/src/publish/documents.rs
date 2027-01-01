//! 公開JSONの組み立てと検査
//!
//! 形は `schema/denpafest.schema.json` に従う。APIの型とは分け、画面の都合で変わらないようにする。

use std::collections::{BTreeSet, HashSet};

use anyhow::Context;
use jiff::{
    Timestamp,
    civil::{Date, Time},
    tz::Offset,
};
use jsonschema::Validator;
use serde_json::{Map, Value, json};
use toasty::Db;
use uuid::Uuid;

use crate::{
    entity::FestivalDayContent,
    error::AppError,
    model::{
        Booth, Event, Festival, FestivalDay, FestivalStatus, Image, Location, News,
        OrganizationType, PublishStatus,
    },
};

const SCHEMA: &str = include_str!("../../../schema/denpafest.schema.json");
const SCHEMA_VERSION: i32 = 1;

/// 公開JSONの名前。書き込む順に並べ、参照される側を先にする。
pub const NAMES: [&str; 8] = [
    "festival",
    "locations",
    "booths",
    "events",
    "karaoke",
    "bus",
    "news",
    "sponsors",
];

/// 公開中の年度の、同じ時点の内容
pub struct Snapshot {
    pub festival: Festival,
    days: Vec<FestivalDay>,
    locations: Vec<Location>,
    booths: Vec<Booth>,
    events: Vec<Event>,
    news: Vec<News>,
}

impl Snapshot {
    /// 公開中の年度がなければ `None`
    pub async fn read(db: &mut Db) -> Result<Option<Self>, AppError> {
        // 読んでいる途中の変更が混ざらないようにする。
        let mut tx = db.transaction().await?;
        toasty::sql::statement("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
            .exec(&mut tx)
            .await?;
        let published = Festival::fields().status().eq(FestivalStatus::Published);
        let Some(festival) = Festival::filter(published).first().exec(&mut tx).await? else {
            return Ok(None);
        };
        let days = FestivalDay::filter_by_festival_id(festival.id)
            .include(FestivalDay::fields().timetable())
            .order_by(FestivalDay::fields().date().asc())
            .exec(&mut tx)
            .await?;
        let locations = Location::filter_by_festival_id(festival.id)
            .order_by(Location::fields().position().asc())
            .exec(&mut tx)
            .await?;
        let booths = Booth::filter(Booth::fields().organization().festival_id().eq(festival.id))
            .filter(Booth::fields().status().eq(PublishStatus::Published))
            .include(Booth::fields().organization())
            .include(Booth::fields().sessions().festival_day())
            .include(Booth::fields().menu())
            .include(Booth::fields().images())
            .order_by(Booth::fields().position().asc())
            .exec(&mut tx)
            .await?;
        let mut events =
            Event::filter(Event::fields().organization().festival_id().eq(festival.id))
                .filter(Event::fields().status().eq(PublishStatus::Published))
                .include(Event::fields().organization())
                .include(Event::fields().sessions().festival_day())
                .include(Event::fields().images())
                .exec(&mut tx)
                .await?;
        Event::sort(&mut events);
        let news = News::filter(News::fields().organization().festival_id().eq(festival.id))
            .filter(News::fields().status().eq(PublishStatus::Published))
            .include(News::fields().organization())
            .include(News::fields().images())
            .order_by(News::fields().created_at().desc())
            .exec(&mut tx)
            .await?;
        tx.commit().await?;
        Ok(Some(Self {
            festival,
            days,
            locations,
            booths,
            events,
            news,
        }))
    }

    /// 種類の名前から、出力日時を除いた公開JSONを引けるようにまとめる。
    pub fn documents(&self) -> Value {
        let Festival {
            year,
            edition,
            name,
            theme,
            theme_description,
            greeting_student,
            greeting_principal,
            ..
        } = &self.festival;
        let days: Vec<_> = self
            .days
            .iter()
            .map(|day| {
                json!({
                    "date": day.date.to_string(),
                    "opens_at": date_time(day.date, day.opens_at),
                    "closes_at": date_time(day.date, day.closes_at),
                    "timetable": timetable(day),
                })
            })
            .collect();
        let locations: Vec<_> = self
            .locations
            .iter()
            .map(|location| json!({ "id": location.id, "name": location.name }))
            .collect();
        let booths: Vec<_> = self.booths.iter().map(booth).collect();
        let events: Vec<_> = self.events.iter().map(event).collect();
        let news: Vec<_> = self.news.iter().map(news).collect();
        json!({
            "festival": {
                "schema_version": SCHEMA_VERSION,
                "year": year,
                "edition": edition,
                "name": name,
                "theme": theme,
                "theme_description": theme_description,
                "greeting_student": greeting_student,
                "greeting_principal": greeting_principal,
                "days": days,
            },
            "locations": { "schema_version": SCHEMA_VERSION, "locations": locations },
            "booths": { "schema_version": SCHEMA_VERSION, "booths": booths },
            "events": { "schema_version": SCHEMA_VERSION, "events": events },
            "news": { "schema_version": SCHEMA_VERSION, "news": news },
            // 以下は、管理アプリで扱えるようになるまで空のまま出力する。
            "karaoke": { "schema_version": SCHEMA_VERSION, "event": null, "entries": [] },
            "bus": { "schema_version": SCHEMA_VERSION, "route": null },
            "sponsors": { "schema_version": SCHEMA_VERSION, "sponsors": [] },
        })
    }
}

fn timetable(day: &FestivalDay) -> Vec<Value> {
    FestivalDayContent::from(day)
        .timetable
        .into_iter()
        .map(|item| {
            json!({
                "starts_at": date_time(day.date, item.starts_at),
                "label": item.label,
                "color": item.color,
            })
        })
        .collect()
}

fn booth(booth: &Booth) -> Value {
    let organization = booth.organization.get();
    let booth_sessions = booth.sessions.get().iter().map(|session| {
        let date = session.festival_day.get().date;
        (date, session.starts_at, session.ends_at)
    });
    let mut menu: Vec<_> = booth.menu.get().iter().collect();
    menu.sort_by_key(|item| item.position);
    let booth_images = booth.images.get().iter();
    json!({
        "id": booth.id,
        "name": booth.name,
        "org_name": organization.name,
        "org_type": org_type(organization.org_type),
        "description": booth.description,
        "images": images(booth_images.map(|image| (image.position, image.image_id))),
        "location_id": booth.location_id,
        "sessions": sessions(booth_sessions),
        "menu": menu
            .into_iter()
            .map(|item| json!({
                "name": item.name,
                "price": item.price,
                "description": item.description,
                "image": item.image_id.map(Image::key),
            }))
            .collect::<Vec<_>>(),
    })
}

fn event(event: &Event) -> Value {
    let organization = event.organization.get();
    let event_sessions = event.sessions.get().iter().map(|session| {
        let date = session.festival_day.get().date;
        (date, session.starts_at, session.ends_at)
    });
    let event_images = event.images.get().iter();
    json!({
        "id": event.id,
        "title": event.title,
        "org_name": organization.name,
        "org_type": org_type(organization.org_type),
        "description": event.description,
        "images": images(event_images.map(|image| (image.position, image.image_id))),
        "location_id": event.location_id,
        "sessions": sessions(event_sessions),
    })
}

fn news(news: &News) -> Value {
    let news_images = news.images.get().iter();
    json!({
        "id": news.id,
        "title": news.title,
        "body": news.body,
        "org_name": news.organization.get().name,
        "important": news.important,
        "images": images(news_images.map(|image| (image.position, image.image_id))),
        "created_at": timestamp(news.created_at),
        "updated_at": timestamp(news.updated_at),
    })
}

/// 早い順に並べる。
fn sessions(sessions: impl Iterator<Item = (Date, Time, Time)>) -> Vec<Value> {
    let mut sessions: Vec<_> = sessions.collect();
    sessions.sort_unstable();
    sessions
        .into_iter()
        .map(|(date, starts_at, ends_at)| {
            json!({
                "starts_at": date_time(date, starts_at),
                "ends_at": date_time(date, ends_at),
            })
        })
        .collect()
}

/// 番号の順に並べた写真のキー
fn images(images: impl Iterator<Item = (i32, Uuid)>) -> Vec<String> {
    let mut images: Vec<_> = images.collect();
    images.sort_unstable();
    images.into_iter().map(|(_, id)| Image::key(id)).collect()
}

fn org_type(org_type: OrganizationType) -> &'static str {
    match org_type {
        OrganizationType::Commercial => "commercial",
        OrganizationType::NonCommercial => "non_commercial",
        OrganizationType::Admin => "admin",
        OrganizationType::NoBooth => "no_booth",
    }
}

fn date_time(date: Date, time: Time) -> String {
    format!("{date}T{}+09:00", time.strftime("%H:%M:%S"))
}

/// 日本時間の日時
fn timestamp(at: Timestamp) -> String {
    let at = Offset::constant(9).to_datetime(at);
    date_time(at.date(), at.time())
}

/// 1つの公開JSONに出力日時を付け、書き込む形にする。
pub fn file(documents: &Value, name: &str, generated_at: Timestamp) -> Value {
    let mut file: Map<String, Value> = documents[name].as_object().cloned().unwrap_or_default();
    file.insert("generated_at".to_owned(), timestamp(generated_at).into());
    file.into()
}

/// 公開JSONの種類ごとの検査
pub struct Checker(Vec<(&'static str, Validator)>);

impl Checker {
    pub fn new() -> anyhow::Result<Self> {
        let schema: Value = serde_json::from_str(SCHEMA).context("invalid JSON Schema")?;
        let checkers = NAMES
            .into_iter()
            .map(|name| {
                let schema = json!({
                    "$schema": schema["$schema"],
                    "$ref": format!("#/$defs/{name}"),
                    "$defs": schema["$defs"],
                });
                let validator = jsonschema::validator_for(&schema)
                    .map_err(|error| anyhow::anyhow!("invalid JSON Schema for {name}: {error}"))?;
                Ok((name, validator))
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(Self(checkers))
    }

    /// 誤りの場所を `booths/booths/0/name` の形で返す。
    pub fn problems(&self, documents: &Value) -> Vec<String> {
        let mut problems = Vec::new();
        for (name, validator) in &self.0 {
            let file = file(documents, name, Timestamp::UNIX_EPOCH);
            problems.extend(
                validator
                    .iter_errors(&file)
                    .map(|error| format!("{name}{}", error.instance_path())),
            );
        }
        let ids: HashSet<_> = items(documents, "locations")
            .iter()
            .map(|location| &location["id"])
            .collect();
        for name in ["booths", "events"] {
            for (i, item) in items(documents, name).iter().enumerate() {
                let location = &item["location_id"];
                if !location.is_null() && !ids.contains(location) {
                    problems.push(format!("{name}/{name}/{i}/location_id"));
                }
                let sessions = item["sessions"].as_array().into_iter().flatten();
                for (j, session) in sessions.enumerate() {
                    // どちらも同じ書式なので、文字のまま比べられる。
                    if session["starts_at"].as_str() >= session["ends_at"].as_str() {
                        problems.push(format!("{name}/{name}/{i}/sessions/{j}/ends_at"));
                    }
                }
            }
        }
        problems
    }
}

/// 公開JSONの一覧の中身。一覧を持たない種類なら空
pub fn items<'a>(documents: &'a Value, name: &str) -> &'a [Value] {
    documents[name][name].as_array().map_or(&[], Vec::as_slice)
}

/// 公開JSONが使っている写真のキー
pub fn image_keys(documents: &Value) -> BTreeSet<String> {
    fn collect(value: &Value, keys: &mut BTreeSet<String>) {
        match value {
            Value::Array(items) => items.iter().for_each(|item| collect(item, keys)),
            Value::Object(fields) => {
                for (name, value) in fields {
                    match (name.as_str(), value) {
                        ("image" | "banner", Value::String(key)) => {
                            keys.insert(key.clone());
                        }
                        ("images", Value::Array(images)) => {
                            keys.extend(images.iter().filter_map(Value::as_str).map(str::to_owned));
                        }
                        _ => collect(value, keys),
                    }
                }
            }
            _ => {}
        }
    }
    let mut keys = BTreeSet::new();
    collect(documents, &mut keys);
    keys
}

pub fn find<'a>(documents: &'a Value, name: &str, id: Uuid) -> Option<&'a Value> {
    let id = id.to_string();
    items(documents, name).iter().find(|item| item["id"] == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Changed,
    Removed,
    Reordered,
}

/// 前回の公開からの違い
#[derive(Debug, PartialEq, Eq)]
pub struct Difference {
    pub document: &'static str,
    pub kind: ChangeKind,
    pub names: Vec<String>,
}

/// `before` がなければ、すべて追加として扱う。
pub fn differences(before: Option<&Value>, after: &Value) -> Vec<Difference> {
    let before = before.unwrap_or(&Value::Null);
    let mut differences = Vec::new();
    for document in NAMES {
        if before[document] == after[document] {
            continue;
        }
        let (old, new) = (items(before, document), items(after, document));
        let mut found = Vec::new();
        for (kind, names) in [
            (
                ChangeKind::Added,
                names(new, |item| same(old, item).is_none()),
            ),
            (
                ChangeKind::Changed,
                names(new, |item| {
                    same(old, item).is_some_and(|other| other != item)
                }),
            ),
            (
                ChangeKind::Removed,
                names(old, |item| same(new, item).is_none()),
            ),
        ] {
            if !names.is_empty() {
                found.push((kind, names));
            }
        }
        // 企画の順番は日程から決まるので、日程の変更として見せる。
        if document != "events" && !order(old, new).eq(order(new, old)) {
            found.push((ChangeKind::Reordered, Vec::new()));
        }
        // 空の一覧などを初めて出力するだけなら、変更として見せない。
        if found.is_empty() && (document == "festival" || !before[document].is_null()) {
            found.push((ChangeKind::Changed, Vec::new()));
        }
        differences.extend(found.into_iter().map(|(kind, names)| Difference {
            document,
            kind,
            names,
        }));
    }
    differences
}

fn same<'a>(items: &'a [Value], item: &Value) -> Option<&'a Value> {
    items.iter().find(|other| other["id"] == item["id"])
}

/// `other` にもあるものだけの並び
fn order<'a>(items: &'a [Value], other: &'a [Value]) -> impl Iterator<Item = &'a Value> {
    items
        .iter()
        .filter(|item| same(other, item).is_some())
        .map(|item| &item["id"])
}

fn names(items: &[Value], filter: impl Fn(&Value) -> bool) -> Vec<String> {
    items
        .iter()
        .filter(|item| filter(item))
        .filter_map(|item| item["name"].as_str().or(item["title"].as_str()))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn documents() -> Value {
        let empty = json!({ "schema_version": 1 });
        let mut documents = json!({
            "festival": {
                "schema_version": 1, "year": 2027, "edition": 1, "name": "電波祭",
                "theme": null, "theme_description": null,
                "greeting_student": null, "greeting_principal": null,
                "days": [{
                    "date": "2027-11-06",
                    "opens_at": "2027-11-06T10:00:00+09:00",
                    "closes_at": "2027-11-06T16:00:00+09:00",
                    "timetable": [],
                }],
            },
            "karaoke": { "schema_version": 1, "event": null, "entries": [] },
            "bus": { "schema_version": 1, "route": null },
            "locations": { "schema_version": 1, "locations": [{ "id": "l1", "name": "中庭" }] },
            "booths": { "schema_version": 1, "booths": [
                item("b1", "たこ焼き"), item("b2", "焼きそば"),
            ] },
        });
        for name in ["events", "news", "sponsors"] {
            documents[name] = empty.clone();
            documents[name][name] = json!([]);
        }
        documents
    }

    fn item(id: &str, name: &str) -> Value {
        json!({
            "id": id, "name": name, "org_name": "2年3組", "org_type": "commercial",
            "description": null, "images": [], "location_id": "l1", "menu": [],
            "sessions": [{
                "starts_at": "2027-11-06T10:00:00+09:00",
                "ends_at": "2027-11-06T16:00:00+09:00",
            }],
        })
    }

    #[test]
    fn problems_point_at_the_wrong_value() {
        let checker = Checker::new().unwrap();
        assert_eq!(checker.problems(&documents()), Vec::<String>::new());

        let mut wrong = documents();
        wrong["festival"]["days"] = json!([]);
        wrong["booths"]["booths"][0]["location_id"] = json!("gone");
        wrong["booths"]["booths"][1]["name"] = json!("");
        wrong["booths"]["booths"][1]["sessions"][0]["ends_at"] = json!("2027-11-06T10:00:00+09:00");
        assert_eq!(
            checker.problems(&wrong),
            [
                "festival/days",
                "booths/booths/1/name",
                "booths/booths/0/location_id",
                "booths/booths/1/sessions/0/ends_at",
            ]
        );
    }

    #[test]
    fn differences_name_what_will_change() {
        let before = documents();
        assert_eq!(differences(Some(&before), &before), []);

        let mut after = before.clone();
        after["festival"]["name"] = json!("新しい名前");
        after["booths"]["booths"] = json!([item("b3", "わたあめ"), item("b1", "たこ焼き屋")]);
        let difference = |document, kind, names: &[&str]| Difference {
            document,
            kind,
            names: names.iter().map(ToString::to_string).collect(),
        };
        assert_eq!(
            differences(Some(&before), &after),
            [
                difference("festival", ChangeKind::Changed, &[]),
                difference("booths", ChangeKind::Added, &["わたあめ"]),
                difference("booths", ChangeKind::Changed, &["たこ焼き屋"]),
                difference("booths", ChangeKind::Removed, &["焼きそば"]),
            ]
        );

        let mut swapped = before.clone();
        swapped["booths"]["booths"] = json!([item("b2", "焼きそば"), item("b1", "たこ焼き")]);
        assert_eq!(
            differences(Some(&before), &swapped),
            [difference("booths", ChangeKind::Reordered, &[])]
        );

        // 初めての公開では、空の一覧は変更として見せない。
        let first = differences(None, &before);
        assert_eq!(
            first,
            [
                difference("festival", ChangeKind::Changed, &[]),
                difference("locations", ChangeKind::Added, &["中庭"]),
                difference("booths", ChangeKind::Added, &["たこ焼き", "焼きそば"]),
            ]
        );
    }

    #[test]
    fn output_time_is_in_japan() {
        let at: Timestamp = "2027-11-05T15:04:05.678Z".parse().unwrap();
        assert_eq!(
            file(&documents(), "bus", at),
            json!({ "schema_version": 1, "route": null, "generated_at": "2027-11-06T00:04:05+09:00" })
        );
    }
}
