//! 最初の年度と実行委員を作るコマンドの処理

use anyhow::{Context, ensure};
use toasty::Db;
use uuid::Uuid;

use crate::{
    credential,
    model::{Festival, FestivalStatus, Organization, OrganizationType},
    secret::SecretKey,
};

/// 年度と実行委員会を作り、実行委員のパスワードを返す。
pub async fn create(
    db: &mut Db,
    secret: &SecretKey,
    year: i32,
    edition: i32,
    name: &str,
) -> anyhow::Result<String> {
    let existing = Festival::filter_by_year(year).first().exec(db).await?;
    ensure!(existing.is_none(), "festival {year} already exists");

    let mut tx = db.transaction().await?;
    let festival = toasty::create!(Festival {
        id: Uuid::now_v7(),
        year: year,
        edition: edition,
        name: name,
        status: FestivalStatus::Preparing,
    })
    .exec(&mut tx)
    .await?;
    let (_, password) = credential::create_organization(
        &mut tx,
        secret,
        Uuid::now_v7(),
        festival.id,
        "実行委員会",
        OrganizationType::Admin,
    )
    .await?;
    tx.commit().await?;
    Ok(password)
}

/// 年度の実行委員のパスワードを返す。
pub async fn admin_password(db: &mut Db, secret: &SecretKey, year: i32) -> anyhow::Result<String> {
    let admin = Organization::filter(Organization::fields().festival().year().eq(year))
        .filter(
            Organization::fields()
                .org_type()
                .eq(OrganizationType::Admin),
        )
        .first()
        .exec(db)
        .await?
        .with_context(|| format!("festival {year} has no admin organization"))?;
    Ok(credential::password(db, secret, admin.id).await?)
}
