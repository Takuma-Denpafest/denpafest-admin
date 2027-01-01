use jiff::civil::{Date, Time};
use uuid::Uuid;

use super::TimetableItem;

/// 開催日。出展などの日付は、ここだけが持つ。
#[derive(Debug, toasty::Model)]
pub struct FestivalDay {
    #[key]
    pub id: Uuid,

    #[index]
    pub festival_id: Uuid,

    pub date: Date,
    pub opens_at: Time,
    pub closes_at: Time,

    #[has_many]
    pub timetable: toasty::Deferred<Vec<TimetableItem>>,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}
