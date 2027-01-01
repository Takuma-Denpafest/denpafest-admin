use jiff::civil::{Date, Time};
use uuid::Uuid;

use super::{FestivalDay, Location, Organization, PublishStatus};

/// 企画。日程と写真も、この版番号でまとめて守る。
#[derive(Debug, toasty::Model)]
pub struct Event {
    #[key]
    pub id: Uuid,

    #[index]
    pub organization_id: Uuid,
    #[belongs_to]
    pub organization: toasty::Deferred<Organization>,

    #[index]
    pub location_id: Option<Uuid>,
    #[belongs_to]
    pub location: toasty::Deferred<Option<Location>>,

    pub title: String,
    pub description: Option<String>,
    pub status: PublishStatus,

    #[has_many]
    pub sessions: toasty::Deferred<Vec<EventSession>>,
    #[has_many]
    pub images: toasty::Deferred<Vec<EventImage>>,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}

impl Event {
    /// 最初の日程が早い順に並べる。日程のないものは後ろに置く。
    ///
    /// `sessions`（開催日も）を読み込んでおく。
    pub fn sort(events: &mut [Self]) {
        events.sort_by_cached_key(|event| {
            let first = event.first_start();
            (first.is_none(), first, event.title.clone(), event.id)
        });
    }

    fn first_start(&self) -> Option<(Date, Time)> {
        self.sessions
            .get()
            .iter()
            .map(|session| (session.festival_day.get().date, session.starts_at))
            .min()
    }
}

/// 企画の日程
#[derive(Debug, toasty::Model)]
pub struct EventSession {
    #[key]
    pub id: Uuid,

    #[index]
    pub event_id: Uuid,
    #[belongs_to]
    pub event: toasty::Deferred<Event>,

    #[index]
    pub festival_day_id: Uuid,
    #[belongs_to]
    pub festival_day: toasty::Deferred<FestivalDay>,

    pub starts_at: Time,
    pub ends_at: Time,
}

/// 企画の写真。先頭が代表の写真になる
#[derive(Debug, toasty::Model)]
pub struct EventImage {
    #[key]
    pub id: Uuid,

    #[index]
    pub event_id: Uuid,
    #[belongs_to]
    pub event: toasty::Deferred<Event>,

    pub image_id: Uuid,
    pub position: i32,
}
