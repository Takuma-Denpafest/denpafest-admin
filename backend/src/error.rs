use std::{borrow::Cow, time::Duration};

use connectrpc::{ConnectError, ErrorCode, ErrorDetail};

use crate::proto::denpafest::admin::v1::{ErrorInfo, ErrorReason};

/// 各処理が返すエラー。Connectのコードへの変換はこのファイルだけで行う。
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("invalid password")]
    InvalidPassword,
    #[error("not logged in")]
    NotLoggedIn,
    #[error("too many login attempts")]
    TooManyLoginAttempts { retry_after: Duration },
    #[error("permission denied")]
    PermissionDenied,
    #[error("festival is locked")]
    FestivalLocked,
    #[error("not found")]
    NotFound,
    /// 入力の誤り。`field` はprotoの項目名
    #[error("invalid input: {field}")]
    InvalidInput {
        field: Cow<'static, str>,
        reason: ErrorReason,
    },
    #[error("saved by someone else first")]
    Conflict,
    /// 確認した後に、開催日を使う出展か企画が変わった
    #[error("sessions changed after they were reviewed")]
    SessionsChanged,
    /// 開場時間からはみ出す出展か企画が残る
    #[error("sessions outside opening hours")]
    SessionsOutside { names: Vec<String> },
    /// 使っているデータがあるので消せない
    #[error("still in use")]
    InUse { used_by: Vec<String> },
    /// 参照先がない。`name` は最後に使われていた名前
    #[error("missing reference: {field}")]
    MissingReference { field: String, name: Option<String> },
    /// 団体にはすでに出展がある
    #[error("the organization already has a booth")]
    BoothExists { name: String },
    /// 先に設定や準備が要る
    #[error("not ready: {0:?}")]
    NotReady(ErrorReason),
    #[error("image too large")]
    ImageTooLarge,
    /// 写真の保存先を使えない。詳細は起きた場所でログに残す
    #[error("image storage unavailable")]
    ImageStorage,
    #[error("database operation failed")]
    Db(#[from] toasty::Error),
    #[error("internal error")]
    Internal(#[from] anyhow::Error),
}

impl AppError {
    pub fn invalid(field: impl Into<Cow<'static, str>>, reason: ErrorReason) -> Self {
        Self::InvalidInput {
            field: field.into(),
            reason,
        }
    }
}

impl From<AppError> for ConnectError {
    fn from(error: AppError) -> Self {
        let message = error.to_string();
        match error {
            AppError::InvalidPassword => {
                Self::unauthenticated(message).with_detail(info(ErrorReason::InvalidPassword))
            }
            AppError::NotLoggedIn => {
                Self::unauthenticated(message).with_detail(info(ErrorReason::NotLoggedIn))
            }
            AppError::TooManyLoginAttempts { retry_after } => Self::resource_exhausted(message)
                .with_detail(detail(&ErrorInfo {
                    reason: ErrorReason::TooManyLoginAttempts.into(),
                    // 切り上げて、書いた秒数だけ待てば必ず試せるようにする。
                    retry_after_seconds: u32::try_from(retry_after.as_secs() + 1)
                        .unwrap_or(u32::MAX),
                    ..Default::default()
                })),
            AppError::PermissionDenied => {
                Self::permission_denied(message).with_detail(info(ErrorReason::PermissionDenied))
            }
            AppError::FestivalLocked => {
                Self::failed_precondition(message).with_detail(info(ErrorReason::FestivalLocked))
            }
            AppError::NotFound => Self::not_found(message).with_detail(info(ErrorReason::NotFound)),
            AppError::InvalidInput { field, reason } => Self::invalid_argument(message)
                .with_detail(detail(&ErrorInfo {
                    reason: reason.into(),
                    field: field.into_owned(),
                    ..Default::default()
                })),
            AppError::Conflict => {
                Self::new(ErrorCode::Aborted, message).with_detail(info(ErrorReason::Conflict))
            }
            AppError::SessionsChanged => Self::new(ErrorCode::Aborted, message)
                .with_detail(info(ErrorReason::SessionsChanged)),
            AppError::SessionsOutside { names } => {
                Self::failed_precondition(message).with_detail(detail(&ErrorInfo {
                    reason: ErrorReason::SessionsOutside.into(),
                    related: names,
                    ..Default::default()
                }))
            }
            AppError::InUse { used_by } => {
                Self::failed_precondition(message).with_detail(detail(&ErrorInfo {
                    reason: ErrorReason::InUse.into(),
                    related: used_by,
                    ..Default::default()
                }))
            }
            AppError::MissingReference { field, name } => Self::failed_precondition(message)
                .with_detail(detail(&ErrorInfo {
                    reason: ErrorReason::MissingReference.into(),
                    field,
                    related: name.into_iter().collect(),
                    ..Default::default()
                })),
            AppError::BoothExists { name } => {
                Self::failed_precondition(message).with_detail(detail(&ErrorInfo {
                    reason: ErrorReason::BoothExists.into(),
                    related: vec![name],
                    ..Default::default()
                }))
            }
            AppError::NotReady(reason) => {
                Self::failed_precondition(message).with_detail(info(reason))
            }
            AppError::ImageTooLarge => {
                Self::resource_exhausted(message).with_detail(info(ErrorReason::ImageTooLarge))
            }
            AppError::ImageStorage => {
                Self::unavailable(message).with_detail(info(ErrorReason::ImageStorageFailed))
            }
            // 詳細はログにだけ残し、応答には含めない。
            AppError::Db(source) if is_connection_failure(&source) => {
                tracing::error!(error = %source, "database unavailable");
                Self::unavailable("database unavailable")
            }
            AppError::Db(source) => {
                tracing::error!(error = %source, "database operation failed");
                Self::internal("internal error")
            }
            AppError::Internal(source) => {
                tracing::error!(error = format!("{source:#}"), "internal error");
                Self::internal("internal error")
            }
        }
    }
}

fn info(reason: ErrorReason) -> ErrorDetail {
    detail(&ErrorInfo {
        reason: reason.into(),
        ..Default::default()
    })
}

fn detail(info: &ErrorInfo) -> ErrorDetail {
    ErrorDetail::from_message("denpafest.admin.v1.ErrorInfo", info)
}

/// 待てば直る見込みのある、接続の失敗か。
fn is_connection_failure(error: &toasty::Error) -> bool {
    // やり直しても続いた競合も、待てば直る。
    if error.is_connection_lost() || error.is_connection_pool() || error.is_serialization_failure()
    {
        return true;
    }
    let mut source = std::error::Error::source(error);
    while let Some(error) = source {
        if let Some(code) = error
            .downcast_ref::<tokio_postgres::Error>()
            .and_then(|error| error.code())
        {
            return is_temporary(code.code());
        }
        source = error.source();
    }
    false
}

/// 接続の異常（08）、接続数などの不足（53）、停止中と起動中（57P）のコード
fn is_temporary(sqlstate: &str) -> bool {
    ["08", "53", "57P"].iter().any(|c| sqlstate.starts_with(c))
}

#[cfg(test)]
mod tests {
    use super::is_temporary;

    #[test]
    fn separates_outages_from_other_database_errors() {
        // 57P01: 停止処理中、57P03: 起動中、53300: 接続数の上限
        for code in ["57P01", "57P03", "53300", "08006"] {
            assert!(is_temporary(code), "{code}");
        }
        // 23505: 一意制約、42P01: テーブルがない、57014: 問い合わせの取り消し
        for code in ["23505", "42P01", "57014"] {
            assert!(!is_temporary(code), "{code}");
        }
    }
}
