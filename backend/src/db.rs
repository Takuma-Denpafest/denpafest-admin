use anyhow::Context;
use toasty::{Db, migration::MigrationSet};

use crate::model::{
    AuditLog, Booth, BoothImage, BoothSession, Credential, Festival, FestivalDay, Image, Location,
    LoginSession, MenuItem, Organization, Publication, SyncSettings,
};

static MIGRATIONS: MigrationSet = toasty::embed_migrations!();

/// DBにつなぎ、まだ適用していないマイグレーションを適用する。
pub async fn connect(url: &str) -> anyhow::Result<Db> {
    let db = Db::builder()
        .models(toasty::models!(
            Festival,
            Organization,
            Credential,
            LoginSession,
            FestivalDay,
            Location,
            Booth,
            BoothSession,
            BoothImage,
            Image,
            MenuItem,
            AuditLog,
            SyncSettings,
            Publication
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
