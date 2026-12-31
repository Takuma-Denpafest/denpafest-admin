use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
};
use serde_json::Value;

const ACCESS_KEY_ID: &str = "test-access-key";

/// S3互換ストレージの代わり。バケットは `public` だけがあり、`json/` だけに書き込める。
#[derive(Clone)]
pub struct Storage {
    pub endpoint: String,
    state: Arc<Mutex<Contents>>,
}

#[derive(Default)]
struct Contents {
    files: BTreeMap<String, Value>,
    writes: usize,
    /// ここに書き込もうとすると失敗する
    broken: Option<&'static str>,
}

impl Storage {
    pub async fn start() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let storage = Self {
            endpoint: format!("http://{}", listener.local_addr().unwrap()),
            state: Arc::default(),
        };
        let app = Router::new().fallback(handle).with_state(storage.clone());
        tokio::spawn(async move { axum::serve(listener, app).await });
        storage
    }

    /// 同期先を設定する要求
    pub fn settings(&self, version: &Value) -> Value {
        serde_json::json!({
            "version": version,
            "endpoint": self.endpoint,
            "bucket": "public",
            "accessKeyId": ACCESS_KEY_ID,
            "secretAccessKey": "test-secret-key",
        })
    }

    pub fn files(&self) -> BTreeMap<String, Value> {
        self.state.lock().unwrap().files.clone()
    }

    pub fn writes(&self) -> usize {
        self.state.lock().unwrap().writes
    }

    pub fn break_at(&self, path: Option<&'static str>) {
        self.state.lock().unwrap().broken = path;
    }
}

async fn handle(
    State(storage): State<Storage>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let authorization = headers[header::AUTHORIZATION].to_str().unwrap();
    if !authorization.contains(&format!("Credential={ACCESS_KEY_ID}/")) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Some(path) = uri.path().strip_prefix("/public/") else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let query = uri.query().unwrap_or_default();
    if method == Method::POST && query.contains("uploads") {
        return "<InitiateMultipartUploadResult><UploadId>1</UploadId></InitiateMultipartUploadResult>"
            .into_response();
    }
    if method == Method::DELETE && query.contains("uploadId=1") {
        return StatusCode::NO_CONTENT.into_response();
    }
    assert_eq!((&method, query), (&Method::PUT, ""), "{uri}");
    assert_eq!(
        headers[header::CONTENT_TYPE],
        "application/json; charset=utf-8"
    );
    let mut state = storage.state.lock().unwrap();
    if state.broken == Some(path) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    state.writes += 1;
    let file = serde_json::from_slice(&body).unwrap();
    state.files.insert(path.to_owned(), file);
    [(header::ETAG, "\"1\"")].into_response()
}
