use connectrpc::ConnectError;

/// 各処理が返すエラー。Connectのコードへの変換はこのファイルだけで行う。
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database operation failed")]
    Db(#[from] toasty::Error),
}

impl From<AppError> for ConnectError {
    fn from(error: AppError) -> Self {
        match error {
            // 詳細はログにだけ残し、応答には含めない。
            AppError::Db(source) if is_connection_failure(&source) => {
                tracing::error!(error = %source, "database unavailable");
                Self::unavailable("database unavailable")
            }
            AppError::Db(source) => {
                tracing::error!(error = %source, "database operation failed");
                Self::internal("internal error")
            }
        }
    }
}

/// 待てば直る見込みのある、接続の失敗か。
fn is_connection_failure(error: &toasty::Error) -> bool {
    if error.is_connection_lost() || error.is_connection_pool() {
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
