//! 同期先（S3互換のストレージ）への書き込み

use std::time::Duration;

use anyhow::Context;
use http::Uri;
use object_store::{
    Attribute, Attributes, BackoffConfig, ClientOptions, ObjectStore, ObjectStoreExt, PutOptions,
    RetryConfig,
    aws::{AmazonS3, AmazonS3Builder},
    path::Path,
};
use serde_json::Value;

use crate::{
    error::AppError,
    model::{PublishFailure, SyncSettings},
    proto::denpafest::admin::v1::ErrorReason,
    secret::SecretKey,
};

/// 同期先の場所と鍵。鍵をログに出さないように、`Debug` は付けない。
#[derive(Clone)]
pub struct Destination {
    pub endpoint: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl Destination {
    /// 未設定なら `None`
    pub fn load(settings: &SyncSettings, secret: &SecretKey) -> anyhow::Result<Option<Self>> {
        let (Some(endpoint), Some(bucket), Some(access_key_id), Some(encrypted)) = (
            &settings.endpoint,
            &settings.bucket,
            &settings.access_key_id,
            &settings.secret_encrypted,
        ) else {
            return Ok(None);
        };
        Ok(Some(Self {
            endpoint: endpoint.clone(),
            bucket: bucket.clone(),
            access_key_id: access_key_id.clone(),
            secret_access_key: secret.decrypt(settings.id, encrypted)?,
        }))
    }

    /// 書き込めるかを確かめる。バケットの中身は変えない。
    ///
    /// 分割での書き込みを始め、何も送らずに取り消す。
    pub async fn check(&self) -> Result<(), PublishFailure> {
        let path = Path::from("json/connection-test");
        let result = async {
            let mut upload = self.store()?.put_multipart(&path).await?;
            upload.abort().await
        };
        result.await.map_err(|error| self.failure(&error))
    }

    pub async fn put(&self, name: &str, file: &Value) -> Result<(), PublishFailure> {
        let path = Path::from(format!("json/{name}.json"));
        let attributes =
            Attributes::from_iter([(Attribute::ContentType, "application/json; charset=utf-8")]);
        let result = async {
            self.store()?
                .put_opts(&path, file.to_string().into(), PutOptions::from(attributes))
                .await
        };
        result
            .await
            .map(|_| ())
            .map_err(|error| self.failure(&error))
    }

    fn store(&self) -> object_store::Result<AmazonS3> {
        AmazonS3Builder::new()
            .with_endpoint(&self.endpoint)
            .with_bucket_name(&self.bucket)
            .with_access_key_id(&self.access_key_id)
            .with_secret_access_key(&self.secret_access_key)
            // R2は auto だけを受け付ける。
            .with_region("auto")
            .with_client_options(
                ClientOptions::new()
                    // 学内のS3互換ストレージはHTTPのことがある。鍵そのものは送らず、署名だけを送る。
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

    fn failure(&self, error: &object_store::Error) -> PublishFailure {
        // 同期先によっては、エラーの本文にアクセスキーが入る。
        let detail = error.to_string().replace(&self.access_key_id, "***");
        tracing::warn!(
            endpoint = self.endpoint,
            error = detail,
            "sync destination failed"
        );
        match error {
            object_store::Error::NotFound { .. } => PublishFailure::BucketNotFound,
            object_store::Error::PermissionDenied { .. }
            | object_store::Error::Unauthenticated { .. } => PublishFailure::DestinationDenied,
            _ => PublishFailure::DestinationFailed,
        }
    }
}

/// `https://example.com` の形にそろえる。バケット名などのパスは受け付けない。
pub fn parse_endpoint(value: &str) -> Result<String, AppError> {
    if value.trim().is_empty() {
        return Err(AppError::invalid("endpoint", ErrorReason::Required));
    }
    let parse = || {
        let uri: Uri = value.trim().parse().context("not a URL")?;
        let scheme = uri
            .scheme_str()
            .filter(|scheme| matches!(*scheme, "http" | "https"))
            .context("not HTTP")?;
        let authority = uri
            .authority()
            .filter(|authority| !authority.as_str().contains('@'))
            .context("has no host")?;
        anyhow::ensure!(
            uri.path_and_query().is_none_or(|path| path == "/"),
            "has a path"
        );
        Ok(format!("{scheme}://{authority}"))
    };
    parse().map_err(|_: anyhow::Error| AppError::invalid("endpoint", ErrorReason::InvalidValue))
}

/// URLの一部になるので、S3の決まりにある文字だけを受け付ける。
pub fn check_bucket(bucket: &str) -> Result<(), AppError> {
    let reason = if bucket.is_empty() {
        ErrorReason::Required
    } else if (3..=63).contains(&bucket.len())
        && bucket
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
        && !bucket.starts_with(['-', '.'])
        && !bucket.ends_with(['-', '.'])
        && !bucket.contains("..")
    {
        return Ok(());
    } else {
        ErrorReason::InvalidValue
    };
    Err(AppError::invalid("bucket", reason))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_is_a_plain_http_origin() {
        for (input, expected) in [
            (" https://a.example.com/ ", "https://a.example.com"),
            ("http://127.0.0.1:9000", "http://127.0.0.1:9000"),
        ] {
            assert_eq!(parse_endpoint(input).unwrap(), expected);
        }
        for input in [
            "",
            "a.example.com",
            "ftp://a.example.com",
            "https://a.example.com/bucket",
            "https://a.example.com/?x",
            "https://user:pass@a.example.com",
        ] {
            assert!(parse_endpoint(input).is_err(), "{input}");
        }
    }

    #[test]
    fn bucket_names_cannot_escape_the_path() {
        assert!(check_bucket("denpafest-2027").is_ok());
        for input in ["", "ab", "Denpafest", "a/b/c", "a..b", "-abc", "abc?"] {
            assert!(check_bucket(input).is_err(), "{input}");
        }
    }
}
