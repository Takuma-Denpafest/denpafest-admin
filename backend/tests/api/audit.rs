use denpafest_admin::{
    model::{AuditLog, Festival, FestivalStatus},
    proto::denpafest::admin::v1::ErrorReason,
};
use serde_json::{Value, json};

use crate::{
    booth::{add_location, get, info, organization, save, setup, version},
    login::session,
    support::{Client, Reply},
};

async fn logs(client: &Client, filter: Value) -> Vec<Value> {
    let body = client.call("AuditService/ListAuditLogs", filter).await.ok();
    body["items"].as_array().cloned().unwrap_or_default()
}

/// 対象の最新の記録から巻き戻す。
pub async fn restore(client: &Client, entity_id: &str) -> Reply {
    let log = logs(client, json!({ "entityId": entity_id }))
        .await
        .remove(0);
    let detail = client
        .call("AuditService/GetAuditLog", json!({ "id": log["id"] }))
        .await
        .ok();
    assert_eq!(detail["canRestore"], true, "{detail}");
    client
        .call(
            "AuditService/Restore",
            json!({ "auditLogId": log["id"], "currentVersion": detail["currentVersion"] }),
        )
        .await
}

#[tokio::test]
async fn every_change_is_recorded_without_passwords() {
    let mut s = setup().await;
    save(&s.member, &s.booth, json!({ "name": "たこ焼きA" }))
        .await
        .ok();
    let body = json!({ "organizationIds": [s.organization] });
    let password = s
        .admin
        .call("CredentialService/ListPasswords", body)
        .await
        .ok()["items"][0]["password"]
        .as_str()
        .unwrap()
        .to_owned();

    let actions: Vec<_> = logs(&s.admin, json!({}))
        .await
        .iter()
        .map(|log| {
            let field =
                |key: &str, prefix: &str| log[key].as_str().unwrap().replacen(prefix, "", 1);
            (
                field("action", "AUDIT_ACTION_"),
                field("entityType", "ENTITY_TYPE_"),
                log["entityName"].as_str().unwrap().to_owned(),
                log["organizationName"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    let expected = [
        ("VIEW_PASSWORD", "ORGANIZATION", "模擬店A", "実行委員会"),
        ("UPDATE", "BOOTH", "たこ焼きA", "模擬店A"),
        ("CREATE", "BOOTH", "たこ焼き", "模擬店A"),
        ("CREATE", "LOCATION", "中庭", "実行委員会"),
        ("CREATE", "FESTIVAL_DAY", "2027-11-06", "実行委員会"),
        ("LOGIN", "ORGANIZATION", "模擬店A", "模擬店A"),
        ("CREATE", "ORGANIZATION", "模擬店A", "実行委員会"),
        ("LOGIN", "ORGANIZATION", "実行委員会", "実行委員会"),
        ("CREATE", "FESTIVAL", "テスト電波祭", ""),
    ]
    .map(|(a, b, c, d)| (a.to_owned(), b.to_owned(), c.to_owned(), d.to_owned()));
    assert_eq!(actions, expected);

    let stored = format!("{:?}", AuditLog::all().exec(&mut s.db).await.unwrap());
    assert!(!stored.contains(&password));

    let by_member = logs(&s.admin, json!({ "organizationId": s.organization })).await;
    assert_eq!(by_member.len(), 3);
    let reply = s.member.call("AuditService/ListAuditLogs", json!({})).await;
    assert_eq!(reply.code(), "permission_denied");
    s.test_db.drop().await;
}

#[tokio::test]
async fn long_histories_are_split_into_pages() {
    let s = setup().await;
    for i in 0..55 {
        save(&s.admin, &s.booth, json!({ "name": format!("案{i}") }))
            .await
            .ok();
    }
    let page = |token: Value| {
        s.admin.call(
            "AuditService/ListAuditLogs",
            json!({ "entityId": s.booth, "pageToken": token }),
        )
    };
    let first = page(json!("")).await.ok();
    assert_eq!(first["items"].as_array().unwrap().len(), 50);
    assert_eq!(first["items"][0]["entityName"], "案54");
    let last = page(first["nextPageToken"].clone()).await.ok();
    assert_eq!(last["items"].as_array().unwrap().len(), 6);
    assert_eq!(last["items"][0]["entityName"], "案4");
    assert!(last.get("nextPageToken").is_none());
    s.test_db.drop().await;
}

#[tokio::test]
async fn a_change_is_undone_with_its_details() {
    let s = setup().await;
    let menu = json!([{ "name": "8個入り", "price": 500 }]);
    save(&s.member, &s.booth, json!({ "menu": menu }))
        .await
        .ok();
    let before = get(&s.admin, &s.booth).await.ok()["content"].clone();
    save(&s.member, &s.booth, json!({ "name": "間違い", "menu": [] }))
        .await
        .ok();
    let log = logs(&s.admin, json!({ "entityId": s.booth }))
        .await
        .remove(0);

    // 差分を見ている間に変わっていたら、確認からやり直してもらう。
    let reply = s
        .admin
        .call(
            "AuditService/Restore",
            json!({ "auditLogId": log["id"], "currentVersion": "2" }),
        )
        .await;
    assert_eq!(reply.code(), "aborted");

    restore(&s.admin, &s.booth).await.ok();
    assert_eq!(get(&s.admin, &s.booth).await.ok()["content"], before);
    let log = logs(&s.admin, json!({ "entityId": s.booth }))
        .await
        .remove(0);
    assert_eq!(log["action"], "AUDIT_ACTION_RESTORE");
    s.test_db.drop().await;
}

#[tokio::test]
async fn deleted_data_comes_back_in_order() {
    let s = setup().await;
    save(&s.admin, &s.booth, json!({ "locationId": s.location }))
        .await
        .ok();
    let before = get(&s.admin, &s.booth).await.ok();
    let location = version(&s.admin, "LocationService/ListLocations", &s.location).await;
    let owner = organization(&s.admin, &s.organization).await;
    for (method, id, version) in [
        ("BoothService/DeleteBooth", &s.booth, &before["version"]),
        ("LocationService/DeleteLocation", &s.location, &location),
        (
            "OrganizationService/DeleteOrganization",
            &s.organization,
            &owner["version"],
        ),
    ] {
        s.admin
            .call(method, json!({ "id": id, "version": version }))
            .await
            .ok();
    }
    assert_eq!(session(&s.member).await.code(), "unauthenticated");

    // 参照先を先に戻してもらう。
    let reply = restore(&s.admin, &s.booth).await;
    assert_eq!(reply.code(), "failed_precondition");
    assert_eq!(info(&reply).reason, ErrorReason::MissingReference);
    assert_eq!(info(&reply).related, ["模擬店A"]);
    restore(&s.admin, &s.organization).await.ok();
    let reply = restore(&s.admin, &s.booth).await;
    assert_eq!(info(&reply).related, ["中庭"]);
    restore(&s.admin, &s.location).await.ok();
    restore(&s.admin, &s.booth).await.ok();
    let restored = get(&s.admin, &s.booth).await.ok();
    assert_eq!(restored["content"], before["content"]);
    // 削除の前に開いた画面からの保存を、そのまま通さない。
    assert_ne!(restored["version"], before["version"]);
    s.test_db.drop().await;
}

#[tokio::test]
async fn a_closed_year_keeps_its_history_but_cannot_be_restored() {
    let mut s = setup().await;
    save(&s.admin, &s.booth, json!({ "name": "変更後" }))
        .await
        .ok();
    let log = logs(&s.admin, json!({ "entityId": s.booth }))
        .await
        .remove(0);
    let mut festival = Festival::all().exec(&mut s.db).await.unwrap().remove(0);
    festival
        .update()
        .status(FestivalStatus::Closed)
        .exec(&mut s.db)
        .await
        .unwrap();
    let detail = s
        .admin
        .call("AuditService/GetAuditLog", json!({ "id": log["id"] }))
        .await
        .ok();
    assert!(detail.get("canRestore").is_none());
    assert_eq!(detail["before"]["booth"]["name"], "たこ焼き");
    let reply = s
        .admin
        .call(
            "AuditService/Restore",
            json!({ "auditLogId": log["id"], "currentVersion": detail["currentVersion"] }),
        )
        .await;
    assert_eq!(reply.code(), "failed_precondition");
    let id = uuid::Uuid::new_v4().to_string();
    let reply = add_location(&s.admin, &id, "体育館").await;
    assert_eq!(reply.code(), "failed_precondition");
    s.test_db.drop().await;
}
