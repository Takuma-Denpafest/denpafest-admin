use axum::{
    Router,
    body::{Body, Bytes},
};
use clap::Parser;
use denpafest_admin::{
    config::{Cli, Config},
    db,
    images::ImageStore,
    publish::Publisher,
};
use http::{HeaderMap, Request, Response, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::Value;
use toasty::Db;
use tower::ServiceExt;
use uuid::Uuid;

pub fn config() -> Config {
    Cli::parse_from([
        "test",
        "--database-url=unused",
        "--secret-key=dGVzdC10ZXN0LXRlc3QtdGVzdC10ZXN0LXRlc3QtdGVzdA==",
        "--trust-forwarded-for",
        "--image-endpoint=http://127.0.0.1:1",
        "--image-bucket=images",
        "--image-access-key-id=test-access-key",
        "--image-secret-access-key=test-secret-key",
    ])
    .config
}

/// 写真の保存先はつながらない。写真を使うテストでは [`app_with`] を使う。
pub fn app(db: Db) -> Router {
    app_with(db, &images(&config().images.image_endpoint))
}

pub fn app_with(db: Db, images: &ImageStore) -> Router {
    let publisher = publisher(db.clone(), images);
    denpafest_admin::http::app(db, &config(), images, &publisher).unwrap()
}

pub fn images(endpoint: &str) -> ImageStore {
    let mut config = config();
    endpoint.clone_into(&mut config.images.image_endpoint);
    ImageStore::new((&config.images).into())
}

/// 定期の同期を始めていない。テストから `publish(None)` を呼ぶ。
pub fn publisher(db: Db, images: &ImageStore) -> Publisher {
    Publisher::new(db, config().secret_key, images.clone()).unwrap()
}

/// 1人の利用者。ログインすると、以後の呼び出しにCookieを付ける。
#[derive(Clone)]
pub struct Client {
    app: Router,
    cookie: Option<String>,
    ip: &'static str,
    year: Option<&'static str>,
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

impl Client {
    pub fn new(app: &Router) -> Self {
        Self {
            app: app.clone(),
            cookie: None,
            ip: "10.0.0.1",
            year: None,
        }
    }

    pub fn with_ip(mut self, ip: &'static str) -> Self {
        self.ip = ip;
        self
    }

    /// 操作する年度を選ぶ。
    pub fn with_year(mut self, year: &'static str) -> Self {
        self.year = Some(year);
        self
    }

    /// 同じ利用者のまま、別に作ったサーバーを使う。
    pub fn on(mut self, app: &Router) -> Self {
        self.app = app.clone();
        self
    }

    /// RPCではないHTTPの処理を呼ぶ。
    pub async fn send(&self, request: http::request::Builder, body: Vec<u8>) -> Response<Bytes> {
        let mut request = request;
        if let Some(cookie) = &self.cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let request = request.body(Body::from(body)).unwrap();
        let response = self.app.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        Response::from_parts(parts, body.collect().await.unwrap().to_bytes())
    }

    pub async fn call(&self, method: &str, body: Value) -> Reply {
        let mut request = Request::post(format!("/api/denpafest.admin.v1.{method}"))
            .header(header::CONTENT_TYPE, "application/json")
            // 左側は偽の値。右端だけが使われる。
            .header("x-forwarded-for", format!("192.0.2.1, {}", self.ip));
        if let Some(cookie) = &self.cookie {
            request = request.header(header::COOKIE, cookie);
        }
        if let Some(year) = self.year {
            request = request.header("festival-year", year);
        }
        let response = self
            .app
            .clone()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let (parts, body) = response.into_parts();
        assert!(parts.headers.contains_key("x-request-id"));
        let body = body.collect().await.unwrap().to_bytes();
        Reply {
            status: parts.status,
            headers: parts.headers,
            body: serde_json::from_slice(&body).unwrap(),
        }
    }

    pub async fn log_in(&mut self, password: &str) -> Reply {
        let reply = self
            .call(
                "AuthService/Login",
                serde_json::json!({ "password": password }),
            )
            .await;
        if let Some(cookie) = reply.headers.get(header::SET_COOKIE) {
            let (pair, _) = cookie.to_str().unwrap().split_once(';').unwrap();
            self.cookie = Some(pair.to_owned());
        }
        reply
    }
}

impl Reply {
    pub fn ok(self) -> Value {
        assert_eq!(self.status, StatusCode::OK, "{}", self.body);
        self.body
    }

    /// Connectのコード
    pub fn code(&self) -> &str {
        self.body["code"].as_str().unwrap_or("ok")
    }
}

/// テストごとに空のDBを作り、終わったら消す。
pub struct TestDb {
    admin_url: String,
    name: String,
}

impl TestDb {
    pub async fn create() -> (Self, Db) {
        let admin_url = std::env::var("DATABASE_URL").expect("DATABASE_URL is required");
        let name = format!("test_{}", Uuid::new_v4().simple());
        execute(&admin_url, &format!("CREATE DATABASE {name}")).await;

        let test_db = Self { admin_url, name };
        let db = db::connect(&test_db.url()).await.unwrap();
        (test_db, db)
    }

    pub fn url(&self) -> String {
        let (server, _) = self
            .admin_url
            .rsplit_once('/')
            .expect("URL with a database name");
        format!("{server}/{}", self.name)
    }

    pub async fn drop(self) {
        let sql = format!("DROP DATABASE {} WITH (FORCE)", self.name);
        execute(&self.admin_url, &sql).await;
    }
}

async fn execute(url: &str, sql: &str) {
    let mut db = Db::builder().connect(url).await.unwrap();
    toasty::sql::statement(sql).exec(&mut db).await.unwrap();
}

/// 途中で切れるように、DBとの間に中継を挟む。中継を止めるとすべての接続が切れる。
pub async fn proxy(url: &str) -> (String, tokio::task::JoinHandle<()>) {
    let (credentials, rest) = url.rsplit_once('@').expect("URL with a user name");
    let (upstream, name) = rest.split_once('/').expect("URL with a database name");
    let upstream = upstream.to_owned();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let mut connections = tokio::task::JoinSet::new();
        while let Ok((mut client, _)) = listener.accept().await {
            let upstream = upstream.clone();
            connections.spawn(async move {
                let mut server = tokio::net::TcpStream::connect(upstream).await.unwrap();
                let _ = tokio::io::copy_bidirectional(&mut client, &mut server).await;
            });
        }
    });
    (format!("{credentials}@{addr}/{name}"), task)
}
