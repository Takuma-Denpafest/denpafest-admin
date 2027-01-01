use denpafest_admin::proto::denpafest::admin::v1::ErrorReason;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    audit::restore_as,
    booth::{Setup, info, organization, setup, version},
    login::register,
    support::{Client, Reply},
};

pub async fn create(client: &Client, organization: &str, title: &str) -> (String, Reply) {
    let id = Uuid::new_v4().to_string();
    let body = json!({ "id": id, "organizationId": organization, "title": title });
    let reply = client.call("EventService/CreateEvent", body).await;
    (id, reply)
}

pub async fn get(client: &Client, id: &str) -> Reply {
    client
        .call("EventService/GetEvent", json!({ "id": id }))
        .await
}

/// 今の内容の一部を変えて保存する。
pub async fn save(client: &Client, id: &str, changes: Value) -> Reply {
    let mut body = get(client, id).await.ok();
    for (key, value) in changes.as_object().unwrap() {
        body["content"][key] = value.clone();
    }
    let request = json!({ "id": id, "version": body["version"], "content": body["content"] });
    client.call("EventService/UpdateEvent", request).await
}

pub fn session(s: &Setup, from: &str, to: &str) -> Value {
    json!({ "festivalDayId": s.day, "startsAt": from, "endsAt": to })
}

async fn titles(client: &Client, organization: &str) -> Vec<String> {
    let body = json!({ "organizationId": organization });
    let list = client.call("EventService/ListEvents", body).await.ok();
    let items = list["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|item| item["title"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn an_organization_holds_several_events() {
    let s = setup().await;
    let (live, reply) = create(&s.member, &s.organization, "ライブ").await;
    reply.ok();
    let (play, reply) = create(&s.member, &s.organization, "演劇").await;
    reply.ok();
    create(&s.member, &s.organization, "日程が未定")
        .await
        .1
        .ok();

    // 日程がないうちは公開できない。
    let published = json!({ "status": "PUBLISH_STATUS_PUBLISHED" });
    let reply = save(&s.member, &live, published).await;
    assert_eq!(info(&reply).field, "sessions");
    assert_eq!(info(&reply).reason, ErrorReason::Required);
    let outside = json!({ "sessions": [session(&s, "15:00", "16:30")] });
    let reply = save(&s.member, &live, outside).await;
    assert_eq!(info(&reply).reason, ErrorReason::OutsideOpeningHours);

    let sessions = [session(&s, "14:00", "15:00"), session(&s, "11:00", "12:00")];
    let content = json!({ "status": "PUBLISH_STATUS_PUBLISHED", "sessions": sessions });
    save(&s.member, &live, content).await.ok();
    let content = json!({ "sessions": [session(&s, "10:00", "10:30")] });
    save(&s.member, &play, content).await.ok();
    let content = get(&s.member, &live).await.ok()["content"].clone();
    assert_eq!(content["sessions"][0]["startsAt"], "11:00");

    // 最初の日程が早い順に並ぶ。
    let expected = ["演劇", "ライブ", "日程が未定"];
    assert_eq!(titles(&s.member, &s.organization).await, expected);
    assert_eq!(titles(&s.admin, "").await, expected);
    s.test_db.drop().await;
}

#[tokio::test]
async fn members_edit_only_their_own_events() {
    let s = setup().await;
    let (event, reply) = create(&s.member, &s.organization, "ライブ").await;
    reply.ok();
    let (other, password) = register(&s.admin, "軽音楽部").await;
    let mut stranger = Client::new(&s.app);
    stranger.log_in(&password).await.ok();

    for reply in [
        get(&stranger, &event).await,
        create(&stranger, &s.organization, "なりすまし").await.1,
        stranger.call("EventService/ListEvents", json!({})).await,
        stranger
            .call(
                "EventService/ListEvents",
                json!({ "organizationId": s.organization }),
            )
            .await,
        // 持ち主は変えられない。
        save(&s.member, &event, json!({ "organizationId": other })).await,
    ] {
        assert_eq!(reply.code(), "permission_denied");
    }
    assert!(titles(&stranger, &other).await.is_empty());

    // 場所は団体が選び、未定に戻すこともできる。
    save(&s.member, &event, json!({ "locationId": s.location }))
        .await
        .ok();
    let content = get(&s.member, &event).await.ok()["content"].clone();
    assert_eq!(content["locationId"], json!(s.location));
    save(&s.member, &event, json!({ "locationId": "" }))
        .await
        .ok();
    let content = get(&s.member, &event).await.ok()["content"].clone();
    assert!(content.get("locationId").is_none(), "{content}");
    let reply = save(&s.member, &event, json!({ "locationId": Uuid::new_v4() })).await;
    assert_eq!(reply.code(), "failed_precondition");

    // 巻き戻すと、自分が変えた場所も戻る。
    restore_as(&s.member, &s.organization, &event).await.ok();
    let content = get(&s.member, &event).await.ok()["content"].clone();
    assert_eq!(content["locationId"], json!(s.location));
    s.test_db.drop().await;
}

#[tokio::test]
async fn what_an_event_uses_cannot_be_deleted() {
    let s = setup().await;
    let (event, reply) = create(&s.admin, &s.organization, "ライブ").await;
    reply.ok();
    let content = json!({ "locationId": s.location, "sessions": [session(&s, "11:00", "12:00")] });
    save(&s.admin, &event, content).await.ok();
    let owner = organization(&s.admin, &s.organization).await;
    let location = version(&s.admin, "LocationService/ListLocations", &s.location).await;
    let day = version(&s.admin, "FestivalDayService/ListFestivalDays", &s.day).await;
    for (method, id, version, used_by) in [
        (
            "OrganizationService/DeleteOrganization",
            &s.organization,
            &owner["version"],
            &["たこ焼き", "ライブ"][..],
        ),
        (
            "LocationService/DeleteLocation",
            &s.location,
            &location,
            &["ライブ"],
        ),
        (
            "FestivalDayService/DeleteFestivalDay",
            &s.day,
            &day,
            &["ライブ"],
        ),
    ] {
        let body = json!({ "id": id, "version": version });
        let reply = s.admin.call(method, body).await;
        assert_eq!(info(&reply).reason, ErrorReason::InUse, "{method}");
        assert_eq!(info(&reply).related, used_by, "{method}");
    }
    s.test_db.drop().await;
}
