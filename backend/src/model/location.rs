use uuid::Uuid;

/// 出展や企画の場所
#[derive(Debug, toasty::Model)]
pub struct Location {
    #[key]
    pub id: Uuid,

    #[index]
    pub festival_id: Uuid,

    pub name: String,
    /// 年度の中での表示順
    pub position: i32,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}
