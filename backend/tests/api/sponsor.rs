use denpafest_admin::proto::denpafest::admin::v1::ErrorReason;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    audit::restore,
    booth::{info, setup},
    image::upload,
    support::{Client, Reply, app_with, images},
    sync::ready,
};

async fn create(client: &Client, name: &str) -> String {
    let id = Uuid::new_v4().to_string();
    let body = json!({ "id": id, "name": name });
    client.call("SponsorService/CreateSponsor", body).await.ok();
    id
}

async fn get(client: &Client, id: &str) -> Value {
    client
        .call("SponsorService/GetSponsor", json!({ "id": id }))
        .await
        .ok()
}

/// 今の内容の一部を変えて保存する。
async fn save(client: &Client, id: &str, changes: Value) -> Reply {
    let mut body = get(client, id).await;
    for (key, value) in changes.as_object().unwrap() {
        body["content"][key] = value.clone();
    }
    let request = json!({ "id": id, "version": body["version"], "content": body["content"] });
    client.call("SponsorService/UpdateSponsor", request).await
}

async fn own_organization(client: &Client) -> String {
    let session = client.call("AuthService/GetSession", json!({})).await.ok();
    session["organization"]["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn sponsors_are_published_in_order() {
    let (s, storage, publisher) = ready().await;
    let app = app_with(s.db.clone(), &images(&storage.endpoint));
    let admin = s.admin.clone().on(&app);
    let photo = upload(&admin, &own_organization(&admin).await).await;

    let full = create(&admin, "電波商事").await;
    let name_only = create(&admin, "企業名だけ").await;
    create(&admin, "下書き").await;
    let published = json!({ "status": "PUBLISH_STATUS_PUBLISHED" });
    save(&admin, &name_only, published).await.ok();
    let content = json!({
        "status": "PUBLISH_STATUS_PUBLISHED",
        "url": "https://example.com/",
        "bannerImageId": photo,
        "personPhotoId": photo,
        "catch": "ひとこと",
    });
    save(&admin, &full, content).await.ok();
    let list = admin
        .call("SponsorService/ListSponsors", json!({}))
        .await
        .ok();
    let mut ids: Vec<_> = list["items"].as_array().unwrap().iter().collect();
    ids.reverse();
    let ids: Vec<_> = ids.iter().map(|item| item["id"].clone()).collect();
    let order = json!({ "ids": ids });
    admin
        .call("SponsorService/ReorderSponsors", order)
        .await
        .ok();

    publisher.publish(None).await.unwrap().unwrap();
    let key = format!("images/{photo}.webp");
    assert_eq!(
        storage.files()["json/sponsors.json"]["sponsors"],
        json!([
            {
                "id": name_only, "name": "企業名だけ", "name_en": null, "url": null,
                "banner": null, "business": null, "message": null,
            },
            {
                "id": full, "name": "電波商事", "name_en": null, "url": "https://example.com/",
                "banner": key, "business": null,
                "message": {
                    "person": { "name": null, "role": null, "photo": key },
                    "catch": "ひとこと", "origin": null, "business_intro": null,
                    "belief": null, "to_students": null,
                },
            },
        ])
    );
    let before = get(&admin, &full).await;
    assert_eq!(before["liveState"], "LIVE_STATE_LIVE");

    let body = json!({ "id": full, "version": before["version"] });
    admin.call("SponsorService/DeleteSponsor", body).await.ok();
    restore(&admin, &full).await.ok();
    assert_eq!(get(&admin, &full).await["content"], before["content"]);
    s.test_db.drop().await;
}

#[tokio::test]
async fn sponsors_are_checked_and_only_for_admins() {
    let (s, storage, _) = ready().await;
    let app = app_with(s.db.clone(), &images(&storage.endpoint));
    let (admin, member) = (s.admin.clone().on(&app), s.member.clone().on(&app));
    let id = create(&admin, "電波商事").await;
    for url in [
        "example.com",
        "javascript:alert(1)",
        "https://",
        "https://a b",
    ] {
        let reply = save(&admin, &id, json!({ "url": url })).await;
        assert_eq!(info(&reply).field, "url", "{url}");
    }
    // 団体がアップロードした写真は使えない。
    let photo = upload(&member, &s.organization).await;
    let reply = save(&admin, &id, json!({ "bannerImageId": photo })).await;
    assert_eq!(info(&reply).field, "banner_image_id");
    assert_eq!(info(&reply).reason, ErrorReason::ImageNotFound);

    for (method, body) in [
        ("SponsorService/ListSponsors", json!({})),
        ("SponsorService/GetSponsor", json!({ "id": id })),
        ("KaraokeService/GetKaraoke", json!({})),
        ("BusService/GetBus", json!({})),
    ] {
        let reply = member.call(method, body).await;
        assert_eq!(reply.code(), "permission_denied", "{method}");
    }
    s.test_db.drop().await;
}

#[tokio::test]
async fn a_stale_save_never_overwrites_a_sponsor() {
    let s = setup().await;
    let id = create(&s.admin, "電波商事").await;
    let opened = get(&s.admin, &id).await;
    save(&s.admin, &id, json!({ "business": "部品の販売" }))
        .await
        .ok();
    let stale = json!({ "id": id, "version": opened["version"], "content": opened["content"] });
    let reply = s.admin.call("SponsorService/UpdateSponsor", stale).await;
    assert_eq!(info(&reply).reason, ErrorReason::Conflict);
    s.test_db.drop().await;
}
