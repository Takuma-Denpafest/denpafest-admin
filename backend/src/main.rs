use std::process::ExitCode;

use clap::Parser;
use denpafest_admin::{
    config::{Cli, Command},
    db, festival, http,
};
use tracing_subscriber::EnvFilter;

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
            let password =
                festival::create(&mut db, &config.secret_key, year, edition, &name).await?;
            println!("{password}");
        }
        Command::AdminPassword { year } => {
            println!(
                "{}",
                festival::admin_password(&mut db, &config.secret_key, year).await?
            );
        }
    }
    Ok(())
}
