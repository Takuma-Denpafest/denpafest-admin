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

fn song(seconds: i32, singers: &[&str]) -> Value {
    let song = json!({ "title": "校歌", "artist": "電波高校", "singers": singers });
    json!({ "durationSeconds": seconds, "song": song })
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

    // 交代時間は曲と曲の間だけに入り、休憩の前後には入らない。
    let entries = json!([
        song(272, &["山田", " 佐藤 "]),
        song(200, &["鈴木"]),
        { "durationSeconds": 600 },
        song(180, &["高橋"]),
    ]);
    let changes = json!({ "changeoverSeconds": 90, "entries": entries });
    save(&s.admin, changes).await.ok();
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
    let times: Vec<_> = file["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            let time = |key: &str| entry[key].as_str().unwrap()[11..19].to_owned();
            (
                entry["type"].as_str().unwrap(),
                time("starts_at"),
                time("ends_at"),
            )
        })
        .collect();
    let expected = [
        ("song", "13:00:00", "13:04:32"),
        ("song", "13:06:02", "13:09:22"),
        ("break", "13:09:22", "13:19:22"),
        ("song", "13:19:22", "13:22:22"),
    ]
    .map(|(kind, starts_at, ends_at)| (kind, starts_at.to_owned(), ends_at.to_owned()));
    assert_eq!(times, expected);
    assert_eq!(file["entries"][0]["singers"], json!(["山田", "佐藤"]));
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
            json!({ "changeoverSeconds": -1 }),
            "changeover_seconds",
            ErrorReason::InvalidValue,
        ),
        (
            json!({ "entries": [song(0, &["山田"])] }),
            "entries.0.duration_seconds",
            ErrorReason::Required,
        ),
        (
            json!({ "entries": [{ "durationSeconds": 21601 }] }),
            "entries.0.duration_seconds",
            ErrorReason::InvalidValue,
        ),
        (
            json!({ "changeoverSeconds": 1, "entries": [song(3600, &["山田"]), song(3600, &["佐藤"])] }),
            "entries.1.duration_seconds",
            ErrorReason::AfterKaraokeEnds,
        ),
        (
            json!({ "endsAt": "23:59", "entries": [song(21600, &["山田"]), song(21600, &["佐藤"])] }),
            "entries.1.duration_seconds",
            ErrorReason::AfterKaraokeEnds,
        ),
        (
            json!({ "entries": [song(60, &[" "])] }),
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
