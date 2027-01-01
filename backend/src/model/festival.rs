use jiff::Timestamp;
use uuid::Uuid;

/// 年度ごとの電波祭。すべてのデータはどれか1つの年度に属する。
#[derive(Debug, toasty::Model)]
pub struct Festival {
    #[key]
    pub id: Uuid,

    /// 開催年
    #[unique]
    pub year: i32,

    /// 第何回か
    pub edition: i32,

    pub name: String,
    pub theme: Option<String>,
    pub theme_description: Option<String>,
    pub greeting_student: Option<String>,
    pub greeting_principal: Option<String>,
    pub status: FestivalStatus,

    /// 基本情報の同時編集の検出に使う版番号。最後に変更したときの `version`
    pub info_version: u64,

    /// 年度のデータを最後に変更した時刻
    pub changed_at: Timestamp,

    /// 年度のデータを変更するたびに増える番号。変更したデータの版番号にも使う。
    ///
    /// データごとに1から数えると、削除して戻したときに前と同じ番号になってしまう。
    #[version]
    pub version: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
pub enum FestivalStatus {
    /// 準備中。編集できるが公開されない
    Preparing,
    /// 公開中。同時に1つだけ
    Published,
    /// 確定済み。だれも編集できない
    Closed,
}
