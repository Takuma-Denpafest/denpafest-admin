//! S3互換のストレージ。写真の保存先（RustFS）と同期先（R2）の両方に使う。

use std::time::Duration;

use axum::body::Bytes;
use object_store::{
    Attribute, Attributes, BackoffConfig, ClientOptions, ObjectStore, ObjectStoreExt, PutOptions,
    Result, RetryConfig,
    aws::{AmazonS3, AmazonS3Builder},
    path::Path,
};

/// 場所と鍵。鍵をログに出さないように、`Debug` は付けない。
#[derive(Clone)]
pub struct Bucket {
    pub endpoint: String,
    pub name: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl Bucket {
    /// 書き込めるかを確かめる。バケットの中身は変えない。
    ///
    /// 分割での書き込みを始め、何も送らずに取り消す。
    pub async fn check(&self, path: &str) -> Result<()> {
        let mut upload = self.open()?.put_multipart(&Path::from(path)).await?;
        upload.abort().await
    }

    pub async fn put(&self, path: &str, content: Bytes, content_type: &'static str) -> Result<()> {
        let attributes = Attributes::from_iter([(Attribute::ContentType, content_type)]);
        self.open()?
            .put_opts(
                &Path::from(path),
                content.into(),
                PutOptions::from(attributes),
            )
            .await
            .map(|_| ())
    }

    pub async fn get(&self, path: &str) -> Result<Bytes> {
        self.open()?.get(&Path::from(path)).await?.bytes().await
    }

    pub async fn exists(&self, path: &str) -> Result<bool> {
        match self.open()?.head(&Path::from(path)).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// すでになければ何もしない。
    pub async fn delete(&self, path: &str) -> Result<()> {
        self.open()?.delete(&Path::from(path)).await
    }

    /// ログに出せる形のエラー。ストレージによっては、エラーの本文にアクセスキーが入る。
    pub fn describe(&self, error: &object_store::Error) -> String {
        error.to_string().replace(&self.access_key_id, "***")
    }

    fn open(&self) -> Result<AmazonS3> {
        AmazonS3Builder::new()
            .with_endpoint(&self.endpoint)
            .with_bucket_name(&self.name)
            .with_access_key_id(&self.access_key_id)
            .with_secret_access_key(&self.secret_access_key)
            // R2は auto だけを受け付ける。
            .with_region("auto")
            // 消すのは1つずつなので、対応の少ない一括の削除は使わない。
            .with_disable_bulk_delete(true)
            .with_client_options(
                ClientOptions::new()
                    // 学内のストレージはHTTPのことがある。鍵そのものは送らず、署名だけを送る。
                    .with_allow_http(true)
                    .with_connect_timeout(Duration::from_secs(5))
                    .with_timeout(Duration::from_secs(20)),
            )
            .with_retry(RetryConfig {
                max_retries: 2,
                retry_timeout: Duration::from_secs(20),
                backoff: BackoffConfig::default(),
            })
            .build()
    }
}
