use jiff::{
    ToSpan,
    civil::{Date, Time},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{
    Entity, check_name, check_text,
    parts::{check_location, check_year, owner},
};
use crate::{
    change::Change,
    error::AppError,
    model::{EntityType, Karaoke, KaraokeEntry},
    proto::denpafest::admin::v1::ErrorReason,
};

const MAX_ENTRIES: usize = 200;
const MAX_SINGERS: usize = 50;
/// 1つの曲、休憩、交代の長さの上限
const MAX_SECONDS: i32 = 6 * 60 * 60;

/// カラオケ大会。対象のIDには年度のIDを使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KaraokeContent {
    pub title: String,
    pub description: Option<String>,
    pub organization_id: Uuid,
    pub location_id: Option<Uuid>,
    pub date: Date,
    pub starts_at: Time,
    pub ends_at: Time,
    pub changeover_seconds: i32,
    /// 進行の順
    pub entries: Vec<KaraokeEntryContent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KaraokeEntryContent {
    pub duration_seconds: i32,
    /// 休憩なら空
    pub song: Option<KaraokeSongContent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KaraokeSongContent {
    pub title: String,
    pub artist: String,
    pub singers: Vec<String>,
}

impl KaraokeContent {
    /// 各行の始まりと終わり。次の日にまたがると、そこで終わる。
    pub fn schedule(&self) -> impl Iterator<Item = (Time, Time)> {
        let mut next = Some(self.starts_at);
        let mut after_song = false;
        self.entries.iter().map_while(move |entry| {
            let is_song = entry.song.is_some();
            let changeover = if after_song && is_song {
                self.changeover_seconds
            } else {
                0
            };
            let starts_at = add(next?, changeover);
            next = starts_at.and_then(|time| add(time, entry.duration_seconds));
            after_song = is_song;
            starts_at.zip(next)
        })
    }

    fn check_entries(&self) -> Result<(), AppError> {
        if self.entries.len() > MAX_ENTRIES {
            return Err(AppError::invalid("entries", ErrorReason::TooLong));
        }
        check_seconds("changeover_seconds".to_owned(), self.changeover_seconds)?;
        for (i, entry) in self.entries.iter().enumerate() {
            let fail = |field: &str, reason| {
                Err(AppError::invalid(format!("entries.{i}.{field}"), reason))
            };
            if entry.duration_seconds == 0 {
                return fail("duration_seconds", ErrorReason::Required);
            }
            check_seconds(
                format!("entries.{i}.duration_seconds"),
                entry.duration_seconds,
            )?;
            if entry.song.is_none() && entry.duration_seconds % 60 != 0 {
                return fail("duration_seconds", ErrorReason::InvalidValue);
            }
            let Some(song) = &entry.song else { continue };
            check_name(&format!("entries.{i}.title"), &song.title)?;
            check_name(&format!("entries.{i}.artist"), &song.artist)?;
            if song.singers.is_empty() {
                return fail("singers", ErrorReason::Required);
            }
            if song.singers.len() > MAX_SINGERS {
                return fail("singers", ErrorReason::TooLong);
            }
            for singer in &song.singers {
                check_name(&format!("entries.{i}.singers"), singer)?;
            }
        }
        let in_time = self
            .schedule()
            .take_while(|(_, ends_at)| *ends_at <= self.ends_at)
            .count();
        if in_time < self.entries.len() {
            let field = format!("entries.{in_time}.duration_seconds");
            return Err(AppError::invalid(field, ErrorReason::AfterKaraokeEnds));
        }
        Ok(())
    }

    async fn insert_entries(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        for (position, entry) in (0..).zip(&self.entries) {
            let song = entry.song.as_ref();
            toasty::create!(KaraokeEntry {
                id: Uuid::now_v7(),
                karaoke_id: id,
                position: position,
                duration_seconds: entry.duration_seconds,
                title: song.map(|song| song.title.clone()),
                artist: song.map(|song| song.artist.clone()),
                singers: song.map_or_else(Vec::new, |song| song.singers.clone()),
            })
            .exec(&mut change.tx)
            .await?;
        }
        Ok(())
    }

    async fn remove_entries(change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        KaraokeEntry::filter_by_karaoke_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

impl Entity for KaraokeContent {
    const TYPE: EntityType = EntityType::Karaoke;

    fn name(&self) -> String {
        self.title.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        if id != change.festival_id {
            return Ok(None);
        }
        let karaoke = Karaoke::filter_by_id(id)
            .include(Karaoke::fields().entries())
            .first()
            .exec(&mut change.tx)
            .await?;
        Ok(karaoke.map(|karaoke| (karaoke.version, (&karaoke).into())))
    }

    async fn check(&self, change: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        check_name("title", &self.title)?;
        check_text("description", self.description.as_deref())?;
        if self.ends_at <= self.starts_at {
            return Err(AppError::invalid("ends_at", ErrorReason::EndsBeforeStart));
        }
        self.check_entries()?;
        check_year(change, "date", self.date).await?;
        owner(change, self.organization_id).await?;
        check_location(change, self.location_id).await
    }

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        toasty::create!(Karaoke {
            id: id,
            version: change.version,
            organization_id: self.organization_id,
            location_id: self.location_id,
            title: &self.title,
            description: self.description.clone(),
            date: self.date,
            starts_at: self.starts_at,
            ends_at: self.ends_at,
            changeover_seconds: self.changeover_seconds,
        })
        .exec(&mut change.tx)
        .await?;
        self.insert_entries(change, id).await
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Karaoke::filter_by_id(id)
            .update()
            .version(change.version)
            .organization_id(self.organization_id)
            .location_id(self.location_id)
            .title(&self.title)
            .description(self.description.clone())
            .date(self.date)
            .starts_at(self.starts_at)
            .ends_at(self.ends_at)
            .changeover_seconds(self.changeover_seconds)
            .exec(&mut change.tx)
            .await?;
        Self::remove_entries(change, id).await?;
        self.insert_entries(change, id).await
    }

    async fn used_by(&self, _: &mut Change<'_>, _: Uuid) -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Self::remove_entries(change, id).await?;
        Karaoke::filter_by_id(id)
            .delete()
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }
}

fn check_seconds(field: String, seconds: i32) -> Result<(), AppError> {
    if (0..=MAX_SECONDS).contains(&seconds) {
        Ok(())
    } else {
        Err(AppError::invalid(field, ErrorReason::InvalidValue))
    }
}

fn add(time: Time, seconds: i32) -> Option<Time> {
    time.checked_add(seconds.seconds()).ok()
}

/// `entries` を読み込んだカラオケ大会から作る。
impl From<&Karaoke> for KaraokeContent {
    fn from(karaoke: &Karaoke) -> Self {
        let mut entries: Vec<_> = karaoke.entries.get().iter().collect();
        entries.sort_unstable_by_key(|entry| entry.position);
        Self {
            title: karaoke.title.clone(),
            description: karaoke.description.clone(),
            organization_id: karaoke.organization_id,
            location_id: karaoke.location_id,
            date: karaoke.date,
            starts_at: karaoke.starts_at,
            ends_at: karaoke.ends_at,
            changeover_seconds: karaoke.changeover_seconds,
            entries: entries.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<&KaraokeEntry> for KaraokeEntryContent {
    fn from(entry: &KaraokeEntry) -> Self {
        Self {
            duration_seconds: entry.duration_seconds,
            song: entry.title.as_ref().map(|title| KaraokeSongContent {
                title: title.clone(),
                artist: entry.artist.clone().unwrap_or_default(),
                singers: entry.singers.clone(),
            }),
        }
    }
}
