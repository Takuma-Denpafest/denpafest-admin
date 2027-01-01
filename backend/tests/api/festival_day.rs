use denpafest_admin::proto::denpafest::admin::v1::ErrorReason;
use serde_json::{Value, json};

use crate::{
    audit::restore,
    booth::{Setup, get, info, save, setup},
    event,
    support::Reply,
};

async fn opened(s: &Setup) -> Value {
    s.admin
        .call("FestivalDayService/GetFestivalDay", json!({ "id": s.day }))
        .await
        .ok()
}

/// 開いた内容の一部と、使っているものの時刻を変えて保存する。
async fn update(s: &Setup, opened: &Value, changes: Value, times: &[(&str, Value)]) -> Reply {
    let mut content = opened["content"].clone();
    for (key, value) in changes.as_object().unwrap() {
        content[key] = value.clone();
    }
    let sessions = |kind: &str| {
        let mut items = Vec::new();
        for item in opened[kind].as_array().into_iter().flatten() {
            let mut sessions = item["sessions"].clone();
            for (id, times) in times {
                if sessions["id"] == *id {
                    sessions["times"] = times.clone();
                }
            }
            items.push(sessions);
        }
        items
    };
    let body = json!({
        "id": s.day,
        "version": opened["version"],
        "content": content,
        "booths": sessions("booths"),
        "events": sessions("events"),
    });
    s.admin
        .call("FestivalDayService/UpdateFestivalDay", body)
        .await
}

fn time(starts_at: &str, ends_at: &str) -> Value {
    json!({ "startsAt": starts_at, "endsAt": ends_at })
}

/// 10:00〜16:00の開催日を、出展と企画が使っている状態。企画のIDも返す
async fn in_use() -> (Setup, String) {
    let s = setup().await;
    let sessions = json!([
        event::session(&s, "10:00", "12:00"),
        event::session(&s, "13:00", "16:00")
    ]);
    save(&s.member, &s.booth, json!({ "sessions": sessions }))
        .await
        .ok();
    let (id, reply) = event::create(&s.member, &s.organization, "ライブ").await;
    reply.ok();
    let sessions = json!([event::session(&s, "11:00", "12:00")]);
    event::save(&s.member, &id, json!({ "sessions": sessions }))
        .await
        .ok();
    (s, id)
}

#[tokio::test]
async fn hours_and_sessions_change_together() {
    let (s, event) = in_use().await;
    let day = opened(&s).await;
    assert_eq!(day["booths"][0]["name"], "たこ焼き");
    assert_eq!(day["booths"][0]["organizationName"], "模擬店A");
    assert_eq!(day["events"][0]["sessions"]["id"], event);

    // はみ出すものが残っていれば、何も変わらない。
    let shorter = json!({ "closesAt": "15:00" });
    let reply = update(&s, &day, shorter.clone(), &[]).await;
    assert_eq!(info(&reply).reason, ErrorReason::SessionsOutside);
    assert_eq!(info(&reply).related, ["たこ焼き"]);
    let wrong = json!([time("10:00", "12:00"), time("13:00", "15:30")]);
    let reply = update(&s, &day, shorter.clone(), &[(&s.booth, wrong)]).await;
    assert_eq!(info(&reply).reason, ErrorReason::SessionsOutside);
    assert_eq!(opened(&s).await, day);

    let times = json!([time("10:00", "12:00"), time("13:00", "15:00")]);
    update(&s, &day, shorter, &[(&s.booth, times.clone())])
        .await
        .ok();
    let after = opened(&s).await;
    assert_eq!(after["content"]["closesAt"], "15:00");
    assert_eq!(after["booths"][0]["sessions"]["times"], times);
    // 時刻が変わらなかった企画には触れない。
    assert_eq!(after["events"], day["events"]);

    // 開場時間だけを先に狭める巻き戻しはできない。出展は1件ずつ戻せる。
    let wider = json!({ "closesAt": "17:00" });
    let times = json!([time("10:00", "12:00"), time("13:00", "17:00")]);
    update(&s, &after, wider, &[(&s.booth, times)]).await.ok();
    let reply = restore(&s.admin, &s.day).await;
    assert_eq!(info(&reply).reason, ErrorReason::SessionsOutside);
    restore(&s.admin, &s.booth).await.ok();
    restore(&s.admin, &s.day).await.ok();
    assert_eq!(opened(&s).await["content"], after["content"]);
    s.test_db.drop().await;
}

#[tokio::test]
async fn changes_made_during_the_review_stop_the_save() {
    let (s, _) = in_use().await;
    let day = opened(&s).await;
    let (id, reply) = event::create(&s.member, &s.organization, "劇").await;
    reply.ok();
    let earlier = json!({ "opensAt": "09:00" });
    // 開いた後に、同じ日を使う企画が増えた。
    let sessions = json!([event::session(&s, "14:00", "15:00")]);
    event::save(&s.member, &id, json!({ "sessions": sessions }))
        .await
        .ok();
    let reply = update(&s, &day, earlier.clone(), &[]).await;
    assert_eq!(reply.code(), "aborted");
    assert_eq!(info(&reply).reason, ErrorReason::SessionsChanged);

    let day = opened(&s).await;
    save(&s.member, &s.booth, json!({ "name": "たこ焼き屋" }))
        .await
        .ok();
    let reply = update(&s, &day, earlier.clone(), &[]).await;
    assert_eq!(info(&reply).reason, ErrorReason::SessionsChanged);

    // タイムテーブルだけの変更は、時刻に関わらないので止めない。
    let items = json!([
        { "startsAt": "16:00", "label": "閉場", "color": "#FF0000" },
        { "startsAt": "10:00", "label": "開場", "color": "#00ff00" },
    ]);
    update(&s, &day, json!({ "timetable": items }), &[])
        .await
        .ok();
    let day = opened(&s).await;
    let sorted = json!([
        { "startsAt": "10:00", "label": "開場", "color": "#00ff00" },
        { "startsAt": "16:00", "label": "閉場", "color": "#ff0000" },
    ]);
    assert_eq!(day["content"]["timetable"], sorted);
    for (key, value, field) in [
        ("color", "red", "timetable.0.color"),
        ("label", "", "timetable.0.label"),
        ("startsAt", "", "timetable.0.starts_at"),
    ] {
        let mut items = sorted.clone();
        items[0][key] = json!(value);
        let reply = update(&s, &day, json!({ "timetable": items }), &[]).await;
        assert_eq!(info(&reply).field, field);
    }
    s.test_db.drop().await;
}

#[tokio::test]
async fn sessions_follow_the_date() {
    let (s, _) = in_use().await;
    let day = opened(&s).await;
    let booth = get(&s.member, &s.booth).await.ok();
    update(&s, &day, json!({ "date": "2027-11-13" }), &[])
        .await
        .ok();
    assert_eq!(opened(&s).await["content"]["date"], "2027-11-13");
    assert_eq!(get(&s.member, &s.booth).await.ok(), booth);

    let body = json!({ "id": s.day });
    for method in ["GetFestivalDay", "UpdateFestivalDay"] {
        let method = format!("FestivalDayService/{method}");
        let reply = s.member.call(&method, body.clone()).await;
        assert_eq!(reply.code(), "permission_denied", "{method}");
    }
    s.test_db.drop().await;
}
