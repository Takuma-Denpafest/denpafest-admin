//! 開催日の日時の変更と、その日を使う出展や企画の時刻の修正

use std::collections::{BTreeMap, HashMap};

use jiff::civil::Time;
use uuid::Uuid;

use crate::{
    change::Change,
    entity::{BoothContent, Entity, EventContent, FestivalDayContent, SessionContent},
    error::AppError,
    model::{BoothSession, EventSession, PublishStatus},
    proto::denpafest::admin::v1::ErrorReason,
};

/// 開催日を使う出展か企画
pub struct DayUse {
    pub id: Uuid,
    pub version: u64,
    pub name: String,
    pub organization_name: String,
    pub status: PublishStatus,
    /// その日の時刻。早い順
    pub sessions: Vec<(Time, Time)>,
}

pub struct DayUses {
    pub booths: Vec<DayUse>,
    pub events: Vec<DayUse>,
}

/// 出展か企画の、その日の新しい時刻。`version` は確認したときの版番号
pub struct NewSessions {
    pub id: Uuid,
    pub version: u64,
    pub sessions: Vec<(Time, Time)>,
}

impl DayUses {
    /// 出展は表示順、企画は早い順に返す。
    pub async fn load(change: &mut Change<'_>, day_id: Uuid) -> Result<Self, AppError> {
        let mut booths = BTreeMap::new();
        for session in BoothSession::filter_by_festival_day_id(day_id)
            .include(BoothSession::fields().booth().organization())
            .order_by(BoothSession::fields().starts_at().asc())
            .exec(&mut change.tx)
            .await?
        {
            let booth = session.booth.into_inner();
            booths
                .entry((booth.position, booth.id))
                .or_insert_with(|| DayUse {
                    id: booth.id,
                    version: booth.version,
                    name: booth.name,
                    organization_name: booth.organization.into_inner().name,
                    status: booth.status,
                    sessions: Vec::new(),
                })
                .sessions
                .push((session.starts_at, session.ends_at));
        }
        let mut events: Vec<DayUse> = Vec::new();
        for session in EventSession::filter_by_festival_day_id(day_id)
            .include(EventSession::fields().event().organization())
            .order_by(EventSession::fields().starts_at().asc())
            .exec(&mut change.tx)
            .await?
        {
            let time = (session.starts_at, session.ends_at);
            let event = session.event.into_inner();
            if let Some(used) = events.iter_mut().find(|used| used.id == event.id) {
                used.sessions.push(time);
            } else {
                events.push(DayUse {
                    id: event.id,
                    version: event.version,
                    name: event.title,
                    organization_name: event.organization.into_inner().name,
                    status: event.status,
                    sessions: vec![time],
                });
            }
        }
        Ok(Self {
            booths: booths.into_values().collect(),
            events,
        })
    }
}

/// 開催日を変え、その日を使う出展と企画の時刻も同時に直す。
///
/// 日付か開場時間が変わるなら、その日を使うものをすべて `booths` と `events` で受け取る。
/// 確認した後に増減や変更があれば、何も変えずに失敗する。
pub async fn update_day(
    change: &mut Change<'_>,
    id: Uuid,
    version: u64,
    content: FestivalDayContent,
    booths: Vec<NewSessions>,
    events: Vec<NewSessions>,
) -> Result<(), AppError> {
    let (_, before) = FestivalDayContent::load(change, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let moved = (before.date, before.opens_at, before.closes_at)
        != (content.date, content.opens_at, content.closes_at);
    change.update(id, version, content).await?;
    if moved {
        let uses = DayUses::load(change, id).await?;
        fix::<BoothContent>(change, id, &uses.booths, booths).await?;
        fix::<EventContent>(change, id, &uses.events, events).await?;
    }
    Ok(())
}

async fn fix<E: Entity + HasSessions>(
    change: &mut Change<'_>,
    day_id: Uuid,
    uses: &[DayUse],
    requested: Vec<NewSessions>,
) -> Result<(), AppError> {
    let mut requested: HashMap<_, _> = requested
        .into_iter()
        .map(|new| ((new.id, new.version), new.sessions))
        .collect();
    let mut changed = Vec::new();
    for used in uses {
        let sessions = requested
            .remove(&(used.id, used.version))
            .filter(|sessions| sessions.len() == used.sessions.len())
            .ok_or(AppError::SessionsChanged)?;
        if sessions != used.sessions {
            changed.push((used, sessions));
        }
    }
    if !requested.is_empty() {
        return Err(AppError::SessionsChanged);
    }
    for (used, sessions) in changed {
        let (_, mut content) = E::load(change, used.id).await?.ok_or(AppError::NotFound)?;
        // 読み込んだ内容は早い順なので、`uses` と同じ順に並んでいる。
        let on_day = content
            .sessions_mut()
            .iter_mut()
            .filter(|session| session.festival_day_id == day_id);
        for (session, (starts_at, ends_at)) in on_day.zip(sessions) {
            session.starts_at = starts_at;
            session.ends_at = ends_at;
        }
        change
            .update(used.id, used.version, content)
            .await
            .map_err(|error| match error {
                // どの行の誤りかは、画面では分からない項目名の代わりに名前で伝える。
                AppError::InvalidInput {
                    reason: ErrorReason::OutsideOpeningHours | ErrorReason::EndsBeforeStart,
                    ..
                } => AppError::SessionsOutside {
                    names: vec![used.name.clone()],
                },
                error => error,
            })?;
    }
    Ok(())
}

/// 開場時間からはみ出す出展や企画が残っていないかを確かめる。
pub async fn check_day(change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
    let Some((_, day)) = FestivalDayContent::load(change, id).await? else {
        return Ok(());
    };
    let uses = DayUses::load(change, id).await?;
    let names: Vec<_> = uses
        .booths
        .into_iter()
        .chain(uses.events)
        .filter(|used| {
            used.sessions
                .iter()
                .any(|(starts_at, ends_at)| *starts_at < day.opens_at || *ends_at > day.closes_at)
        })
        .map(|used| used.name)
        .collect();
    if names.is_empty() {
        Ok(())
    } else {
        Err(AppError::SessionsOutside { names })
    }
}

trait HasSessions {
    fn sessions_mut(&mut self) -> &mut Vec<SessionContent>;
}

impl HasSessions for BoothContent {
    fn sessions_mut(&mut self) -> &mut Vec<SessionContent> {
        &mut self.sessions
    }
}

impl HasSessions for EventContent {
    fn sessions_mut(&mut self) -> &mut Vec<SessionContent> {
        &mut self.sessions
    }
}
