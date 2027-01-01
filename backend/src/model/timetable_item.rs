use jiff::civil::Time;
use uuid::Uuid;

use super::FestivalDay;

/// 開催日のタイムテーブルの1行。開催日の版番号でまとめて守る。
#[derive(Debug, toasty::Model)]
pub struct TimetableItem {
    #[key]
    pub id: Uuid,

    #[index]
    pub festival_day_id: Uuid,
    #[belongs_to]
    pub festival_day: toasty::Deferred<FestivalDay>,

    pub starts_at: Time,
    pub label: String,
    /// `#rrggbb`
    pub color: String,
}
