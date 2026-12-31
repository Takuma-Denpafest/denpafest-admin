use std::process::ExitCode;

use denpafest_admin::{config::Config, db, http};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("command failed: {error:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> anyhow::Result<()> {
    let command = std::env::args().nth(1);
    let config = Config::from_env()?;
    // どのコマンドでも、最新のテーブルに合わせてから始める。失敗したら起動しない。
    let db = db::connect(&config.database_url).await?;

    match command.as_deref() {
        None | Some("serve") => http::serve(&config, db).await,
        Some("migrate") => Ok(()),
        Some(other) => anyhow::bail!("unknown command: {other} (expected serve or migrate)"),
    }
}
