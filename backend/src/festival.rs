//! 年度の作成。RPCとコマンドの両方から使う。

use anyhow::Context;
use jiff::Timestamp;
use toasty::Db;
use uuid::Uuid;

use crate::{
    change::{Actor, Change, Record, record},
    credential,
    error::AppError,
    model::{
        AuditAction, Credential, EntityType, Festival, FestivalDay, FestivalStatus, Organization,
        OrganizationType,
    },
    proto::denpafest::admin::v1::ErrorReason,
    secret::SecretKey,
};

/// 年度と、その年度の実行委員会を作る。
///
/// 実行委員のパスワードは全年度で共通。最初の年度を作るときだけ発行する。
pub async fn create(
    db: &mut Db,
    secret: &SecretKey,
    id: Uuid,
    year: i32,
    edition: i32,
    name: &str,
    actor: &Actor,
) -> Result<Festival, AppError> {
    let invalid = |field: &'static str, reason| Err(AppError::invalid(field, reason));
    if let Some(existing) = Festival::filter_by_id(id).first().exec(db).await? {
        // 応答が届かずに送り直した場合。作成済みの内容を返す。
        let same = existing.year == year && existing.edition == edition && existing.name == name;
        return if same {
            Ok(existing)
        } else {
            invalid("id", ErrorReason::InvalidValue)
        };
    }

    match insert(db, secret, id, year, edition, name, actor).await {
        // 同じ年を同時に作った場合も含めて、一意制約で見つける。
        Err(AppError::Db(_)) if year_exists(db, year).await? => {
            invalid("year", ErrorReason::AlreadyExists)
        }
        result => result,
    }
}

async fn insert(
    db: &mut Db,
    secret: &SecretKey,
    id: Uuid,
    year: i32,
    edition: i32,
    name: &str,
    actor: &Actor,
) -> Result<Festival, AppError> {
    let mut tx = db.transaction().await?;
    let festival = toasty::create!(Festival {
        id: id,
        year: year,
        edition: edition,
        name: name,
        status: FestivalStatus::Preparing,
        info_version: 1,
        changed_at: Timestamp::now(),
    })
    .exec(&mut tx)
    .await?;
    let credential_id = match admin_credential(&mut tx).await? {
        Some(credential) => credential.id,
        None => credential::issue(&mut tx, secret).await?.0,
    };
    toasty::create!(Organization {
        version: festival.version,
        id: Uuid::now_v7(),
        festival_id: id,
        credential_id: credential_id,
        name: "実行委員会",
        org_type: OrganizationType::Admin,
    })
    .exec(&mut tx)
    .await?;
    let created = Record::event(AuditAction::Create, EntityType::Festival, id, name);
    record(&mut tx, actor, id, created).await?;
    tx.commit().await?;
    Ok(festival)
}

/// 操作している年度を公開中にし、それまで公開中だった年度を確定する。
///
/// `closing_year` は、確定してよいと確かめた年度。今の公開中の年度と違えば失敗する。
pub async fn publish(change: &mut Change<'_>, closing_year: Option<i32>) -> Result<(), AppError> {
    // ほかの年度を同時に公開すると公開中が2つになるので、全年度の切り替えを1つずつ行う。
    toasty::sql::statement("SELECT pg_advisory_xact_lock(1)")
        .exec(&mut change.tx)
        .await?;
    let target = Festival::get_by_id(&mut change.tx, change.festival_id).await?;
    if target.status == FestivalStatus::Published {
        // 応答が届かずに送り直した場合。
        return Ok(());
    }
    let published = Festival::fields().status().eq(FestivalStatus::Published);
    let closing = Festival::filter(published)
        .first()
        .exec(&mut change.tx)
        .await?;
    if closing.as_ref().map(|festival| festival.year) != closing_year {
        return Err(AppError::Conflict);
    }
    let days = FestivalDay::filter_by_festival_id(target.id)
        .first()
        .exec(&mut change.tx)
        .await?;
    if days.is_none() {
        return Err(AppError::NotReady(ErrorReason::NoFestivalDays));
    }
    if let Some(closing) = closing {
        set_status(change, &closing, FestivalStatus::Closed, AuditAction::Close).await?;
    }
    set_status(
        change,
        &target,
        FestivalStatus::Published,
        AuditAction::Publish,
    )
    .await
}

async fn set_status(
    change: &mut Change<'_>,
    festival: &Festival,
    status: FestivalStatus,
    action: AuditAction,
) -> Result<(), AppError> {
    // 編集中の人がいれば、その保存が終わってから切り替わる。
    Festival::filter_by_id(festival.id)
        .update()
        .status(status)
        .exec(&mut change.tx)
        .await?;
    let event = Record::event(action, EntityType::Festival, festival.id, &festival.name);
    let actor = change.actor.clone();
    record(&mut change.tx, &actor, festival.id, event).await
}

async fn year_exists(db: &mut Db, year: i32) -> Result<bool, AppError> {
    let existing = Festival::filter_by_year(year).first().exec(db).await?;
    Ok(existing.is_some())
}

/// 実行委員のパスワードを返す。
pub async fn admin_password(db: &mut Db, secret: &SecretKey) -> anyhow::Result<String> {
    let credential = admin_credential(db)
        .await?
        .context("no festival exists yet; run create-festival first")?;
    secret.decrypt(credential.id, &credential.password_encrypted)
}

async fn admin_credential(db: &mut impl toasty::Executor) -> Result<Option<Credential>, AppError> {
    let admin = Organization::filter(
        Organization::fields()
            .org_type()
            .eq(OrganizationType::Admin),
    )
    .include(Organization::fields().credential())
    .first()
    .exec(db)
    .await?;
    Ok(admin.map(|admin| admin.credential.into_inner()))
}
