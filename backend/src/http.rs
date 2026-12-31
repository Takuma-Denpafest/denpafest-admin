use std::path::Path;

use anyhow::Context;
use axum::{Router, routing::get};
use http::{Request, StatusCode};
use toasty::Db;
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, RequestId, SetRequestIdLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{config::Config, rpc};

pub async fn serve(config: &Config, db: Db) -> anyhow::Result<()> {
    let listener = tokio::net::TcpListener::bind(config.listen_addr)
        .await
        .with_context(|| format!("failed to listen on {}", config.listen_addr))?;
    tracing::info!("listening on http://{}", config.listen_addr);
    axum::serve(listener, app(db, config.static_dir.as_deref()))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

/// APIは `/api` の下、それ以外は画面を配信する。
pub fn app(db: Db, static_dir: Option<&Path>) -> Router {
    let mut app = Router::new()
        // プロセスが動いているかだけを返す。DBの状態は StatusService で見る。
        .route("/healthz", get(async || StatusCode::OK))
        .nest_service("/api", rpc::router(db).into_axum_service());

    if let Some(dir) = static_dir {
        // 画面のURLを直接開いたときも index.html を返す。
        app = app
            .nest_service("/assets", ServeDir::new(dir.join("assets")))
            .fallback_service(ServeDir::new(dir).fallback(ServeFile::new(dir.join("index.html"))));
    }

    // 問い合わせ番号（x-request-id）を全リクエストに付け、ログと応答の両方に出す。
    app.layer(PropagateRequestIdLayer::x_request_id())
        .layer(
            TraceLayer::new_for_http().make_span_with(|req: &Request<_>| {
                let id = req
                    .extensions()
                    .get::<RequestId>()
                    .and_then(|id| id.header_value().to_str().ok())
                    .unwrap_or_default();
                tracing::info_span!("request", id, method = %req.method(), path = req.uri().path())
            }),
        )
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
}

/// Ctrl+C か、Kubernetesが送るSIGTERMを待つ。
async fn shutdown() {
    use tokio::signal::unix::{SignalKind, signal};

    let terminate = async {
        match signal(SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        () = terminate => {}
    }
}
