//! 同期先（S3互換のストレージ）への書き込み

use anyhow::Context;
use axum::body::Bytes;
use http::Uri;
use serde_json::Value;

use crate::{
    bucket::Bucket,
    error::AppError,
    model::{PublishFailure, SyncSettings},
    proto::denpafest::admin::v1::ErrorReason,
    secret::SecretKey,
};

pub struct Destination(pub Bucket);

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
        Ok(Some(Self(Bucket {
            endpoint: endpoint.clone(),
            name: bucket.clone(),
            access_key_id: access_key_id.clone(),
            secret_access_key: secret.decrypt(settings.id, encrypted)?,
        })))
    }

    /// 書き込めるかを確かめる。
    pub async fn check(&self) -> Result<(), PublishFailure> {
        let result = self.0.check("json/connection-test").await;
        result.map_err(|error| self.failure(&error))
    }

    pub async fn put_json(&self, name: &str, file: &Value) -> Result<(), PublishFailure> {
        let (path, content) = (format!("json/{name}.json"), file.to_string().into());
        let content_type = "application/json; charset=utf-8";
        let result = self.0.put(&path, content, content_type).await;
        result.map_err(|error| self.failure(&error))
    }

    pub async fn has(&self, key: &str) -> Result<bool, PublishFailure> {
        let result = self.0.exists(key).await;
        result.map_err(|error| self.failure(&error))
    }

    pub async fn put_image(&self, key: &str, content: Bytes) -> Result<(), PublishFailure> {
        let result = self.0.put(key, content, crate::images::CONTENT_TYPE).await;
        result.map_err(|error| self.failure(&error))
    }

    fn failure(&self, error: &object_store::Error) -> PublishFailure {
        let detail = self.0.describe(error);
        tracing::warn!(
            endpoint = self.0.endpoint,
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
