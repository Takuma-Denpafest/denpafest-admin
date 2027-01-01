use std::time::Duration;

use denpafest_admin::{
    change::Actor,
    error::AppError,
    images::ImageStore,
    model::{BoothImage, Festival, FestivalStatus, Image},
    unused_images::{ImageTotal, delete},
};
use http::StatusCode;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    audit::{logs, restore},
    booth::{Setup, get, save},
    image::{show, upload, with_storage},
    support::Client,
};

async fn usage(client: &Client) -> [u64; 4] {
    let usage = client
        .call("StorageService/GetImageUsage", json!({}))
        .await
        .ok();
    assert_eq!(usage["retentionDays"], 30);
    ["used", "recent", "expired", "pastYears"]
        .map(|state| usage[state]["count"].as_u64().unwrap_or_default())
}

async fn delete_now(client: &Client) -> Value {
    let reply = client.call("StorageService/DeleteUnusedImages", json!({}));
    reply.await.ok()["deleted"].clone()
}

/// 外してから30日が過ぎた後に消す。
async fn delete_later(s: &mut Setup, images: &ImageStore) -> Result<ImageTotal, AppError> {
    let festival = Festival::all().first().exec(&mut s.db).await.unwrap();
    let by = (Actor::default(), festival.unwrap().id);
    let now = Timestamp::now() + SignedDuration::from_hours(24 * 30 + 1);
    delete(s.db.clone(), images.clone(), by, now).await
}

fn path(id: &str) -> String {
    format!("images/images/{id}.webp")
}

/// 付けてから外した写真
async fn removed<const N: usize>(s: &Setup) -> [String; N] {
    let mut ids = Vec::new();
    for _ in 0..N {
        ids.push(upload(&s.member, &s.organization).await);
    }
    save(&s.member, &s.booth, json!({ "imageIds": ids }))
        .await
        .ok();
    save(&s.member, &s.booth, json!({ "imageIds": [] }))
        .await
        .ok();
    ids.try_into().unwrap()
}

#[tokio::test]
async fn removed_images_are_deleted_after_a_month_and_restoring_skips_them() {
    let (mut s, storage, images) = with_storage().await;
    let [kept, photo, menu, unsaved] = [
        upload(&s.member, &s.organization).await,
        upload(&s.member, &s.organization).await,
        upload(&s.member, &s.organization).await,
        upload(&s.member, &s.organization).await,
    ];
    let content = json!({
        "imageIds": [photo, kept],
        "menu": [{ "name": "8個入り", "price": 500, "imageId": menu }],
    });
    save(&s.member, &s.booth, content).await.ok();
    assert_eq!(usage(&s.admin).await, [3, 0, 0, 0]);
    save(
        &s.member,
        &s.booth,
        json!({ "imageIds": [kept], "menu": [] }),
    )
    .await
    .ok();
    assert_eq!(usage(&s.admin).await, [1, 2, 0, 0]);

    for method in ["GetImageUsage", "DeleteUnusedImages"] {
        let method = format!("StorageService/{method}");
        let reply = s.member.call(&method, json!({})).await;
        assert_eq!(reply.code(), "permission_denied");
    }
    // 外したばかりの写真は消えず、監査ログにも残らない。
    assert_eq!(delete_now(&s.admin).await.get("count"), None);
    let filter = json!({ "entityType": "ENTITY_TYPE_IMAGE" });
    assert_eq!(logs(&s.admin, filter.clone()).await.len(), 0);

    // 使っている写真は、前にほかのデータから外していても消えない。
    Image::filter_by_id(kept.parse::<Uuid>().unwrap())
        .update()
        .removed_at(Some(Timestamp::UNIX_EPOCH))
        .exec(&mut s.db)
        .await
        .unwrap();
    let deleted = delete_later(&mut s, &images).await.unwrap();
    assert_eq!(deleted.count, 2);
    assert!(deleted.size > 0);
    let mut expected = [path(&kept), path(&unsaved)];
    expected.sort();
    assert_eq!(storage.paths("images/"), expected);
    let response = show(&s.admin, &photo, 2027).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let log = logs(&s.admin, filter).await.remove(0);
    let detail = s
        .admin
        .call("AuditService/GetAuditLog", json!({ "id": log["id"] }))
        .await
        .ok();
    assert_eq!(detail["before"]["images"]["count"], 2);
    assert!(detail.get("restored").is_none(), "{detail}");

    restore(&s.admin, &s.booth).await.ok();
    let content = get(&s.member, &s.booth).await.ok()["content"].clone();
    assert_eq!(content["imageIds"], json!([kept]));
    assert_eq!(
        content["menu"],
        json!([{ "name": "8個入り", "price": 500 }])
    );
    s.test_db.drop().await;
}

#[tokio::test]
async fn unused_images_of_closed_years_are_deleted_at_once() {
    let (mut s, storage, _) = with_storage().await;
    let [_removed] = removed(&s).await;
    let used = upload(&s.member, &s.organization).await;
    save(&s.member, &s.booth, json!({ "imageIds": [used] }))
        .await
        .ok();
    Festival::filter_by_year(2027)
        .update()
        .status(FestivalStatus::Closed)
        .exec(&mut s.db)
        .await
        .unwrap();
    assert_eq!(usage(&s.admin).await, [1, 0, 0, 1]);
    assert_eq!(delete_now(&s.admin).await["count"], 1);
    assert_eq!(usage(&s.admin).await, [1, 0, 0, 0]);
    assert_eq!(storage.paths("images/"), [path(&used)]);
    s.test_db.drop().await;
}

#[tokio::test]
async fn an_image_being_saved_is_not_deleted() {
    let (mut s, storage, images) = with_storage().await;
    let [id] = removed(&s).await;
    let id: Uuid = id.parse().unwrap();

    // 保存と同じ順に、写真に印を付けてから、データに付ける。
    let mut db = s.db.clone();
    let mut tx = db.transaction().await.unwrap();
    Image::filter_by_id(id)
        .update()
        .used(true)
        .exec(&mut tx)
        .await
        .unwrap();
    let booth_id: Uuid = s.booth.parse().unwrap();
    toasty::create!(BoothImage {
        id: Uuid::now_v7(),
        booth_id: booth_id,
        image_id: id,
        position: 0,
    })
    .exec(&mut tx)
    .await
    .unwrap();
    let (deleted, ()) = tokio::join!(delete_later(&mut s, &images), async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        tx.commit().await.unwrap();
    });
    assert_eq!(deleted.unwrap(), ImageTotal::default());
    assert_eq!(storage.paths("images/").len(), 1);
    assert_eq!(usage(&s.admin).await, [1, 0, 0, 0]);
    s.test_db.drop().await;
}

#[tokio::test]
async fn a_failure_keeps_the_rest_and_records_what_was_deleted() {
    let (mut s, storage, images) = with_storage().await;
    let [_first, second, third] = removed(&s).await;
    storage.break_at(Some(path(&second).leak()));
    let error = delete_later(&mut s, &images).await.unwrap_err();
    assert!(matches!(error, AppError::ImageStorage), "{error:?}");
    assert_eq!(storage.paths("images/"), [path(&second), path(&third)]);
    assert_eq!(usage(&s.admin).await, [0, 2, 0, 0]);
    let filter = json!({ "entityType": "ENTITY_TYPE_IMAGE" });
    assert_eq!(logs(&s.admin, filter).await.len(), 1);

    storage.break_at(None);
    assert_eq!(delete_later(&mut s, &images).await.unwrap().count, 2);
    s.test_db.drop().await;
}
