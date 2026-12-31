//! 団体の登録とパスワードの発行。RPCとコマンドの両方から使う。

use jiff::Timestamp;
use toasty::Db;
use uuid::Uuid;

use crate::{
    error::AppError,
    model::{Credential, LoginSession, Organization, OrganizationType},
    secret::{SecretKey, generate_password},
};

/// 団体を登録し、パスワードを発行する。
pub async fn create_organization(
    db: &mut impl toasty::Executor,
    secret: &SecretKey,
    id: Uuid,
    festival_id: Uuid,
    name: &str,
    org_type: OrganizationType,
) -> Result<(Organization, String), AppError> {
    let password = generate_password();
    let mut tx = db.transaction().await?;
    let organization = toasty::create!(Organization {
        id: id,
        festival_id: festival_id,
        name: name,
        org_type: org_type,
    })
    .exec(&mut tx)
    .await?;
    toasty::create!(Credential {
        id: Uuid::now_v7(),
        organization_id: id,
        password_hmac: secret.password_hmac(&password)?,
        password_encrypted: secret.encrypt(id, &password)?,
        issued_at: Timestamp::now(),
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
    organization_id: Uuid,
    keep_session: Uuid,
) -> Result<String, AppError> {
    let password = generate_password();
    let now = Timestamp::now();
    let mut tx = db.transaction().await?;
    let mut credential = find(&mut tx, organization_id).await?;
    credential
        .update()
        .password_hmac(secret.password_hmac(&password)?)
        .password_encrypted(secret.encrypt(organization_id, &password)?)
        .issued_at(now)
        .exec(&mut tx)
        .await?;
    LoginSession::filter_by_id(keep_session)
        .filter(LoginSession::fields().credential_id().eq(credential.id))
        .update()
        .password_issued_at(now)
        .exec(&mut tx)
        .await?;
    // 発行日時が合わないログイン状態はもう使えない。行はここで片付ける。
    LoginSession::filter_by_credential_id(credential.id)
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
    organization_id: Uuid,
) -> Result<String, AppError> {
    let credential = find(db, organization_id).await?;
    Ok(secret.decrypt(organization_id, &credential.password_encrypted)?)
}

async fn find(
    db: &mut impl toasty::Executor,
    organization_id: Uuid,
) -> Result<Credential, AppError> {
    Credential::filter_by_organization_id(organization_id)
        .first()
        .exec(db)
        .await?
        .ok_or(AppError::NotFound)
}
