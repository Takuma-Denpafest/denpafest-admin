use denpafest_admin::{
    model::{Festival, FestivalStatus, Publication, PublicationStatus, PublishFailure},
    proto::denpafest::admin::v1::ErrorReason,
    publish::Publisher,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    audit::restore,
    booth::{Setup, get, info, save, setup},
    event,
    image::upload,
    login::{session, start},
    news,
    storage::Storage,
    support::{Client, Reply, app_with, images, publisher},
};

async fn status(client: &Client) -> Value {
    client
        .call("SyncService/GetSyncStatus", json!({}))
        .await
        .ok()
}

async fn publish_festival(client: &Client, closing_year: i32) -> Reply {
    let body = json!({ "closingYear": closing_year });
    client.call("FestivalService/PublishFestival", body).await
}

async fn set_destination(client: &Client, changes: Value, storage: &Storage) -> Reply {
    let mut body = storage.settings(&status(client).await["settingsVersion"]);
    for (key, value) in changes.as_object().unwrap() {
        body[key] = value.clone();
    }
    client.call("SyncService/UpdateSyncDestination", body).await
}

async fn publish_now(client: &Client) -> Value {
    client.call("SyncService/PublishNow", json!({})).await.ok()
}

async fn publications(client: &Client) -> Vec<Value> {
    let body = client
        .call("SyncService/ListPublications", json!({}))
        .await
        .ok();
    body["items"].as_array().cloned().unwrap_or_default()
}

/// 公開中の年度、公開にした出展、同期先がそろった状態
pub async fn ready() -> (Setup, Storage, Publisher) {
    let s = setup().await;
    let storage = Storage::start().await;
    publish_festival(&s.admin, 0).await.ok();
    set_destination(&s.admin, json!({}), &storage).await.ok();
    let session = json!({ "festivalDayId": s.day, "startsAt": "10:00", "endsAt": "15:30" });
    let content = json!({
        "status": "PUBLISH_STATUS_PUBLISHED",
        "sessions": [session],
        "menu": [{ "name": "8個入り", "price": 500 }],
    });
    save(&s.admin, &s.booth, content).await.ok();
    save(&s.admin, &s.booth, json!({ "locationId": s.location }))
        .await
        .ok();
    let publisher = publisher(s.db.clone(), &images(&storage.endpoint));
    (s, storage, publisher)
}

#[tokio::test]
async fn publishes_only_when_something_changed() {
    let (s, storage, publisher) = ready().await;
    let body = status(&s.admin).await;
    assert_eq!(body["needsPublish"], true);
    assert!(body.get("lastSuccess").is_none());
    let live = |body: Value| body["liveState"].clone();
    assert_eq!(
        live(get(&s.member, &s.booth).await.ok()),
        "LIVE_STATE_WAITING"
    );

    publisher.publish(None).await.unwrap().unwrap();
    let files = storage.files();
    let names: Vec<_> = files.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "json/booths.json",
            "json/bus.json",
            "json/events.json",
            "json/festival.json",
            "json/karaoke.json",
            "json/locations.json",
            "json/news.json",
            "json/sponsors.json",
        ]
    );
    let mut booths = files["json/booths.json"].clone();
    let generated_at = booths["generated_at"].take();
    assert!(generated_at.as_str().unwrap().ends_with("+09:00"));
    assert_eq!(
        booths,
        json!({
            "schema_version": 1,
            "generated_at": null,
            "booths": [{
                "id": s.booth,
                "name": "たこ焼き",
                "org_name": "模擬店A",
                "org_type": "commercial",
                "description": null,
                "images": [],
                "location_id": s.location,
                "sessions": [{
                    "starts_at": "2027-11-06T10:00:00+09:00",
                    "ends_at": "2027-11-06T15:30:00+09:00",
                }],
                "menu": [{ "name": "8個入り", "price": 500, "description": null, "image": null }],
            }],
        })
    );
    assert_eq!(
        files["json/festival.json"]["days"][0]["opens_at"],
        "2027-11-06T10:00:00+09:00"
    );
    assert_eq!(live(get(&s.member, &s.booth).await.ok()), "LIVE_STATE_LIVE");

    // 変わっていなければ、何も書き込まず、履歴も増やさない。
    assert!(publisher.publish(None).await.unwrap().is_none());
    assert!(publish_now(&s.admin).await.get("publication").is_none());
    assert_eq!(
        (storage.writes(), publications(&s.admin).await.len()),
        (8, 1)
    );

    save(&s.member, &s.booth, json!({ "name": "たこ焼き屋" }))
        .await
        .ok();
    assert_eq!(
        live(get(&s.member, &s.booth).await.ok()),
        "LIVE_STATE_LIVE_WITH_CHANGES"
    );
    assert_eq!(
        status(&s.admin).await["changes"],
        json!([{ "document": "DOCUMENT_BOOTHS", "kind": "KIND_CHANGED", "names": ["たこ焼き屋"] }])
    );
    let publication = publish_now(&s.admin).await["publication"].clone();
    assert_eq!(publication["status"], "STATUS_SUCCEEDED");
    assert_eq!(publication["organizationName"], "実行委員会");
    assert_eq!(
        storage.files()["json/booths.json"]["booths"][0]["name"],
        "たこ焼き屋"
    );

    // 下書きに戻すと、次の公開で消える。
    let draft = json!({ "status": "PUBLISH_STATUS_DRAFT" });
    save(&s.member, &s.booth, draft).await.ok();
    assert_eq!(status(&s.admin).await["changes"][0]["kind"], "KIND_REMOVED");
    publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(storage.files()["json/booths.json"]["booths"], json!([]));
    s.test_db.drop().await;
}

#[tokio::test]
async fn the_timetable_is_published_in_order() {
    let (s, storage, publisher) = ready().await;
    let body = json!({ "id": s.day });
    let day = s
        .admin
        .call("FestivalDayService/GetFestivalDay", body)
        .await
        .ok();
    let mut content = day["content"].clone();
    content["timetable"] = json!([
        { "startsAt": "16:00", "label": "閉場", "color": "#ff0000" },
        { "startsAt": "10:00", "label": "開場", "color": "#00ff00" },
    ]);
    let body = json!({ "id": s.day, "version": day["version"], "content": content });
    s.admin
        .call("FestivalDayService/UpdateFestivalDay", body)
        .await
        .ok();
    publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(
        storage.files()["json/festival.json"]["days"][0]["timetable"],
        json!([
            { "starts_at": "2027-11-06T10:00:00+09:00", "label": "開場", "color": "#00ff00" },
            { "starts_at": "2027-11-06T16:00:00+09:00", "label": "閉場", "color": "#ff0000" },
        ])
    );
    s.test_db.drop().await;
}

#[tokio::test]
async fn events_and_news_are_published() {
    let (s, storage, publisher) = ready().await;
    let app = app_with(s.db.clone(), &images(&storage.endpoint));
    let (admin, member) = (s.admin.clone().on(&app), s.member.clone().on(&app));
    let image = upload(&member, &s.organization).await;
    let published = "PUBLISH_STATUS_PUBLISHED";

    let (live, reply) = event::create(&member, &s.organization, "ライブ").await;
    reply.ok();
    let content = json!({
        "status": published,
        "sessions": [event::session(&s, "14:00", "15:00"), event::session(&s, "11:00", "12:00")],
        "imageIds": [image],
    });
    event::save(&member, &live, content).await.ok();
    let (_, reply) = event::create(&member, &s.organization, "下書き").await;
    reply.ok();
    let (notice, reply) = news::create(&member, &s.organization, "売り切れ").await;
    reply.ok();
    let content = json!({ "status": published, "body": "完売しました", "important": true });
    news::save(&admin, &notice, content).await.ok();

    publisher.publish(None).await.unwrap().unwrap();
    let files = storage.files();
    assert_eq!(
        files["json/events.json"]["events"],
        json!([{
            "id": live,
            "title": "ライブ",
            "org_name": "模擬店A",
            "org_type": "commercial",
            "description": null,
            "images": [format!("images/{image}.webp")],
            "location_id": null,
            "sessions": [
                {
                    "starts_at": "2027-11-06T11:00:00+09:00",
                    "ends_at": "2027-11-06T12:00:00+09:00",
                },
                {
                    "starts_at": "2027-11-06T14:00:00+09:00",
                    "ends_at": "2027-11-06T15:00:00+09:00",
                },
            ],
        }])
    );
    let sent = &files["json/news.json"]["news"];
    assert_eq!(sent.as_array().unwrap().len(), 1);
    assert_eq!(sent[0]["body"], "完売しました");
    assert_eq!(sent[0]["important"], true);
    assert_eq!(sent[0]["org_name"], "模擬店A");
    let before = news::get(&member, &notice).await.ok();
    assert_eq!(before["liveState"], "LIVE_STATE_LIVE");

    // 削除しても、内容と作った日時を元に戻せる。
    for (method, id, version) in [
        ("NewsService/DeleteNews", &notice, &before["version"]),
        (
            "EventService/DeleteEvent",
            &live,
            &event::get(&member, &live).await.ok()["version"],
        ),
    ] {
        let body = json!({ "id": id, "version": version });
        member.call(method, body).await.ok();
        restore(&admin, id).await.ok();
    }
    let after = news::get(&member, &notice).await.ok();
    assert_eq!(after["content"], before["content"]);
    let minute = |body: &Value| body["createdAt"].as_str().unwrap()[..16].to_owned();
    assert_eq!(minute(&after), minute(&before));
    let restored = event::get(&member, &live).await.ok();
    assert_eq!(restored["content"]["imageIds"], json!([image]));
    assert_eq!(restored["liveState"], "LIVE_STATE_LIVE");
    s.test_db.drop().await;
}

#[tokio::test]
async fn failures_keep_the_last_result_and_are_retried_in_full() {
    let (mut s, storage, publisher) = ready().await;
    publisher.publish(None).await.unwrap().unwrap();

    // 途中で失敗すると、内容を元に戻しても全部を書き直す。
    save(&s.admin, &s.booth, json!({ "name": "焼きそば" }))
        .await
        .ok();
    storage.break_at(Some("public/json/events.json"));
    let failed = publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(failed.failure, Some(PublishFailure::DestinationFailed));
    save(&s.admin, &s.booth, json!({ "name": "たこ焼き" }))
        .await
        .ok();
    let body = status(&s.admin).await;
    assert_eq!(body["needsPublish"], true);
    assert!(body.get("changes").is_none(), "{body}");
    assert_eq!(body["latest"]["status"], "STATUS_FAILED");
    assert_eq!(body["lastSuccess"]["status"], "STATUS_SUCCEEDED");

    // 定期の同期で同じ失敗が続いても、履歴は1件のまま。すぐに公開した分は残す。
    publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(publications(&s.admin).await.len(), 2);
    let failure = publish_now(&s.admin).await["publication"]["failure"].clone();
    assert_eq!(failure["reason"], "ERROR_REASON_DESTINATION_FAILED");
    assert_eq!(publications(&s.admin).await.len(), 3);

    storage.break_at(None);
    let writes = storage.writes();
    publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(storage.writes(), writes + 8);
    assert_eq!(status(&s.admin).await.get("needsPublish"), None);

    // 途中でサーバーが止まった公開は、次の公開で失敗として閉じ、書き直す。
    let mut stopped = Publication::filter_by_id(
        publications(&s.admin).await[0]["id"]
            .as_str()
            .unwrap()
            .parse::<Uuid>()
            .unwrap(),
    )
    .first()
    .exec(&mut s.db)
    .await
    .unwrap()
    .unwrap();
    stopped
        .update()
        .status(PublicationStatus::Running)
        .exec(&mut s.db)
        .await
        .unwrap();
    publisher.publish(None).await.unwrap().unwrap();
    let items = publications(&s.admin).await;
    assert_eq!(items[0]["status"], "STATUS_SUCCEEDED");
    assert_eq!(items[1]["failure"]["reason"], "ERROR_REASON_INTERRUPTED");
    s.test_db.drop().await;
}

#[tokio::test]
async fn invalid_data_is_not_sent() {
    let (s, storage, publisher) = ready().await;
    // 使っている出展を消してから、最後の開催日を消す。
    let version = get(&s.admin, &s.booth).await.ok()["version"].clone();
    let body = json!({ "id": s.booth, "version": version });
    s.admin.call("BoothService/DeleteBooth", body).await.ok();
    let version =
        crate::booth::version(&s.admin, "FestivalDayService/ListFestivalDays", &s.day).await;
    let body = json!({ "id": s.day, "version": version });
    s.admin
        .call("FestivalDayService/DeleteFestivalDay", body)
        .await
        .ok();
    let failed = publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(failed.failure, Some(PublishFailure::NoFestivalDays));
    assert_eq!(storage.writes(), 0);
    s.test_db.drop().await;
}

#[tokio::test]
async fn concurrent_requests_publish_once() {
    let (s, storage, publisher) = ready().await;
    let (a, b, c) = tokio::join!(
        publisher.publish(None),
        publisher.publish(None),
        publisher.publish(None)
    );
    let published = [a, b, c].map(|result| result.unwrap().is_some());
    assert_eq!(published.iter().filter(|published| **published).count(), 1);
    assert_eq!(storage.writes(), 8);
    s.test_db.drop().await;
}

#[tokio::test]
async fn destination_is_tested_and_its_keys_stay_secret() {
    let (test_db, mut db, _app, admin) = start().await;
    let storage = Storage::start().await;
    let reply = admin.call("SyncService/PublishNow", json!({})).await;
    assert_eq!(info(&reply).reason, ErrorReason::DestinationNotSet);

    for (changes, field, reason) in [
        (
            json!({ "endpoint": "example" }),
            "endpoint",
            ErrorReason::InvalidValue,
        ),
        (
            json!({ "endpoint": "http://127.0.0.1:1" }),
            "endpoint",
            ErrorReason::DestinationFailed,
        ),
        (
            json!({ "bucket": "a/b" }),
            "bucket",
            ErrorReason::InvalidValue,
        ),
        (
            json!({ "bucket": "missing" }),
            "bucket",
            ErrorReason::BucketNotFound,
        ),
        (
            json!({ "accessKeyId": "wrong" }),
            "secret_access_key",
            ErrorReason::DestinationDenied,
        ),
        (
            json!({ "accessKeyId": "" }),
            "access_key_id",
            ErrorReason::Required,
        ),
        (
            json!({ "secretAccessKey": "" }),
            "secret_access_key",
            ErrorReason::Required,
        ),
        (
            json!({ "accessKeyId": "", "secretAccessKey": "" }),
            "access_key_id",
            ErrorReason::Required,
        ),
    ] {
        let reply = set_destination(&admin, changes.clone(), &storage).await;
        let info = info(&reply);
        assert_eq!(
            (info.field.as_str(), info.reason),
            (field, reason.into()),
            "{changes}"
        );
    }
    assert!(status(&admin).await["settings"].get("endpoint").is_none());

    set_destination(&admin, json!({}), &storage).await.ok();
    assert!(storage.files().is_empty());
    let reply = admin.call("SyncService/PublishNow", json!({})).await;
    assert_eq!(info(&reply).reason, ErrorReason::NoPublishedFestival);

    // 鍵を入れ直さなくても、ほかの項目を変えられる。
    let keep = json!({ "accessKeyId": "", "secretAccessKey": "" });
    set_destination(&admin, keep, &storage).await.ok();
    let version = status(&admin).await["settingsVersion"].clone();
    let interval = json!({ "version": version, "intervalMinutes": 10 });
    let update = async || {
        admin
            .call("SyncService/UpdateSyncInterval", interval.clone())
            .await
    };
    update().await.ok();
    assert_eq!(update().await.code(), "aborted");
    assert_eq!(status(&admin).await["settings"]["intervalMinutes"], 10);

    // 監査ログには、鍵を除いた設定だけが残る。
    let logs = denpafest_admin::model::AuditLog::all()
        .exec(&mut db)
        .await
        .unwrap();
    let text = format!("{logs:?}");
    assert!(text.contains("interval_seconds") && text.contains("public"));
    assert!(!text.contains("test-access-key") && !text.contains("test-secret-key"));
    let list = admin
        .call(
            "AuditService/ListAuditLogs",
            json!({ "entityType": "ENTITY_TYPE_SYNC" }),
        )
        .await
        .ok();
    let id = list["items"][0]["id"].clone();
    let log = admin
        .call("AuditService/GetAuditLog", json!({ "id": id }))
        .await
        .ok();
    assert_eq!(log["before"]["sync"]["intervalMinutes"], 5);
    assert_eq!(log["after"]["sync"]["intervalMinutes"], 10);
    assert!(log.get("canRestore").is_none());
    test_db.drop().await;
}

#[tokio::test]
async fn publishing_a_year_closes_the_previous_one() {
    let (mut s, storage, publisher) = ready().await;
    publisher.publish(None).await.unwrap().unwrap();
    let create = json!({ "id": Uuid::new_v4(), "year": 2028, "edition": 2, "name": "次の電波祭" });
    s.admin
        .call("FestivalService/CreateFestival", create)
        .await
        .ok();
    let next = s.admin.clone().with_year("2028");

    // 開催日のない年度は公開できず、何も変わらない。
    let reply = publish_festival(&next, 2027).await;
    assert_eq!(info(&reply).reason, ErrorReason::NoFestivalDays);
    let content = json!({ "date": "2028-11-04", "opensAt": "10:00", "closesAt": "16:00" });
    next.call(
        "FestivalDayService/CreateFestivalDay",
        json!({ "id": Uuid::new_v4(), "content": content }),
    )
    .await
    .ok();
    // 確かめた年度と、確定する年度が違う。
    assert_eq!(publish_festival(&next, 0).await.code(), "aborted");
    assert_eq!(
        publish_festival(&s.member, 0).await.code(),
        "permission_denied"
    );
    publish_festival(&next, 2027).await.ok();
    publish_festival(&next, 2027).await.ok();

    let mut festivals = Festival::all().exec(&mut s.db).await.unwrap();
    festivals.sort_by_key(|festival| festival.year);
    let statuses: Vec<_> = festivals.iter().map(|festival| festival.status).collect();
    assert_eq!(
        statuses,
        [FestivalStatus::Closed, FestivalStatus::Published]
    );
    assert_eq!(session(&s.member).await.code(), "unauthenticated");
    let old = s.admin.clone().with_year("2027");
    assert_eq!(
        publish_festival(&old, 2028).await.code(),
        "failed_precondition"
    );

    publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(storage.files()["json/festival.json"]["year"], 2028);
    assert_eq!(storage.files()["json/booths.json"]["booths"], json!([]));
    s.test_db.drop().await;
}

#[tokio::test]
async fn only_one_year_is_published_at_a_time() {
    let (test_db, mut db, _app, admin) = start().await;
    let mut clients = Vec::new();
    for year in ["2028", "2029"] {
        let number: i32 = year.parse().unwrap();
        let body = json!({ "id": Uuid::new_v4(), "year": number, "edition": 2, "name": year });
        admin
            .call("FestivalService/CreateFestival", body)
            .await
            .ok();
        let client = admin.clone().with_year(year);
        let content =
            json!({ "date": format!("{year}-11-04"), "opensAt": "10:00", "closesAt": "16:00" });
        let body = json!({ "id": Uuid::new_v4(), "content": content });
        client
            .call("FestivalDayService/CreateFestivalDay", body)
            .await
            .ok();
        clients.push(client);
    }
    let (a, b) = tokio::join!(
        publish_festival(&clients[0], 0),
        publish_festival(&clients[1], 0)
    );
    let mut codes = [a.code().to_owned(), b.code().to_owned()];
    codes.sort();
    assert_eq!(codes, ["aborted", "ok"]);
    let published = Festival::filter(Festival::fields().status().eq(FestivalStatus::Published))
        .exec(&mut db)
        .await
        .unwrap();
    assert_eq!(published.len(), 1);
    test_db.drop().await;
}
