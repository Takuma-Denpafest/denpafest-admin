//! 団体の登録とパスワードの発行

use jiff::Timestamp;
use toasty::Db;
use uuid::Uuid;

use crate::{
    error::AppError,
    model::{Credential, LoginSession, Organization, OrganizationType},
    secret::{SecretKey, generate_password},
};

/// 新しいパスワードを発行し、`Credential` のIDとともに返す。
pub async fn issue(
    db: &mut impl toasty::Executor,
    secret: &SecretKey,
) -> Result<(Uuid, String), AppError> {
    let id = Uuid::now_v7();
    let password = generate_password();
    toasty::create!(Credential {
        id: id,
        password_hmac: secret.password_hmac(&password)?,
        password_encrypted: secret.encrypt(id, &password)?,
        issued_at: Timestamp::now(),
    })
    .exec(db)
    .await?;
    Ok((id, password))
}

/// 団体を登録し、パスワードを発行する。
pub async fn create_organization(
    db: &mut Db,
    secret: &SecretKey,
    id: Uuid,
    festival_id: Uuid,
    name: &str,
    org_type: OrganizationType,
) -> Result<(Organization, String), AppError> {
    let mut tx = db.transaction().await?;
    let (credential_id, password) = issue(&mut tx, secret).await?;
    let organization = toasty::create!(Organization {
        id: id,
        festival_id: festival_id,
        credential_id: credential_id,
        name: name,
        org_type: org_type,
    })
    .exec(&mut tx)
    .await?;
    tx.commit().await?;
    Ok((organization, password))
}

/// パスワードを作り直し、`keep_session` 以外のログイン状態を消す。
pub async fn reissue(
    db: &mut Db,
    secret: &SecretKey,
    credential_id: Uuid,
    keep_session: Uuid,
) -> Result<String, AppError> {
    let password = generate_password();
    let now = Timestamp::now();
    let mut tx = db.transaction().await?;
    let mut credential = find(&mut tx, credential_id).await?;
    credential
        .update()
        .password_hmac(secret.password_hmac(&password)?)
        .password_encrypted(secret.encrypt(credential_id, &password)?)
        .issued_at(now)
        .exec(&mut tx)
        .await?;
    LoginSession::filter_by_id(keep_session)
        .filter(LoginSession::fields().credential_id().eq(credential_id))
        .update()
        .password_issued_at(now)
        .exec(&mut tx)
        .await?;
    // 発行日時が合わないログイン状態はもう使えない。行はここで片付ける。
    LoginSession::filter_by_credential_id(credential_id)
        .filter(LoginSession::fields().id().ne(keep_session))
        .delete()
        .exec(&mut tx)
        .await?;
    tx.commit().await?;
    Ok(password)
}

pub async fn password(
    db: &mut Db,
    secret: &SecretKey,
    credential_id: Uuid,
) -> Result<String, AppError> {
    let credential = find(db, credential_id).await?;
    Ok(secret.decrypt(credential_id, &credential.password_encrypted)?)
}

async fn find(db: &mut impl toasty::Executor, credential_id: Uuid) -> Result<Credential, AppError> {
    Credential::filter_by_id(credential_id)
        .first()
        .exec(db)
        .await?
        .ok_or(AppError::NotFound)
}
