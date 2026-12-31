use std::{net::SocketAddr, path::PathBuf};

use anyhow::Context;

/// 環境変数から読む設定
pub struct Config {
    pub database_url: String,
    pub listen_addr: SocketAddr,
    /// ビルドした画面の置き場所。開発中はViteが配信するので指定しない。
    pub static_dir: Option<PathBuf>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: std::env::var("DATABASE_URL")
                .context("環境変数 DATABASE_URL を設定してください")?,
            listen_addr: std::env::var("LISTEN_ADDR")
                .unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
                .parse()
                .context("LISTEN_ADDR は 0.0.0.0:8080 の形で指定してください")?,
            static_dir: std::env::var_os("STATIC_DIR").map(PathBuf::from),
        })
    }
}
