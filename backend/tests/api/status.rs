use denpafest_admin::{
    db,
    model::{Festival, FestivalStatus},
};
use http::StatusCode;
use jiff::Timestamp;
use serde_json::json;
use toasty::Db;
use uuid::Uuid;

use crate::support::{Client, Reply, TestDb, app, proxy};

async fn get_status(client: &Client) -> Reply {
    client.call("StatusService/GetStatus", json!({})).await
}

async fn add_festival(db: &mut Db, year: i32, status: FestivalStatus) {
    toasty::create!(Festival {
        id: Uuid::new_v4(),
        year: year,
        edition: 1,
        name: format!("テスト{year}"),
        status: status,
        info_version: 1,
        changed_at: Timestamp::now(),
    })
    .exec(db)
    .await
    .unwrap();
}

#[tokio::test]
async fn returns_only_the_published_festival() {
    let (test_db, mut db) = TestDb::create().await;
    let client = Client::new(&app(db.clone()));

    add_festival(&mut db, 2026, FestivalStatus::Closed).await;
    add_festival(&mut db, 2028, FestivalStatus::Preparing).await;
    let body = get_status(&client).await.ok();
    assert!(body.get("publishedFestival").is_none(), "{body}");

    add_festival(&mut db, 2027, FestivalStatus::Published).await;
    let body = get_status(&client).await.ok();
    assert_eq!(body["publishedFestival"]["year"], 2027);
    assert_eq!(body["publishedFestival"]["name"], "テスト2027");

    test_db.drop().await;
}

#[tokio::test]
async fn reports_unavailable_when_the_database_is_unreachable() {
    let (test_db, _) = TestDb::create().await;
    let (url, proxy) = proxy(&test_db.url()).await;
    let client = Client::new(&app(db::connect(&url).await.unwrap()));
    get_status(&client).await.ok();

    proxy.abort();
    let _ = proxy.await;
    let Reply { status, body, .. } = get_status(&client).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["code"], "unavailable");
    // 接続先などの内部の情報を返さない。
    assert_eq!(body["message"], "database unavailable");

    test_db.drop().await;
}

#[tokio::test]
async fn migrations_can_be_applied_twice() {
    let (test_db, _db) = TestDb::create().await;
    db::connect(&test_db.url()).await.unwrap();
    test_db.drop().await;
}
