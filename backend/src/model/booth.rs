use jiff::civil::Time;
use uuid::Uuid;

use super::{FestivalDay, Location, Organization};

/// 出展。1つの団体に1つだけ。営業時間とメニューも、この版番号でまとめて守る。
#[derive(Debug, toasty::Model)]
pub struct Booth {
    #[key]
    pub id: Uuid,

    #[unique]
    pub organization_id: Uuid,
    #[belongs_to]
    pub organization: toasty::Deferred<Organization>,

    #[index]
    pub location_id: Option<Uuid>,
    #[belongs_to]
    pub location: toasty::Deferred<Option<Location>>,

    pub name: String,
    pub description: Option<String>,
    pub status: PublishStatus,
    /// 年度の中での表示順
    pub position: i32,

    #[has_many]
    pub sessions: toasty::Deferred<Vec<BoothSession>>,
    #[has_many]
    pub images: toasty::Deferred<Vec<BoothImage>>,
    #[has_many]
    pub menu: toasty::Deferred<Vec<MenuItem>>,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, toasty::Embed,
)]
#[serde(rename_all = "snake_case")]
pub enum PublishStatus {
    /// 下書き。公開されない
    Draft,
    Published,
}

/// 出展の営業時間
#[derive(Debug, toasty::Model)]
pub struct BoothSession {
    #[key]
    pub id: Uuid,

    #[index]
    pub booth_id: Uuid,
    #[belongs_to]
    pub booth: toasty::Deferred<Booth>,

    #[index]
    pub festival_day_id: Uuid,
    #[belongs_to]
    pub festival_day: toasty::Deferred<FestivalDay>,

    pub starts_at: Time,
    pub ends_at: Time,
}

/// 出展の写真。先頭が代表の写真になる
#[derive(Debug, toasty::Model)]
pub struct BoothImage {
    #[key]
    pub id: Uuid,

    #[index]
    pub booth_id: Uuid,
    #[belongs_to]
    pub booth: toasty::Deferred<Booth>,

    pub image_id: Uuid,
    pub position: i32,
}

#[derive(Debug, toasty::Model)]
pub struct MenuItem {
    #[key]
    pub id: Uuid,

    #[index]
    pub booth_id: Uuid,
    #[belongs_to]
    pub booth: toasty::Deferred<Booth>,

    pub name: String,
    /// 円
    pub price: i32,
    pub description: Option<String>,
    pub image_id: Option<Uuid>,
    pub position: i32,
}
