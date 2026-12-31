use anyhow::Context;
use toasty::{Db, migration::MigrationSet};

use crate::model::Festival;

static MIGRATIONS: MigrationSet = toasty::embed_migrations!();

/// DBにつなぎ、まだ適用していないマイグレーションを適用する。
pub async fn connect(url: &str) -> anyhow::Result<Db> {
    let db = Db::builder()
        .models(toasty::models!(Festival))
        .connect(url)
        .await
        .context("DBに接続できません")?;
    let report = MIGRATIONS
        .apply(&db)
        .await
        .context("マイグレーションに失敗しました")?;
    tracing::info!(applied = report.applied(), "DBの準備ができました");
    Ok(db)
}
