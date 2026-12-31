use axum::Router;
use base64::{Engine, engine::general_purpose::STANDARD_NO_PAD};
use buffa::Message;
use denpafest_admin::proto::denpafest::admin::v1::{ErrorInfo, ErrorReason};
use serde_json::{Value, json};
use toasty::Db;
use uuid::Uuid;

use crate::{
    login::{register, start},
    support::{Client, Reply, TestDb},
};

/// 開催日、場所、団体と、出展の下書きが1つずつある年度
pub struct Setup {
    pub test_db: TestDb,
    pub db: Db,
    pub app: Router,
    pub admin: Client,
    pub member: Client,
    pub organization: String,
    pub day: String,
    pub location: String,
    pub booth: String,
}

pub async fn setup() -> Setup {
    let (test_db, db, app, admin) = start().await;
    let (organization, password) = register(&admin, "模擬店A").await;
    let mut member = Client::new(&app);
    member.log_in(&password).await.ok();
    let [day, location, booth] = std::array::from_fn(|_| Uuid::new_v4().to_string());
    let content = json!({ "date": "2027-11-06", "opensAt": "10:00", "closesAt": "16:00" });
    admin
        .call(
            "FestivalDayService/CreateFestivalDay",
            json!({ "id": day, "content": content }),
        )
        .await
        .ok();
    add_location(&admin, &location, "中庭").await.ok();
    create(&member, &booth, &organization, "たこ焼き")
        .await
        .ok();
    Setup {
        test_db,
        db,
        app,
        admin,
        member,
        organization,
        day,
        location,
        booth,
    }
}

pub async fn add_location(client: &Client, id: &str, name: &str) -> Reply {
    let body = json!({ "id": id, "content": { "name": name } });
    client.call("LocationService/CreateLocation", body).await
}

async fn create(client: &Client, id: &str, organization: &str, name: &str) -> Reply {
    let body = json!({ "id": id, "organizationId": organization, "name": name });
    client.call("BoothService/CreateBooth", body).await
}

pub async fn get(client: &Client, id: &str) -> Reply {
    client
        .call("BoothService/GetBooth", json!({ "id": id }))
        .await
}

/// 今の内容の一部を変えて保存する。
pub async fn save(client: &Client, id: &str, changes: Value) -> Reply {
    let mut body = get(client, id).await.ok();
    merge(&mut body["content"], &changes);
    let request = json!({ "id": id, "version": body["version"], "content": body["content"] });
    client.call("BoothService/UpdateBooth", request).await
}

fn merge(content: &mut Value, changes: &Value) {
    for (key, value) in changes.as_object().unwrap() {
        content[key] = value.clone();
    }
}

/// エラーに添えた詳細
pub fn info(reply: &Reply) -> ErrorInfo {
    let value = reply.body["details"][0]["value"].as_str().unwrap();
    let bytes = STANDARD_NO_PAD.decode(value).unwrap();
    ErrorInfo::decode_from_slice(&bytes).unwrap()
}

/// 一覧から、今の版番号を探す。
pub async fn version(client: &Client, method: &str, id: &str) -> Value {
    let body = client.call(method, json!({})).await.ok();
    let items = body["items"].as_array().unwrap();
    items.iter().find(|item| item["id"] == id).unwrap()["version"].clone()
}

pub async fn organization(client: &Client, id: &str) -> Value {
    client
        .call("OrganizationService/GetOrganization", json!({ "id": id }))
        .await
        .ok()
}

#[tokio::test]
async fn a_draft_is_filled_in_and_published() {
    let s = setup().await;
    let body = get(&s.member, &s.booth).await.ok();
    assert_eq!(body["content"]["status"], "PUBLISH_STATUS_DRAFT");
    assert_eq!(body["canEdit"], true);
    assert!(body.get("canAssignLocation").is_none());

    // 営業日時がないうちは公開できない。
    let published = json!({ "status": "PUBLISH_STATUS_PUBLISHED" });
    let reply = save(&s.member, &s.booth, published.clone()).await;
    assert_eq!(reply.code(), "invalid_argument");
    assert_eq!(reply.body["message"], "invalid input: sessions");

    let session =
        |from: &str, to: &str| json!({ "festivalDayId": s.day, "startsAt": from, "endsAt": to });
    let reply = save(
        &s.member,
        &s.booth,
        json!({ "sessions": [session("10:00", "11:00"), session("12:00", "12:00")] }),
    )
    .await;
    assert_eq!(reply.body["message"], "invalid input: sessions.1.ends_at");
    let menu = json!([{ "name": "8個入り", "price": 500 }, { "name": "お茶" }]);
    save(
        &s.member,
        &s.booth,
        json!({ "sessions": [session("12:00", "15:30"), session("10:00", "11:00")], "menu": menu }),
    )
    .await
    .ok();
    save(&s.member, &s.booth, published).await.ok();

    let content = get(&s.admin, &s.booth).await.ok()["content"].clone();
    assert_eq!(content["status"], "PUBLISH_STATUS_PUBLISHED");
    assert_eq!(content["menu"], menu);
    assert_eq!(
        content["sessions"],
        json!([session("10:00", "11:00"), session("12:00", "15:30")])
    );
    s.test_db.drop().await;
}

#[tokio::test]
async fn sessions_must_fit_in_the_opening_hours() {
    let s = setup().await;
    // 開場は10:00から16:00まで。下書きでも、実行委員でも保存できない。
    for client in [&s.member, &s.admin] {
        for (from, to, field) in [
            ("09:59", "12:00", "starts_at"),
            ("12:00", "16:01", "ends_at"),
        ] {
            let sessions = json!([{ "festivalDayId": s.day, "startsAt": from, "endsAt": to }]);
            let reply = save(client, &s.booth, json!({ "sessions": sessions })).await;
            assert_eq!(reply.code(), "invalid_argument");
            assert_eq!(info(&reply).reason, ErrorReason::OutsideOpeningHours);
            assert_eq!(info(&reply).field, format!("sessions.0.{field}"));
        }
    }
    let sessions = json!([{ "festivalDayId": s.day, "startsAt": "10:00", "endsAt": "16:00" }]);
    save(&s.member, &s.booth, json!({ "sessions": sessions }))
        .await
        .ok();
    s.test_db.drop().await;
}

#[tokio::test]
async fn sessions_are_listed_by_date() {
    let s = setup().await;
    // IDの順とは逆の日付にしておく。
    let second = Uuid::nil();
    let first = Uuid::from_u128(1);
    for (id, date) in [(first, "2027-11-05"), (second, "2027-11-07")] {
        let content = json!({ "date": date, "opensAt": "10:00", "closesAt": "16:00" });
        let body = json!({ "id": id, "content": content });
        s.admin
            .call("FestivalDayService/CreateFestivalDay", body)
            .await
            .ok();
    }
    let session = |id: Uuid| json!({ "festivalDayId": id, "startsAt": "10:00", "endsAt": "11:00" });
    let sessions = json!({ "sessions": [session(second), session(first)] });
    save(&s.member, &s.booth, sessions).await.ok();
    let content = get(&s.member, &s.booth).await.ok()["content"].clone();
    assert_eq!(
        content["sessions"],
        json!([session(first), session(second)])
    );
    s.test_db.drop().await;
}

#[tokio::test]
async fn members_edit_only_their_own_booths() {
    let s = setup().await;
    let (other, password) = register(&s.admin, "模擬店B").await;
    let mut stranger = Client::new(&s.app);
    stranger.log_in(&password).await.ok();

    assert_eq!(get(&stranger, &s.booth).await.code(), "permission_denied");
    let id = Uuid::new_v4().to_string();
    let reply = create(&stranger, &id, &s.organization, "なりすまし").await;
    assert_eq!(reply.code(), "permission_denied");
    let list = stranger.call("BoothService/ListBooths", json!({})).await;
    assert_eq!(list.code(), "permission_denied");

    // 場所と持ち主は変えられない。
    for changes in [
        json!({ "locationId": s.location }),
        json!({ "organizationId": other }),
    ] {
        let reply = save(&s.member, &s.booth, changes.clone()).await;
        assert_eq!(reply.code(), "permission_denied", "{changes}");
    }
    save(&s.admin, &s.booth, json!({ "locationId": s.location }))
        .await
        .ok();
    // 実行委員が決めた場所は、団体の保存で消えない。
    save(
        &s.member,
        &s.booth,
        json!({ "description": "外はカリッと" }),
    )
    .await
    .ok();
    let list = s
        .admin
        .call("BoothService/ListBooths", json!({}))
        .await
        .ok();
    assert_eq!(list["items"][0]["locationName"], "中庭");
    assert_eq!(list["items"][0]["missingSessions"], true);
    s.test_db.drop().await;
}

#[tokio::test]
async fn a_stale_save_never_overwrites() {
    let s = setup().await;
    let opened = get(&s.member, &s.booth).await.ok();
    // メニューだけの変更でも、同時編集として検出する。
    save(
        &s.admin,
        &s.booth,
        json!({ "menu": [{ "name": "6個入り", "price": 400 }] }),
    )
    .await
    .ok();
    let mut content = opened["content"].clone();
    merge(&mut content, &json!({ "name": "たこ焼きA" }));
    let request = json!({ "id": s.booth, "version": opened["version"], "content": content });
    let reply = s.member.call("BoothService/UpdateBooth", request).await;
    assert_eq!(reply.code(), "aborted");
    assert_eq!(info(&reply).reason, ErrorReason::Conflict);
    let reply = s
        .member
        .call(
            "BoothService/DeleteBooth",
            json!({ "id": s.booth, "version": opened["version"] }),
        )
        .await;
    assert_eq!(reply.code(), "aborted");
    let content = get(&s.member, &s.booth).await.ok()["content"].clone();
    assert_eq!(content["name"], "たこ焼き");
    assert_eq!(content["menu"][0]["name"], "6個入り");
    s.test_db.drop().await;
}

#[tokio::test]
async fn simultaneous_changes_are_applied_one_at_a_time() {
    let s = setup().await;
    let opened = get(&s.admin, &s.booth).await.ok();
    let saves = (0..5).map(|i| {
        let mut content = opened["content"].clone();
        merge(&mut content, &json!({ "name": format!("案{i}") }));
        let request = json!({ "id": s.booth, "version": opened["version"], "content": content });
        let client = s.admin.clone();
        async move { client.call("BoothService/UpdateBooth", request).await }
    });
    let replies = saves.collect::<tokio::task::JoinSet<_>>().join_all().await;
    let codes: Vec<_> = replies.iter().map(Reply::code).collect();
    assert_eq!(codes.iter().filter(|c| **c == "ok").count(), 1, "{codes:?}");
    assert_eq!(codes.iter().filter(|c| **c == "aborted").count(), 4);

    // 場所の割り当てと削除が同時でも、ない場所を指す出展は残らない。
    let version = get(&s.admin, &s.booth).await.ok();
    let mut content = version["content"].clone();
    merge(&mut content, &json!({ "locationId": s.location }));
    let location = self::version(&s.admin, "LocationService/ListLocations", &s.location).await;
    let (assigned, deleted) = tokio::join!(
        s.admin.call(
            "BoothService/UpdateBooth",
            json!({ "id": s.booth, "version": version["version"], "content": content }),
        ),
        s.admin.call(
            "LocationService/DeleteLocation",
            json!({ "id": s.location, "version": location }),
        ),
    );
    let codes = [assigned.code(), deleted.code()];
    assert!(
        codes == ["ok", "failed_precondition"] || codes == ["failed_precondition", "ok"],
        "{codes:?}"
    );
    s.test_db.drop().await;
}

#[tokio::test]
async fn data_in_use_cannot_be_deleted() {
    let s = setup().await;
    save(
        &s.admin,
        &s.booth,
        json!({
            "locationId": s.location,
            "sessions": [{ "festivalDayId": s.day, "startsAt": "10:00", "endsAt": "11:00" }],
        }),
    )
    .await
    .ok();
    let organization = organization(&s.admin, &s.organization).await;
    let location = version(&s.admin, "LocationService/ListLocations", &s.location).await;
    let day = version(&s.admin, "FestivalDayService/ListFestivalDays", &s.day).await;
    let targets = [
        ("LocationService/DeleteLocation", &s.location, location),
        ("FestivalDayService/DeleteFestivalDay", &s.day, day),
        (
            "OrganizationService/DeleteOrganization",
            &s.organization,
            organization["version"].clone(),
        ),
    ];
    for (method, id, version) in targets {
        let body = json!({ "id": id, "version": version });
        let reply = s.admin.call(method, body.clone()).await;
        assert_eq!(reply.code(), "failed_precondition", "{method}");
        assert_eq!(info(&reply).reason, ErrorReason::InUse);
        assert_eq!(info(&reply).related, ["たこ焼き"], "{method}");
        let reply = s.member.call(method, body).await;
        assert_eq!(reply.code(), "permission_denied", "{method}");
    }
    // 店を持たない団体にも変えられない。
    let reply = s
        .admin
        .call(
            "OrganizationService/UpdateOrganization",
            json!({
                "id": s.organization,
                "version": organization["version"],
                "content": { "name": "模擬店A", "type": "ORGANIZATION_TYPE_NO_BOOTH" },
            }),
        )
        .await;
    assert_eq!(info(&reply).reason, ErrorReason::InUse);
    s.test_db.drop().await;
}

#[tokio::test]
async fn members_rename_themselves_but_keep_their_type() {
    let s = setup().await;
    let opened = organization(&s.member, &s.organization).await;
    let update = |org_type: &str| {
        s.member.call(
            "OrganizationService/UpdateOrganization",
            json!({
                "id": s.organization,
                "version": opened["version"],
                "content": { "name": "新しい名前", "type": org_type },
            }),
        )
    };
    let reply = update("ORGANIZATION_TYPE_NON_COMMERCIAL").await;
    assert_eq!(reply.code(), "permission_denied");
    update("ORGANIZATION_TYPE_COMMERCIAL").await.ok();
    let body = organization(&s.member, &s.organization).await;
    assert_eq!(body["content"]["name"], "新しい名前");
    for key in ["canChangeType", "canDelete"] {
        assert!(body.get(key).is_none(), "{body}");
    }
    s.test_db.drop().await;
}

#[tokio::test]
async fn reordering_does_not_disturb_editors() {
    let s = setup().await;
    let second = Uuid::new_v4().to_string();
    let (other, _) = register(&s.admin, "模擬店B").await;
    create(&s.admin, &second, &other, "焼きそば").await.ok();
    let opened = get(&s.admin, &s.booth).await.ok();
    let reorder = |ids: Value| {
        s.admin
            .call("BoothService/ReorderBooths", json!({ "ids": ids }))
    };
    // 一覧にないものや、抜けがあれば、最新の一覧でやり直してもらう。
    for ids in [
        json!([s.booth]),
        json!([s.booth, s.booth]),
        json!([s.booth, second, Uuid::new_v4()]),
    ] {
        assert_eq!(reorder(ids).await.code(), "aborted");
    }
    reorder(json!([second, s.booth])).await.ok();
    let list = s
        .admin
        .call("BoothService/ListBooths", json!({}))
        .await
        .ok();
    let names: Vec<_> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| &item["name"])
        .collect();
    assert_eq!(names, ["焼きそば", "たこ焼き"]);
    assert_eq!(get(&s.admin, &s.booth).await.ok(), opened);
    s.test_db.drop().await;
}

#[tokio::test]
async fn an_organization_has_only_one_booth() {
    let s = setup().await;
    let body = organization(&s.member, &s.organization).await;
    assert_eq!(
        body["booth"],
        json!({ "id": s.booth, "name": "たこ焼き", "status": "PUBLISH_STATUS_DRAFT" })
    );
    assert!(body.get("canCreateBooth").is_none());

    let second = Uuid::new_v4().to_string();
    for client in [&s.member, &s.admin] {
        let reply = create(client, &second, &s.organization, "焼きそば").await;
        assert_eq!(reply.code(), "failed_precondition");
        assert_eq!(info(&reply).reason, ErrorReason::BoothExists);
        assert_eq!(info(&reply).related, ["たこ焼き"]);
    }
    // 応答が届かずに送り直した場合は、2つ目として扱わない。
    create(&s.member, &s.booth, &s.organization, "たこ焼き")
        .await
        .ok();

    // 同時に追加しても、1つしかできない。
    let (other, _) = register(&s.admin, "模擬店B").await;
    let creates = (0..5).map(|i| {
        let (client, other) = (s.admin.clone(), other.clone());
        let id = Uuid::new_v4().to_string();
        async move { create(&client, &id, &other, &format!("案{i}")).await }
    });
    let replies = creates
        .collect::<tokio::task::JoinSet<_>>()
        .join_all()
        .await;
    let created = replies.iter().filter(|reply| reply.code() == "ok").count();
    assert_eq!(created, 1);

    // 消すと、新しく追加できる。その間は、前の出展には戻せない。
    let delete = async |id: &str| {
        let version = get(&s.member, id).await.ok()["version"].clone();
        let body = json!({ "id": id, "version": version });
        s.member.call("BoothService/DeleteBooth", body).await.ok();
    };
    delete(&s.booth).await;
    let body = organization(&s.member, &s.organization).await;
    assert_eq!(body["canCreateBooth"], true);
    assert!(body.get("booth").is_none());
    create(&s.member, &second, &s.organization, "焼きそば")
        .await
        .ok();
    let logs = s
        .admin
        .call("AuditService/ListAuditLogs", json!({ "entityId": s.booth }))
        .await
        .ok();
    let restore = json!({ "auditLogId": logs["items"][0]["id"] });
    let reply = s.admin.call("AuditService/Restore", restore.clone()).await;
    assert_eq!(info(&reply).reason, ErrorReason::BoothExists);
    assert_eq!(info(&reply).related, ["焼きそば"]);
    delete(&second).await;
    s.admin.call("AuditService/Restore", restore).await.ok();
    let body = organization(&s.member, &s.organization).await;
    assert_eq!(body["booth"]["name"], "たこ焼き");

    // 団体の一覧で、出展がまだない団体が分かる。
    register(&s.admin, "模擬店C").await;
    let list = s
        .admin
        .call("OrganizationService/ListOrganizations", json!({}))
        .await
        .ok();
    let without: Vec<_> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item.get("booth").is_none())
        .map(|item| &item["organization"]["name"])
        .collect();
    assert_eq!(without, ["実行委員会", "模擬店C"]);
    s.test_db.drop().await;
}
