//! 写真の受け取りと表示。大きなファイルを扱うので、RPCではなく通常のHTTPにする。

use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, Query, State, rejection::BytesRejection},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use connectrpc::{ConnectError, RequestContext};
use http::{HeaderMap, HeaderValue, header};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    access::{Access, FESTIVAL_YEAR, UPLOAD_IMAGE, VIEW_IMAGE},
    error::AppError,
    images::{CONTENT_TYPE, ImageStore, MAX_UPLOAD_BYTES},
    model::Image,
};

#[derive(Clone)]
struct Images {
    access: Access,
    store: ImageStore,
}

pub fn router(access: Access, store: ImageStore) -> Router {
    Router::new()
        .route("/api/images", post(upload))
        .route("/api/images/{id}", get(show))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))
        .with_state(Images { access, store })
}

/// 操作する年度。画像のタグからはヘッダーを付けられないので、URLに入れる。
#[derive(Deserialize)]
struct Year {
    year: i32,
}

#[derive(Deserialize)]
struct UploadParams {
    year: i32,
    organization_id: Uuid,
}

async fn upload(
    State(images): State<Images>,
    Query(params): Query<UploadParams>,
    headers: HeaderMap,
    body: Result<Bytes, BytesRejection>,
) -> Result<Response, HttpError> {
    let ctx = context(headers, params.year, UPLOAD_IMAGE);
    let mut auth = images
        .access
        .organization(&ctx, params.organization_id)
        .await?;
    let file = body.map_err(|_| AppError::ImageTooLarge)?;
    let id = images
        .store
        .upload(&mut auth.db, auth.resource.id, file)
        .await?;
    Ok(Json(json!({ "id": id })).into_response())
}

async fn show(
    State(images): State<Images>,
    Path(id): Path<Uuid>,
    Query(Year { year }): Query<Year>,
    headers: HeaderMap,
) -> Result<Response, HttpError> {
    images
        .access
        .image(&context(headers, year, VIEW_IMAGE), id)
        .await?;
    let content = images.store.read(&Image::key(id)).await?;
    Ok((
        [
            (header::CONTENT_TYPE, CONTENT_TYPE),
            // 同じIDの内容は変わらない。共用のPCに長く残さないように、1時間だけにする。
            (header::CACHE_CONTROL, "private, max-age=3600"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        content,
    )
        .into_response())
}

/// RPCと同じ判定を通すために、同じ形にそろえる。
fn context(mut headers: HeaderMap, year: i32, path: &str) -> RequestContext {
    headers.insert(FESTIVAL_YEAR, HeaderValue::from(year));
    RequestContext::new(headers).with_path(path)
}

/// RPCと同じ形のJSONで返すエラー
struct HttpError(AppError);

impl From<AppError> for HttpError {
    fn from(error: AppError) -> Self {
        Self(error)
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        let error = ConnectError::from(self.0);
        (
            error.http_status(),
            [(header::CONTENT_TYPE, "application/json")],
            error.to_json(),
        )
            .into_response()
    }
}
