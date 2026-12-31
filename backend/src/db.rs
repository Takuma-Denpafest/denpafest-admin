use anyhow::Context;
use toasty::{Db, migration::MigrationSet};

use crate::model::{Credential, Festival, LoginSession, Organization};

static MIGRATIONS: MigrationSet = toasty::embed_migrations!();

/// DBにつなぎ、まだ適用していないマイグレーションを適用する。
pub async fn connect(url: &str) -> anyhow::Result<Db> {
    let db = Db::builder()
        .models(toasty::models!(
            Festival,
            Organization,
            Credential,
            LoginSession
        ))
        .connect(url)
        .await
        .context("failed to connect to the database")?;
    let report = MIGRATIONS
        .apply(&db)
        .await
        .context("failed to apply migrations")?;
    tracing::info!(applied = report.applied(), "database is up to date");
    Ok(db)
}
