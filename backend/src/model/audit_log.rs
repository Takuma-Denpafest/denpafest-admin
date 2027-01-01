use jiff::Timestamp;
use uuid::Uuid;

/// 監査ログ。追記だけで、書き換えも削除もしない。
///
/// 多くの種類のデータを指すので、対象は種類とIDで記録する。
#[derive(Debug, Clone, toasty::Model)]
pub struct AuditLog {
    /// UUIDv7なので、IDの順が記録した順になる
    #[key]
    pub id: Uuid,

    #[index]
    pub festival_id: Uuid,
    /// 操作した団体。コマンドでの操作なら空。団体を削除しても残す
    pub organization_id: Option<Uuid>,
    /// 操作したときの団体の名前
    pub organization_name: Option<String>,
    /// 問い合わせ番号
    pub request_id: Option<String>,
    pub occurred_at: Timestamp,

    pub action: AuditAction,
    pub entity_type: EntityType,
    #[index]
    pub entity_id: Uuid,
    /// 操作したときの対象の名前
    pub entity_name: Option<String>,
    #[column(type = jsonb)]
    pub before: Option<toasty::Json<serde_json::Value>>,
    #[column(type = jsonb)]
    pub after: Option<toasty::Json<serde_json::Value>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
pub enum AuditAction {
    Create,
    Edit,
    Delete,
    Restore,
    Reorder,
    Login,
    ViewPassword,
    ReissuePassword,
    Publish,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, toasty::Embed)]
pub enum EntityType {
    Festival,
    FestivalDay,
    Organization,
    Location,
    Booth,
    Sync,
    Event,
    News,
    Sponsor,
    Karaoke,
    Bus,
    Image,
}
