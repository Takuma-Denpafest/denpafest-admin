use jiff::Timestamp;
use uuid::Uuid;

/// 公開の履歴。1回の公開につき1件
#[derive(Debug, toasty::Model)]
pub struct Publication {
    /// UUIDv7なので、IDの順が始めた順になる
    #[key]
    pub id: Uuid,

    #[index]
    pub festival_id: Uuid,
    /// すぐに公開した団体。定期の同期なら空
    pub organization_id: Option<Uuid>,
    /// 公開したときの団体の名前
    pub organization_name: Option<String>,
    pub status: PublicationStatus,

    pub endpoint: String,
    pub bucket: String,
    /// 出力した内容。種類の名前から、出力日時を除いた公開JSONを引く
    #[column(type = jsonb)]
    pub documents: toasty::Json<serde_json::Value>,

    pub failure: Option<PublishFailure>,
    /// 公開JSONの誤りの場所
    pub failure_detail: Option<String>,

    pub started_at: Timestamp,
    /// 同じ失敗が続いたときは、最後に失敗した日時
    pub finished_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
pub enum PublicationStatus {
    Running,
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
pub enum PublishFailure {
    /// 開催日がない
    NoFestivalDays,
    /// スキーマに合わない
    InvalidDocument,
    /// 同期先につながらないか、エラーが返った
    DestinationFailed,
    /// 鍵か権限が正しくない
    DestinationDenied,
    BucketNotFound,
    /// 途中でサーバーが止まった
    Interrupted,
    /// 写真の本体を読み出せない
    ImageUnavailable,
}
