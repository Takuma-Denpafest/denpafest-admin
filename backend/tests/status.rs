//! 本物のPostgreSQLを使い、HTTPの入口からDBまで通す。

#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "テストの準備の失敗は、その場で止めてよい"
)]

use axum::{Router, body::Body};
use denpafest_admin::{
    db,
    http::app,
    model::{Festival, FestivalStatus},
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use toasty::{Db, stmt::Uuid};
use tower::ServiceExt;

/// テストごとに空のDBを作り、終わったら消す。
struct TestDb {
    admin_url: String,
    name: String,
}

impl TestDb {
    async fn create() -> (Self, Db) {
        let admin_url = std::env::var("DATABASE_URL").expect("DATABASE_URL が必要です");
        let name = format!("test_{}", Uuid::new_v4().simple());
        execute(&admin_url, &format!("CREATE DATABASE {name}")).await;

        let test_db = Self { admin_url, name };
        let db = db::connect(&test_db.url()).await.unwrap();
        (test_db, db)
    }

    fn url(&self) -> String {
        let (server, _) = self.admin_url.rsplit_once('/').expect("DB名のあるURL");
        format!("{server}/{}", self.name)
    }

    async fn drop(self) {
        let sql = format!("DROP DATABASE {} WITH (FORCE)", self.name);
        execute(&self.admin_url, &sql).await;
    }
}

async fn execute(url: &str, sql: &str) {
    let mut db = Db::builder().connect(url).await.unwrap();
    toasty::sql::statement(sql).exec(&mut db).await.unwrap();
}

async fn get_status(app: &Router) -> (StatusCode, serde_json::Value) {
    let response = app
        .clone()
        .oneshot(
            Request::post("/api/denpafest.admin.v1.StatusService/GetStatus")
                .header("content-type", "application/json")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(response.headers().contains_key("x-request-id"));
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap())
}

async fn add_festival(db: &mut Db, year: i32, status: FestivalStatus) {
    toasty::create!(Festival {
        id: Uuid::new_v4(),
        year: year,
        edition: 1,
        name: format!("テスト{year}"),
        status: status,
    })
    .exec(db)
    .await
    .unwrap();
}

#[tokio::test]
async fn returns_only_the_published_festival() {
    let (test_db, mut db) = TestDb::create().await;
    let app = app(db.clone(), None);

    add_festival(&mut db, 2026, FestivalStatus::Closed).await;
    add_festival(&mut db, 2028, FestivalStatus::Preparing).await;
    let (status, body) = get_status(&app).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.get("publishedFestival").is_none(), "{body}");

    add_festival(&mut db, 2027, FestivalStatus::Published).await;
    let (_, body) = get_status(&app).await;
    assert_eq!(body["publishedFestival"]["year"], 2027);
    assert_eq!(body["publishedFestival"]["name"], "テスト2027");

    test_db.drop().await;
}

#[tokio::test]
async fn reports_unavailable_when_the_database_is_unreachable() {
    let (test_db, _) = TestDb::create().await;
    let (url, proxy) = proxy(&test_db.url()).await;
    let app = app(db::connect(&url).await.unwrap(), None);
    assert_eq!(get_status(&app).await.0, StatusCode::OK);

    proxy.abort();
    let _ = proxy.await;
    let (status, body) = get_status(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "unavailable");
    // 接続先などの内部の情報を返さない。
    assert_eq!(body["message"], "database unavailable");

    test_db.drop().await;
}

/// 途中で切れるように、DBとの間に中継を挟む。中継を止めるとすべての接続が切れる。
async fn proxy(url: &str) -> (String, tokio::task::JoinHandle<()>) {
    let (credentials, rest) = url.rsplit_once('@').expect("利用者名のあるURL");
    let (upstream, name) = rest.split_once('/').expect("DB名のあるURL");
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

#[tokio::test]
async fn migrations_can_be_applied_twice() {
    let (test_db, _db) = TestDb::create().await;
    db::connect(&test_db.url()).await.unwrap();
    test_db.drop().await;
}
