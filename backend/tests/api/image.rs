use axum::body::Bytes;
use buffa::Message;
use denpafest_admin::{
    images::ImageStore,
    model::PublishFailure,
    proto::denpafest::admin::v1::{ErrorInfo, ErrorReason},
};
use http::{Request, Response, StatusCode, header};
use image::{DynamicImage, ImageFormat, RgbImage};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    booth::{Setup, get, info, save, setup},
    login::register,
    storage::Storage,
    support::{Client, app_with, images, publisher},
};

/// 写真の保存先を使えるようにした [`Setup`]
pub async fn with_storage() -> (Setup, Storage, ImageStore) {
    let mut s = setup().await;
    let storage = Storage::start().await;
    let images = images(&storage.endpoint);
    s.app = app_with(s.db.clone(), &images);
    s.admin = s.admin.on(&s.app);
    s.member = s.member.on(&s.app);
    (s, storage, images)
}

fn png() -> Vec<u8> {
    let mut file = std::io::Cursor::new(Vec::new());
    DynamicImage::from(RgbImage::new(20, 10))
        .write_to(&mut file, ImageFormat::Png)
        .unwrap();
    file.into_inner()
}

async fn send(client: &Client, organization: &str, file: Vec<u8>) -> Response<Bytes> {
    let uri = format!("/api/images?year=2027&organization_id={organization}");
    client.send(Request::post(uri), file).await
}

pub async fn upload(client: &Client, organization: &str) -> String {
    let response = send(client, organization, png()).await;
    assert_eq!(response.status(), StatusCode::OK, "{:?}", response.body());
    let body: Value = serde_json::from_slice(response.body()).unwrap();
    body["id"].as_str().unwrap().to_owned()
}

pub async fn show(client: &Client, id: &str, year: i32) -> Response<Bytes> {
    let uri = format!("/api/images/{id}?year={year}");
    client.send(Request::get(uri), Vec::new()).await
}

fn reason(response: &Response<Bytes>) -> ErrorReason {
    use base64::{Engine, engine::general_purpose::STANDARD_NO_PAD};
    let body: Value = serde_json::from_slice(response.body()).unwrap();
    let value = body["details"][0]["value"].as_str().unwrap();
    let bytes = STANDARD_NO_PAD.decode(value).unwrap();
    let info = ErrorInfo::decode_from_slice(&bytes).unwrap();
    info.reason.as_known().unwrap()
}

#[tokio::test]
async fn only_the_owner_and_admins_can_upload_and_see_images() {
    let (s, _storage, _) = with_storage().await;
    let (other, password) = register(&s.admin, "模擬店B").await;
    let mut stranger = Client::new(&s.app);
    stranger.log_in(&password).await.ok();
    let nobody = Client::new(&s.app);

    let id = upload(&s.member, &s.organization).await;
    let response = show(&s.member, &id, 2027).await;
    assert_eq!(response.headers()[header::CONTENT_TYPE], "image/webp");
    let shown = image::load_from_memory(response.body()).unwrap();
    assert_eq!((shown.width(), shown.height()), (20, 10));
    upload(&s.admin, &s.organization).await;
    assert_eq!(show(&s.admin, &id, 2027).await.status(), StatusCode::OK);

    let missing = Uuid::new_v4().to_string();
    for (response, expected) in [
        (
            show(&stranger, &id, 2027).await,
            ErrorReason::PermissionDenied,
        ),
        (show(&nobody, &id, 2027).await, ErrorReason::NotLoggedIn),
        (
            show(&nobody, &missing, 2027).await,
            ErrorReason::NotLoggedIn,
        ),
        (show(&s.member, &missing, 2027).await, ErrorReason::NotFound),
        (show(&s.member, &id, 2028).await, ErrorReason::NotFound),
        (
            send(&stranger, &s.organization, png()).await,
            ErrorReason::PermissionDenied,
        ),
        (
            send(&nobody, &s.organization, png()).await,
            ErrorReason::NotLoggedIn,
        ),
        (
            send(&s.member, &s.organization, b"text".to_vec()).await,
            ErrorReason::InvalidImage,
        ),
        (
            send(&s.member, &s.organization, vec![0; 10 * 1024 * 1024 + 1]).await,
            ErrorReason::ImageTooLarge,
        ),
    ] {
        assert_eq!(reason(&response), expected);
    }

    // ほかの団体の写真は、実行委員でも付けられない。
    let theirs = upload(&stranger, &other).await;
    for client in [&s.member, &s.admin] {
        let reply = save(client, &s.booth, json!({ "imageIds": [theirs] })).await;
        assert_eq!(info(&reply).reason, ErrorReason::ImageNotFound);
        assert_eq!(info(&reply).field, "image_ids");
        let menu = json!([{ "name": "お茶", "imageId": theirs }]);
        let reply = save(client, &s.booth, json!({ "menu": menu })).await;
        assert_eq!(info(&reply).field, "menu.0.image_id");
    }
    s.test_db.drop().await;
}

#[tokio::test]
async fn attached_images_can_be_restored_and_unused_ones_are_removed() {
    let (mut s, storage, images) = with_storage().await;
    let mut ids = Vec::new();
    for _ in 0..4 {
        ids.push(upload(&s.member, &s.organization).await);
    }
    let [first, second, menu, unused] = ids.try_into().unwrap();
    let reply = save(&s.member, &s.booth, json!({ "imageIds": [first, first] })).await;
    assert_eq!(reply.code(), "invalid_argument");
    let content = json!({
        "imageIds": [second, first],
        "menu": [{ "name": "8個入り", "price": 500, "imageId": menu }],
    });
    save(&s.member, &s.booth, content.clone()).await.ok();
    let saved = get(&s.member, &s.booth).await.ok()["content"].clone();
    assert_eq!(saved["imageIds"], json!([second, first]));
    assert_eq!(saved["menu"][0]["imageId"], menu);

    // 外した後の掃除でも、付けたことのある写真は残る。
    save(&s.member, &s.booth, json!({ "imageIds": [], "menu": [] }))
        .await
        .ok();
    let day_ago = Timestamp::now() - SignedDuration::from_hours(24);
    images.clean_up(&mut s.db, day_ago).await.unwrap();
    assert_eq!(storage.paths("images/").len(), 4);
    images.clean_up(&mut s.db, Timestamp::now()).await.unwrap();
    assert_eq!(storage.paths("images/").len(), 3);
    assert_eq!(
        show(&s.member, &unused, 2027).await.status(),
        StatusCode::NOT_FOUND
    );
    let reply = save(&s.member, &s.booth, json!({ "imageIds": [unused] })).await;
    assert_eq!(info(&reply).reason, ErrorReason::ImageNotFound);

    let logs = s
        .admin
        .call("AuditService/ListAuditLogs", json!({ "entityId": s.booth }))
        .await
        .ok();
    let version = get(&s.admin, &s.booth).await.ok()["version"].clone();
    let restore = json!({ "auditLogId": logs["items"][0]["id"], "currentVersion": version });
    s.admin.call("AuditService/Restore", restore).await.ok();
    assert_eq!(get(&s.member, &s.booth).await.ok()["content"], saved);
    s.test_db.drop().await;
}

#[tokio::test]
async fn used_images_are_sent_once_before_the_json() {
    let (s, storage, images) = with_storage().await;
    let publisher = publisher(s.db.clone(), &images);
    let [photo, menu, _draft] = [
        upload(&s.member, &s.organization).await,
        upload(&s.member, &s.organization).await,
        upload(&s.member, &s.organization).await,
    ];
    s.admin
        .call("FestivalService/PublishFestival", json!({}))
        .await
        .ok();
    let settings = storage.settings(&json!(1));
    s.admin
        .call("SyncService/UpdateSyncDestination", settings)
        .await
        .ok();
    let session = json!({ "festivalDayId": s.day, "startsAt": "10:00", "endsAt": "15:30" });
    let content = json!({
        "status": "PUBLISH_STATUS_PUBLISHED",
        "sessions": [session],
        "imageIds": [photo],
        "menu": [{ "name": "8個入り", "price": 500, "imageId": menu }],
    });
    save(&s.member, &s.booth, content).await.ok();

    // 本体を読めなければ、JSONも書き換えない。
    let [key, menu_key] = [&photo, &menu].map(|id| format!("images/{id}.webp"));
    let stored = storage.read(&format!("images/{menu_key}"));
    storage.remove(&format!("images/{menu_key}"));
    let failed = publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(failed.failure, Some(PublishFailure::ImageUnavailable));
    assert!(storage.files().is_empty());
    storage.write(&format!("images/{menu_key}"), stored);

    let failed = publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(failed.failure, None);
    let mut expected = [&key, &menu_key].map(|key| format!("public/{key}"));
    expected.sort();
    assert_eq!(storage.paths("public/images/"), expected);
    assert_eq!(
        storage.read(&format!("public/{key}")),
        storage.read(&format!("images/{key}"))
    );
    let booth = storage.files()["json/booths.json"]["booths"][0].clone();
    assert_eq!(booth["images"], json!([key]));
    assert_eq!(booth["menu"][0]["image"], menu_key);

    // 送った写真は送り直さず、使わなくなっても消さない。
    let writes = storage.writes();
    save(&s.member, &s.booth, json!({ "menu": [] })).await.ok();
    publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(storage.writes(), writes + 8);
    assert_eq!(storage.paths("public/images/"), expected);
    s.test_db.drop().await;
}
