use std::process::ExitCode;

use clap::Parser;
use denpafest_admin::{
    change::Actor,
    config::{Cli, Command},
    db, festival, http,
    images::ImageStore,
    restore_images,
};
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        // コマンドの結果（標準出力）とログを混ぜない。
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("command failed: {error:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run(Cli { config, command }: Cli) -> anyhow::Result<()> {
    // どのコマンドでも、最新のテーブルに合わせてから始める。失敗したら起動しない。
    let mut db = db::connect(&config.database_url).await?;

    match command.unwrap_or(Command::Serve) {
        Command::Serve => http::serve(&config, db).await?,
        Command::Migrate => {}
        Command::CreateFestival {
            year,
            edition,
            name,
        } => {
            let (db, secret) = (&mut db, &config.secret_key);
            festival::create(
                db,
                secret,
                Uuid::now_v7(),
                year,
                edition,
                &name,
                &Actor::default(),
            )
            .await?;
            println!("{}", festival::admin_password(db, secret).await?);
        }
        Command::AdminPassword => {
            println!(
                "{}",
                festival::admin_password(&mut db, &config.secret_key).await?
            );
        }
        Command::RestoreImages => {
            let images = ImageStore::new((&config.images).into());
            let result = restore_images::restore(&mut db, &config.secret_key, &images).await?;
            println!(
                "restored: {}, already there: {}, not found: {}",
                result.restored, result.kept, result.missing
            );
        }
    }
    Ok(())
}
