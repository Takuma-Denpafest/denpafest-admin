use axum::Router;
use denpafest_admin::{
    change::Actor,
    festival,
    model::{Credential, Festival, FestivalStatus, LoginSession, Organization},
};
use http::header::SET_COOKIE;
use jiff::Timestamp;
use serde_json::{Value, json};
use toasty::Db;
use uuid::Uuid;

use crate::support::{Client, TestDb, app, config};

/// 年度と実行委員会を作り、実行委員としてログインする。
pub async fn start() -> (TestDb, Db, Router, Client) {
    let (test_db, mut db) = TestDb::create().await;
    let secret = config().secret_key;
    festival::create(
        &mut db,
        &secret,
        Uuid::new_v4(),
        2027,
        1,
        "テスト電波祭",
        &Actor::default(),
    )
    .await
    .unwrap();
    let password = festival::admin_password(&mut db, &secret).await.unwrap();
    let app = app(db.clone());
    let mut admin = Client::new(&app);
    admin.log_in(&password).await.ok();
    (test_db, db, app, admin)
}

/// 団体を登録し、IDとパスワードを返す。
pub async fn register(admin: &Client, name: &str) -> (String, String) {
    let id = Uuid::new_v4().to_string();
    let body = admin
        .call(
            "OrganizationService/CreateOrganization",
            json!({ "id": id, "name": name, "type": "ORGANIZATION_TYPE_COMMERCIAL" }),
        )
        .await
        .ok();
    (id, body["password"].as_str().unwrap().to_owned())
}

pub async fn session(client: &Client) -> crate::support::Reply {
    client.call("AuthService/GetSession", json!({})).await
}

#[tokio::test]
async fn admin_registers_an_organization_that_can_log_in() {
    let (test_db, _db, app, admin) = start().await;
    let body = session(&admin).await.ok();
    assert_eq!(body["canManageOrganizations"], true);
    assert_eq!(body["festival"]["name"], "テスト電波祭");

    let (id, password) = register(&admin, "模擬店A").await;
    let mut member = Client::new(&app);
    // 区切りを省き、大文字で打っても通る。
    let reply = member
        .log_in(&password.replace('-', "").to_uppercase())
        .await;
    let cookie = reply.headers[SET_COOKIE].to_str().unwrap().to_owned();
    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Strict"));
    reply.ok();

    let body = session(&member).await.ok();
    assert_eq!(body["organization"]["name"], "模擬店A");
    assert_eq!(body["organization"]["id"], id);
    for key in ["canManageOrganizations", "canCreateFestival"] {
        assert!(body.get(key).is_none(), "{body}");
    }

    let list = admin
        .call("OrganizationService/ListOrganizations", json!({}))
        .await
        .ok();
    assert_eq!(list["items"].as_array().unwrap().len(), 2);
    let passwords = admin
        .call(
            "CredentialService/ListPasswords",
            json!({ "organizationIds": [id] }),
        )
        .await
        .ok();
    assert_eq!(
        passwords["items"],
        json!([{ "organizationId": id, "organizationName": "模擬店A", "password": password }])
    );
    test_db.drop().await;
}

#[tokio::test]
async fn members_and_guests_cannot_reach_other_data() {
    let (test_db, _db, app, admin) = start().await;
    let (own, password) = register(&admin, "模擬店A").await;
    let (other, _) = register(&admin, "模擬店B").await;
    let mut member = Client::new(&app);
    member.log_in(&password).await.ok();

    let get = |client: &Client, id: &str| {
        let (client, id) = (client.clone(), id.to_owned());
        async move {
            client
                .call("OrganizationService/GetOrganization", json!({ "id": id }))
                .await
        }
    };
    get(&member, &own).await.ok();
    assert_eq!(get(&member, &other).await.code(), "permission_denied");
    assert_eq!(
        get(&member, &Uuid::new_v4().to_string()).await.code(),
        "not_found"
    );

    let admin_only = [
        ("OrganizationService/ListOrganizations", json!({})),
        (
            "OrganizationService/CreateOrganization",
            json!({ "id": Uuid::new_v4(), "name": "C", "type": "ORGANIZATION_TYPE_COMMERCIAL" }),
        ),
        ("CredentialService/ListPasswords", json!({})),
        (
            "FestivalService/CreateFestival",
            json!({ "id": Uuid::new_v4(), "year": 2028, "edition": 2, "name": "D" }),
        ),
        (
            "CredentialService/ReissuePassword",
            json!({ "organizationId": own }),
        ),
    ];
    for (method, body) in admin_only {
        let reply = member.call(method, body.clone()).await;
        assert_eq!(reply.code(), "permission_denied", "{method}");
        let reply = Client::new(&app).call(method, body).await;
        assert_eq!(reply.code(), "unauthenticated", "{method}");
    }
    test_db.drop().await;
}

#[tokio::test]
async fn reissuing_ends_every_other_login_at_once() {
    let (test_db, _db, app, admin) = start().await;
    let (id, old) = register(&admin, "模擬店A").await;
    let mut member = Client::new(&app);
    member.log_in(&old).await.ok();

    let reissue = |id: String| {
        let admin = admin.clone();
        async move {
            let body = admin
                .call(
                    "CredentialService/ReissuePassword",
                    json!({ "organizationId": id }),
                )
                .await
                .ok();
            body["password"].as_str().unwrap().to_owned()
        }
    };
    let new = reissue(id).await;
    assert_eq!(session(&member).await.code(), "unauthenticated");
    assert_eq!(member.log_in(&old).await.code(), "unauthenticated");
    member.log_in(&new).await.ok();

    // 自分の団体を作り直した人は、新しいパスワードを読めるようにログインしたままにする。
    let me = session(&admin).await.ok();
    let new = reissue(me["organization"]["id"].as_str().unwrap().to_owned()).await;
    session(&admin).await.ok();
    Client::new(&app).log_in(&new).await.ok();
    test_db.drop().await;
}

#[tokio::test]
async fn sessions_end_on_logout_and_expiry() {
    let (test_db, mut db, _app, admin) = start().await;
    let stolen = admin.clone();
    admin.call("AuthService/Logout", json!({})).await.ok();
    assert_eq!(session(&stolen).await.code(), "unauthenticated");

    let mut admin = admin;
    let password = festival::admin_password(&mut db, &config().secret_key)
        .await
        .unwrap();
    admin.log_in(&password).await.ok();
    let mut login = LoginSession::all().exec(&mut db).await.unwrap().remove(0);
    login
        .update()
        .expires_at(Timestamp::now())
        .exec(&mut db)
        .await
        .unwrap();
    assert_eq!(session(&admin).await.code(), "unauthenticated");
    // 次のログインで、期限が切れたものを片付ける。
    admin.log_in(&password).await.ok();
    assert_eq!(LoginSession::all().exec(&mut db).await.unwrap().len(), 1);
    test_db.drop().await;
}

#[tokio::test]
async fn registering_twice_with_the_same_id_creates_one() {
    let (test_db, mut db, _app, admin) = start().await;
    let id = Uuid::new_v4();
    let request = json!({ "id": id, "name": " 模擬店A ", "type": "ORGANIZATION_TYPE_NO_BOOTH" });
    let create = |body: Value| {
        let admin = admin.clone();
        async move {
            admin
                .call("OrganizationService/CreateOrganization", body)
                .await
        }
    };
    let first = create(request.clone()).await.ok();
    assert_eq!(first["organization"]["name"], "模擬店A");
    assert_eq!(create(request).await.ok(), first);
    assert_eq!(Credential::all().exec(&mut db).await.unwrap().len(), 2);

    for (name, org_type) in [
        ("  ", "ORGANIZATION_TYPE_COMMERCIAL"),
        ("別の名前", "ORGANIZATION_TYPE_NO_BOOTH"),
        ("実行委員", "ORGANIZATION_TYPE_ADMIN"),
        ("未指定", "ORGANIZATION_TYPE_UNSPECIFIED"),
    ] {
        let id = if name == "別の名前" {
            id
        } else {
            Uuid::new_v4()
        };
        let reply = create(json!({ "id": id, "name": name, "type": org_type })).await;
        assert_eq!(reply.code(), "invalid_argument", "{name}");
        assert_eq!(
            reply.body["details"][0]["type"],
            "denpafest.admin.v1.ErrorInfo"
        );
    }
    test_db.drop().await;
}

#[tokio::test]
async fn a_closed_festival_is_read_only() {
    let (test_db, mut db, app, admin) = start().await;
    let (id, password) = register(&admin, "模擬店A").await;
    let mut member = Client::new(&app);
    member.log_in(&password).await.ok();
    let mut festival = Festival::all().exec(&mut db).await.unwrap().remove(0);
    festival
        .update()
        .status(FestivalStatus::Closed)
        .exec(&mut db)
        .await
        .unwrap();

    assert_eq!(session(&member).await.code(), "unauthenticated");
    assert_eq!(member.log_in(&password).await.code(), "unauthenticated");
    admin
        .call("OrganizationService/ListOrganizations", json!({}))
        .await
        .ok();
    let reply = admin
        .call(
            "CredentialService/ReissuePassword",
            json!({ "organizationId": id }),
        )
        .await;
    assert_eq!(reply.code(), "failed_precondition");
    test_db.drop().await;
}

#[tokio::test]
async fn repeated_failures_block_only_that_address() {
    let (test_db, _db, app, admin) = start().await;
    let (_, password) = register(&admin, "模擬店A").await;
    let mut attacker = Client::new(&app).with_ip("10.0.0.66");
    for _ in 0..20 {
        assert_eq!(attacker.log_in("wrong").await.code(), "unauthenticated");
    }
    assert_eq!(
        attacker.log_in(&password).await.code(),
        "resource_exhausted"
    );
    Client::new(&app).log_in(&password).await.ok();
    test_db.drop().await;
}

/// 作り直しの直前に照合を終えたログインが、直後に記録された場合
#[tokio::test]
async fn a_login_racing_with_reissue_does_not_survive() {
    let (test_db, mut db, app, admin) = start().await;
    let (id, password) = register(&admin, "模擬店A").await;
    let mut member = Client::new(&app);
    member.log_in(&password).await.ok();
    let id: Uuid = id.parse().unwrap();
    let organization = Organization::filter_by_id(id)
        .first()
        .exec(&mut db)
        .await
        .unwrap()
        .unwrap();
    let mut credential = Credential::filter_by_id(organization.credential_id)
        .first()
        .exec(&mut db)
        .await
        .unwrap()
        .unwrap();
    credential
        .update()
        .issued_at(Timestamp::now())
        .exec(&mut db)
        .await
        .unwrap();
    assert_eq!(session(&member).await.code(), "unauthenticated");
    test_db.drop().await;
}
