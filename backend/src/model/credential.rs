use jiff::Timestamp;
use uuid::Uuid;

use super::Organization;

/// 団体のパスワード。1団体に1つだけ持つ。
#[derive(Debug, toasty::Model)]
pub struct Credential {
    #[key]
    pub id: Uuid,

    #[unique]
    pub organization_id: Uuid,
    #[belongs_to]
    pub organization: toasty::Deferred<Organization>,

    /// ログイン時の照合に使う値
    #[unique]
    pub password_hmac: Vec<u8>,
    /// 実行委員が見返すための、暗号化したパスワード
    pub password_encrypted: Vec<u8>,
    pub issued_at: Timestamp,
}

/// ログイン状態。Cookieに入れた値そのものは持たず、ハッシュだけを持つ。
#[derive(Debug, toasty::Model)]
pub struct LoginSession {
    #[key]
    pub id: Uuid,

    #[index]
    pub credential_id: Uuid,
    #[belongs_to]
    pub credential: toasty::Deferred<Credential>,

    /// ログインしたときの `Credential::issued_at`。パスワードを作り直すと一致しなくなる
    pub password_issued_at: Timestamp,
    #[unique]
    pub token_hash: Vec<u8>,
    #[index]
    pub expires_at: Timestamp,
}
