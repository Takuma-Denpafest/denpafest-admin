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

/// S3互換ストレージの代わり。バケットは、同期先の `public` と写真の `images` だけがある。
#[derive(Clone)]
pub struct Storage {
    pub endpoint: String,
    state: Arc<Mutex<Contents>>,
}

#[derive(Default)]
struct Contents {
    /// バケット名から始まるパスごとの中身
    files: BTreeMap<String, Bytes>,
    writes: usize,
    /// ここに書き込むか、ここを消そうとすると失敗する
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

    /// 同期先のJSON
    pub fn files(&self) -> BTreeMap<String, Value> {
        self.paths("public/json/")
            .into_iter()
            .map(|path| {
                let file = serde_json::from_slice(&self.read(&path)).unwrap();
                (path.trim_start_matches("public/").to_owned(), file)
            })
            .collect()
    }

    pub fn paths(&self, prefix: &str) -> Vec<String> {
        let state = self.state.lock().unwrap();
        let paths = state.files.keys().filter(|path| path.starts_with(prefix));
        paths.cloned().collect()
    }

    pub fn read(&self, path: &str) -> Bytes {
        self.state.lock().unwrap().files[path].clone()
    }

    pub fn write(&self, path: &str, content: Bytes) {
        let mut state = self.state.lock().unwrap();
        state.files.insert(path.to_owned(), content);
    }

    pub fn remove(&self, path: &str) {
        self.state.lock().unwrap().files.remove(path).unwrap();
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
    let path = uri.path().trim_start_matches('/');
    if !["public/", "images/"]
        .iter()
        .any(|bucket| path.starts_with(bucket))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    let query = uri.query().unwrap_or_default();
    if method == Method::POST && query.contains("uploads") {
        return "<InitiateMultipartUploadResult><UploadId>1</UploadId></InitiateMultipartUploadResult>"
            .into_response();
    }
    if method == Method::DELETE && query.contains("uploadId=1") {
        return StatusCode::NO_CONTENT.into_response();
    }
    let mut state = storage.state.lock().unwrap();
    let modified = (header::LAST_MODIFIED, "Fri, 01 Jan 2027 00:00:00 GMT");
    match method {
        Method::GET | Method::HEAD => match state.files.get(path) {
            Some(file) => ([(header::ETAG, "\"1\""), modified], file.clone()).into_response(),
            None => StatusCode::NOT_FOUND.into_response(),
        },
        Method::DELETE if state.broken == Some(path) => StatusCode::BAD_REQUEST.into_response(),
        Method::DELETE => {
            state.files.remove(path);
            StatusCode::NO_CONTENT.into_response()
        }
        Method::PUT => {
            let expected = if path.ends_with(".webp") {
                "image/webp"
            } else {
                "application/json; charset=utf-8"
            };
            assert_eq!(headers[header::CONTENT_TYPE], expected);
            if state.broken == Some(path) {
                return StatusCode::BAD_REQUEST.into_response();
            }
            state.writes += 1;
            state.files.insert(path.to_owned(), body);
            [(header::ETAG, "\"1\"")].into_response()
        }
        _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
    }
}
