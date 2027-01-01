use denpafest_admin::proto::denpafest::admin::v1::ErrorReason;
use serde_json::{Value, json};

use crate::{
    audit::restore,
    booth::{Setup, info, organization, version},
    support::{Client, Reply},
    sync::ready,
};

fn content(s: &Setup) -> Value {
    json!({
        "title": "カラオケ大会",
        "organizationId": s.organization,
        "locationId": s.location,
        "date": "2027-11-05",
        "startsAt": "13:00",
        "endsAt": "15:00",
    })
}

async fn get(client: &Client) -> Value {
    client
        .call("KaraokeService/GetKaraoke", json!({}))
        .await
        .ok()
}

async fn save(client: &Client, changes: Value) -> Reply {
    let mut body = get(client).await;
    for (key, value) in changes.as_object().unwrap() {
        body["content"][key] = value.clone();
    }
    let request = json!({ "version": body["version"], "content": body["content"] });
    client.call("KaraokeService/UpdateKaraoke", request).await
}

fn song(starts_at: &str, ends_at: &str, singers: &[&str]) -> Value {
    let song = json!({ "title": "校歌", "artist": "電波高校", "singers": singers });
    json!({ "startsAt": starts_at, "endsAt": ends_at, "song": song })
}

#[tokio::test]
async fn the_program_is_published_in_order() {
    let (s, storage, publisher) = ready().await;
    let (create, content) = ("KaraokeService/CreateKaraoke", content(&s));
    assert!(get(&s.admin).await.get("content").is_none());
    // 送り直しても失敗しないが、ほかの人が作ったものは上書きしない。
    for _ in 0..2 {
        let body = json!({ "content": content });
        s.admin.call(create, body).await.ok();
    }
    let mut other = content.clone();
    other["title"] = json!("のど自慢");
    let reply = s.admin.call(create, json!({ "content": other })).await;
    assert_eq!(info(&reply).reason, ErrorReason::Conflict);

    let rest = json!({ "startsAt": "13:10", "endsAt": "13:20" });
    let entries = json!([rest, song("13:00", "13:10", &["山田", " 佐藤 "])]);
    save(&s.admin, json!({ "entries": entries })).await.ok();
    publisher.publish(None).await.unwrap().unwrap();
    let file = storage.files()["json/karaoke.json"].clone();
    assert_eq!(file["event"]["org_name"], "模擬店A");
    assert_eq!(file["event"]["location_id"], json!(s.location));
    assert_eq!(
        file["event"]["sessions"],
        json!([{
            "starts_at": "2027-11-05T13:00:00+09:00",
            "ends_at": "2027-11-05T15:00:00+09:00",
        }])
    );
    assert_eq!(
        file["entries"],
        json!([
            {
                "type": "song",
                "starts_at": "2027-11-05T13:00:00+09:00",
                "ends_at": "2027-11-05T13:10:00+09:00",
                "title": "校歌", "artist": "電波高校", "singers": ["山田", "佐藤"],
            },
            {
                "type": "break",
                "starts_at": "2027-11-05T13:10:00+09:00",
                "ends_at": "2027-11-05T13:20:00+09:00",
            },
        ])
    );
    let before = get(&s.admin).await;
    assert_eq!(before["liveState"], "LIVE_STATE_LIVE");

    let body = json!({ "version": before["version"] });
    s.admin
        .call("KaraokeService/DeleteKaraoke", body)
        .await
        .ok();
    publisher.publish(None).await.unwrap().unwrap();
    let file = storage.files()["json/karaoke.json"].clone();
    assert_eq!(
        (&file["event"], &file["entries"]),
        (&Value::Null, &json!([]))
    );
    let body = json!({ "entityType": "ENTITY_TYPE_KARAOKE" });
    let logs = s.admin.call("AuditService/ListAuditLogs", body).await.ok();
    restore(&s.admin, logs["items"][0]["entityId"].as_str().unwrap())
        .await
        .ok();
    assert_eq!(get(&s.admin).await["content"], before["content"]);
    s.test_db.drop().await;
}

#[tokio::test]
async fn times_and_references_are_checked() {
    let (s, _storage, _) = ready().await;
    let body = json!({ "content": content(&s) });
    s.admin
        .call("KaraokeService/CreateKaraoke", body)
        .await
        .ok();
    for (changes, field, reason) in [
        (
            json!({ "date": "2028-11-05" }),
            "date",
            ErrorReason::OutsideFestivalYear,
        ),
        (
            json!({ "endsAt": "13:00" }),
            "ends_at",
            ErrorReason::EndsBeforeStart,
        ),
        (
            json!({ "entries": [song("13:10", "13:00", &["山田"])] }),
            "entries.0.ends_at",
            ErrorReason::EndsBeforeStart,
        ),
        (
            json!({ "entries": [song("12:50", "13:10", &["山田"])] }),
            "entries.0.starts_at",
            ErrorReason::OutsideKaraokeHours,
        ),
        (
            json!({ "entries": [song("13:00", "13:10", &[" "])] }),
            "entries.0.singers",
            ErrorReason::Required,
        ),
    ] {
        let reply = save(&s.admin, changes).await;
        assert_eq!(
            (info(&reply).field.as_str(), info(&reply).reason),
            (field, reason.into())
        );
    }

    let owner = organization(&s.admin, &s.organization).await;
    let location = version(&s.admin, "LocationService/ListLocations", &s.location).await;
    for (method, id, version) in [
        (
            "OrganizationService/DeleteOrganization",
            &s.organization,
            &owner["version"],
        ),
        ("LocationService/DeleteLocation", &s.location, &location),
    ] {
        let body = json!({ "id": id, "version": version });
        let reply = s.admin.call(method, body).await;
        let related = info(&reply).related;
        assert!(
            related.iter().any(|name| name == "カラオケ大会"),
            "{method}"
        );
    }
    s.test_db.drop().await;
}
