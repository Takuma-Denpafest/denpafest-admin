use std::{net::SocketAddr, path::PathBuf};

use clap::{Args, Parser, Subcommand};

use crate::{bucket::Bucket, publish::destination::parse_endpoint, secret::SecretKey};

/// 電波祭のデータを管理するサーバー
#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[command(flatten)]
    pub config: Config,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Args)]
pub struct Config {
    /// PostgreSQLの接続先
    #[arg(long, env, hide_env_values = true)]
    pub database_url: String,
    /// パスワードと同期先の鍵を守る鍵。32バイト以上の乱数をBase64にしたもの
    #[arg(long, env, hide_env_values = true, value_parser = SecretKey::from_base64)]
    pub secret_key: SecretKey,
    #[command(flatten)]
    pub images: ImageConfig,
    /// 待ち受けるアドレス
    #[arg(long, env, default_value = "127.0.0.1:8080")]
    pub listen_addr: SocketAddr,
    /// ビルドした画面の置き場所。開発中はViteが配信するので指定しない
    #[arg(long, env)]
    pub static_dir: Option<PathBuf>,
    /// 接続元をX-Forwarded-Forから読む。必ずリバースプロキシを通る場合だけ有効にする
    #[arg(long, env)]
    pub trust_forwarded_for: bool,
}

/// 写真を保存するS3互換のストレージ
#[derive(Args)]
pub struct ImageConfig {
    /// 写真を保存するストレージのURL
    #[arg(long, env, value_parser = |url: &str| parse_endpoint(url))]
    pub image_endpoint: String,
    /// 写真を保存するバケット
    #[arg(long, env)]
    pub image_bucket: String,
    #[arg(long, env, hide_env_values = true)]
    pub image_access_key_id: String,
    #[arg(long, env, hide_env_values = true)]
    pub image_secret_access_key: String,
}

impl From<&ImageConfig> for Bucket {
    fn from(config: &ImageConfig) -> Self {
        Self {
            endpoint: config.image_endpoint.clone(),
            name: config.image_bucket.clone(),
            access_key_id: config.image_access_key_id.clone(),
            secret_access_key: config.image_secret_access_key.clone(),
        }
    }
}

#[derive(Subcommand)]
pub enum Command {
    /// サーバーを起動する（既定）
    Serve,
    /// マイグレーションだけを適用する
    Migrate,
    /// 最初の年度と実行委員会を作り、実行委員のパスワードを表示する
    CreateFestival {
        /// 開催年
        #[arg(long)]
        year: i32,
        /// 第何回か
        #[arg(long)]
        edition: i32,
        /// 名称
        #[arg(long)]
        name: String,
    },
    /// 実行委員のパスワードを表示する
    AdminPassword,
    /// 写真の保存先にない写真を、同期先から戻す
    RestoreImages,
}
