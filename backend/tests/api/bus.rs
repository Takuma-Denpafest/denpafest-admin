use denpafest_admin::proto::denpafest::admin::v1::ErrorReason;
use serde_json::{Value, json};

use crate::{
    audit::restore,
    booth::{Setup, info, version},
    support::{Client, Reply},
    sync::ready,
};

async fn get(client: &Client) -> Value {
    client.call("BusService/GetBus", json!({})).await.ok()
}

async fn save(client: &Client, changes: Value) -> Reply {
    let mut body = get(client).await;
    for (key, value) in changes.as_object().unwrap() {
        body["content"][key] = value.clone();
    }
    let request = json!({ "version": body["version"], "content": body["content"] });
    client.call("BusService/UpdateBus", request).await
}

fn outbound(s: &Setup, times: &[&[&str]]) -> Value {
    let trips: Vec<_> = times
        .iter()
        .map(|times| json!({ "festivalDayId": s.day, "times": times }))
        .collect();
    json!({ "outbound": { "stops": ["駅", "学校"], "trips": trips } })
}

async fn create(s: &Setup) {
    let content = json!({
        "name": "シャトルバス",
        "outbound": { "stops": ["駅", "学校"] },
        "inbound": { "stops": ["学校", "駅"] },
    });
    let body = json!({ "content": content });
    s.admin.call("BusService/CreateBus", body).await.ok();
}

#[tokio::test]
async fn trips_are_published_in_order() {
    let (s, storage, publisher) = ready().await;
    create(&s).await;
    let changes = outbound(&s, &[&["10:00", "10:20"], &["08:30", "08:50"]]);
    save(&s.admin, changes).await.ok();
    publisher.publish(None).await.unwrap().unwrap();
    assert_eq!(
        storage.files()["json/bus.json"]["route"],
        json!({
            "name": "シャトルバス",
            "outbound": {
                "stops": ["駅", "学校"],
                "trips": [
                    { "times": ["2027-11-06T08:30:00+09:00", "2027-11-06T08:50:00+09:00"] },
                    { "times": ["2027-11-06T10:00:00+09:00", "2027-11-06T10:20:00+09:00"] },
                ],
            },
            "inbound": { "stops": ["学校", "駅"], "trips": [] },
        })
    );
    let before = get(&s.admin).await;
    assert_eq!(before["liveState"], "LIVE_STATE_LIVE");

    // 便のある開催日は消せない。
    let day = version(&s.admin, "FestivalDayService/ListFestivalDays", &s.day).await;
    let body = json!({ "id": s.day, "version": day });
    let reply = s
        .admin
        .call("FestivalDayService/DeleteFestivalDay", body)
        .await;
    assert!(
        info(&reply)
            .related
            .iter()
            .any(|name| name == "シャトルバス")
    );

    let body = json!({ "version": before["version"] });
    s.admin.call("BusService/DeleteBus", body).await.ok();
    assert!(get(&s.admin).await.get("content").is_none());
    let body = json!({ "entityType": "ENTITY_TYPE_BUS" });
    let logs = s.admin.call("AuditService/ListAuditLogs", body).await.ok();
    restore(&s.admin, logs["items"][0]["entityId"].as_str().unwrap())
        .await
        .ok();
    assert_eq!(get(&s.admin).await["content"], before["content"]);
    s.test_db.drop().await;
}

#[tokio::test]
async fn stops_and_times_must_match() {
    let (s, _storage, _) = ready().await;
    create(&s).await;
    for (changes, field, reason) in [
        (
            outbound(&s, &[&["10:00"]]),
            "outbound.trips.0.times",
            ErrorReason::InvalidValue,
        ),
        (
            outbound(&s, &[&["10:00", "10:20"], &["11:00", "10:50"]]),
            "outbound.trips.1.times.1",
            ErrorReason::BeforePreviousStop,
        ),
        (
            outbound(&s, &[&["10:00", ""]]),
            "outbound.trips.0.times.1",
            ErrorReason::Required,
        ),
        (
            json!({ "inbound": { "stops": ["学校"] } }),
            "inbound.stops",
            ErrorReason::Required,
        ),
        (
            json!({ "inbound": { "stops": ["学校", " "] } }),
            "inbound.stops.1",
            ErrorReason::Required,
        ),
    ] {
        let reply = save(&s.admin, changes).await;
        assert_eq!(
            (info(&reply).field.as_str(), info(&reply).reason),
            (field, reason.into())
        );
    }
    s.test_db.drop().await;
}
