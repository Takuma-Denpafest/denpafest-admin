use jiff::civil::{Date, Time};
use uuid::Uuid;

use super::{Location, Organization};

/// カラオケ大会。進行も、この版番号でまとめて守る。下書きはなく、あれば公開する。
#[derive(Debug, toasty::Model)]
pub struct Karaoke {
    /// 年度に1つだけなので、年度のIDをそのまま使う
    #[key]
    pub id: Uuid,

    /// 主催する団体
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
    /// 開催日を変えても変わらない
    pub date: Date,
    pub starts_at: Time,
    pub ends_at: Time,
    /// 曲と曲の間に毎回入る、入れ替わりの時間
    pub changeover_seconds: i32,

    #[has_many]
    pub entries: toasty::Deferred<Vec<KaraokeEntry>>,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}

/// カラオケ大会の進行の1行。曲か休憩
#[derive(Debug, toasty::Model)]
#[table = "karaoke_entries"]
pub struct KaraokeEntry {
    #[key]
    pub id: Uuid,

    #[index]
    pub karaoke_id: Uuid,
    #[belongs_to]
    pub karaoke: toasty::Deferred<Karaoke>,

    /// 進行の順
    pub position: i32,
    pub duration_seconds: i32,
    /// 曲名。休憩なら空
    pub title: Option<String>,
    pub artist: Option<String>,
    /// 歌う人。1人1要素
    pub singers: Vec<String>,
}
