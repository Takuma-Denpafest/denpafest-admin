use uuid::Uuid;

use super::{Booth, Credential, Festival};

/// 団体。実行委員会も1つの団体として扱う。
#[derive(Debug, toasty::Model)]
pub struct Organization {
    #[key]
    pub id: Uuid,

    #[index]
    pub festival_id: Uuid,
    #[belongs_to]
    pub festival: toasty::Deferred<Festival>,

    #[index]
    pub credential_id: Uuid,
    #[belongs_to]
    pub credential: toasty::Deferred<Credential>,

    #[has_one]
    pub booth: toasty::Deferred<Option<Booth>>,

    pub name: String,
    pub org_type: OrganizationType,

    /// 同時編集の検出に使う版番号。最後に変更したときの `Festival::version`
    pub version: u64,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, toasty::Embed,
)]
#[serde(rename_all = "snake_case")]
pub enum OrganizationType {
    /// 営利の出展
    Commercial,
    /// 非営利の出展
    NonCommercial,
    /// 実行委員。すべての権限を持つ
    Admin,
    /// 出展を持たない団体
    NoBooth,
}
