mod images;

use std::net::{IpAddr, SocketAddr};

use anyhow::Context;
use axum::{
    Router,
    extract::{ConnectInfo, Request},
    middleware::{Next, from_fn_with_state},
    response::Response,
    routing::get,
};
use http::StatusCode;
use toasty::Db;
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, RequestId, SetRequestIdLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{access::Access, config::Config, images::ImageStore, publish::Publisher, rpc};

/// 接続元のアドレス。ログインの失敗を数えるのに使う。
#[derive(Debug, Clone, Copy)]
pub struct ClientIp(pub IpAddr);

pub async fn serve(config: &Config, db: Db) -> anyhow::Result<()> {
    let images = ImageStore::new((&config.images).into());
    let publisher = Publisher::new(db.clone(), config.secret_key.clone(), images.clone())?;
    let app = app(db.clone(), config, &images, &publisher)?;
    let listener = tokio::net::TcpListener::bind(config.listen_addr)
        .await
        .with_context(|| format!("failed to listen on {}", config.listen_addr))?;
    tracing::info!("listening on http://{}", config.listen_addr);
    tokio::spawn(publisher.run_periodically());
    tokio::spawn(images.clean_up_periodically(db));
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

/// APIは `/api` の下、それ以外は画面を配信する。
pub fn app(
    db: Db,
    config: &Config,
    images: &ImageStore,
    publisher: &Publisher,
) -> anyhow::Result<Router> {
    let access = Access::new(db, config.secret_key.clone())?;
    let mut app = Router::new()
        // プロセスが動いているかだけを返す。DBの状態は StatusService で見る。
        .route("/healthz", get(async || StatusCode::OK))
        .merge(images::router(access.clone(), images.clone()))
        .nest_service(
            "/api",
            rpc::router(&access, images, publisher).into_axum_service(),
        );

    if let Some(dir) = &config.static_dir {
        // 画面のURLを直接開いたときも index.html を返す。
        app = app
            .nest_service("/assets", ServeDir::new(dir.join("assets")))
            .fallback_service(ServeDir::new(dir).fallback(ServeFile::new(dir.join("index.html"))));
    }

    // 問い合わせ番号（x-request-id）を全リクエストに付け、ログと応答の両方に出す。
    Ok(app
        .layer(from_fn_with_state(config.trust_forwarded_for, client_ip))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(TraceLayer::new_for_http().make_span_with(|req: &Request| {
            let id = req
                .extensions()
                .get::<RequestId>()
                .and_then(|id| id.header_value().to_str().ok())
                .unwrap_or_default();
            tracing::info_span!("request", id, method = %req.method(), path = req.uri().path())
        }))
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid)))
}

async fn client_ip(
    axum::extract::State(trust_forwarded_for): axum::extract::State<bool>,
    mut req: Request,
    next: Next,
) -> Response {
    // 左側は利用者が自由に書けるので、直前のプロキシが足した右端だけを使う。
    let forwarded = trust_forwarded_for
        .then(|| req.headers().get_all("x-forwarded-for").iter().next_back())
        .flatten()
        .and_then(|value| value.to_str().ok()?.rsplit(',').next()?.trim().parse().ok());
    let peer = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip());
    if let Some(ip) = forwarded.or(peer) {
        req.extensions_mut().insert(ClientIp(ip));
    }
    next.run(req).await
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
