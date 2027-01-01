use anyhow::Context;
use toasty::{Db, migration::MigrationSet};

use crate::model::{
    AuditLog, Booth, BoothImage, BoothSession, BusRoute, BusTrip, Credential, Event, EventImage,
    EventSession, Festival, FestivalDay, Image, Karaoke, KaraokeEntry, Location, LoginSession,
    MenuItem, News, NewsImage, Organization, Publication, Sponsor, SyncSettings,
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
            Sponsor,
            Karaoke,
            KaraokeEntry,
            BusRoute,
            BusTrip,
            Event,
            EventSession,
            EventImage,
            News,
            NewsImage,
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
