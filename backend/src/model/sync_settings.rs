use jiff::Timestamp;
use uuid::Uuid;

/// 同期の設定。マイグレーションで作った1行だけを使う。
#[derive(Debug, toasty::Model)]
pub struct SyncSettings {
    #[key]
    pub id: Uuid,

    pub interval_seconds: i32,

    /// 同期先。未設定なら4つとも空
    pub endpoint: Option<String>,
    pub bucket: Option<String>,
    pub access_key_id: Option<String>,
    pub secret_encrypted: Option<Vec<u8>>,

    pub updated_at: Timestamp,
    /// 同時編集の検出に使う版番号
    #[version]
    pub version: u64,
}

impl SyncSettings {
    pub const ID: Uuid = Uuid::from_u128(1);
}
