use denpafest_admin::model::{Credential, Festival, FestivalStatus};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    audit::restore,
    booth::{info, save, setup},
    login::{register, session, start},
    support::{Client, Reply},
};

async fn create(admin: &Client, body: Value) -> Reply {
    admin.call("FestivalService/CreateFestival", body).await
}

fn request(id: Uuid, year: i32) -> Value {
    json!({ "id": id, "year": year, "edition": 2, "name": " 次の電波祭 " })
}

#[tokio::test]
async fn admin_works_on_two_years_with_one_password() {
    let (test_db, mut db, app, admin) = start().await;
    let (old, _) = register(&admin, "今年の団体").await;
    let id = Uuid::new_v4();
    let first = create(&admin, request(id, 2028)).await.ok();
    assert_eq!(
        first["festival"],
        json!({ "year": 2028, "edition": 2, "name": "次の電波祭", "status": "FESTIVAL_STATUS_PREPARING" })
    );
    // 応答が届かずに送り直しても、1つしか作らない。
    assert_eq!(create(&admin, request(id, 2028)).await.ok(), first);
    // 実行委員会のパスワードは増えない（もう1つは「今年の団体」）。
    assert_eq!(Credential::all().exec(&mut db).await.unwrap().len(), 2);

    let next = admin.clone().with_year("2028");
    let body = session(&next).await.ok();
    assert_eq!(body["festival"]["year"], 2028);
    let years: Vec<_> = body["festivals"].as_array().unwrap().iter().collect();
    assert_eq!(
        (&years[0]["year"], &years[1]["year"]),
        (&json!(2028), &json!(2027))
    );

    // 年度ごとに団体が分かれる。
    let (new, password) = register(&next, "来年の団体").await;
    let names = |client: Client| async move {
        let body = client
            .call("OrganizationService/ListOrganizations", json!({}))
            .await
            .ok();
        let items = body["items"].as_array().unwrap().clone();
        items
            .iter()
            .map(|item| item["organization"]["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let this = admin.clone().with_year("2027");
    assert_eq!(names(this.clone()).await, ["今年の団体", "実行委員会"]);
    assert_eq!(names(next.clone()).await, ["実行委員会", "来年の団体"]);
    for (client, id) in [(&this, &new), (&next, &old)] {
        let reply = client
            .call("OrganizationService/GetOrganization", json!({ "id": id }))
            .await;
        assert_eq!(reply.code(), "not_found");
    }

    // 団体は、自分の年度のほかを開けない。
    let mut member = Client::new(&app);
    member.log_in(&password).await.ok();
    assert_eq!(session(&member).await.ok()["festival"]["year"], 2028);
    for year in ["2027", "x"] {
        let reply = session(&member.clone().with_year(year)).await;
        assert_eq!(reply.code(), "not_found", "{year}");
    }
    test_db.drop().await;
}

#[tokio::test]
async fn reissuing_the_admin_password_applies_to_every_year() {
    let (test_db, _db, app, admin) = start().await;
    create(&admin, request(Uuid::new_v4(), 2028)).await.ok();
    let next = admin.clone().with_year("2028");
    let me = session(&next).await.ok();
    let body = next
        .call(
            "CredentialService/ReissuePassword",
            json!({ "organizationId": me["organization"]["id"] }),
        )
        .await
        .ok();
    let mut other = Client::new(&app);
    other.log_in(body["password"].as_str().unwrap()).await.ok();
    for year in ["2027", "2028"] {
        for client in [&admin, &other] {
            session(&client.clone().with_year(year)).await.ok();
        }
    }
    test_db.drop().await;
}

#[tokio::test]
async fn the_published_year_opens_first() {
    let (test_db, mut db, _app, admin) = start().await;
    create(&admin, request(Uuid::new_v4(), 2028)).await.ok();
    assert_eq!(session(&admin).await.ok()["festival"]["year"], 2028);
    let mut festival = Festival::filter_by_year(2027)
        .first()
        .exec(&mut db)
        .await
        .unwrap()
        .unwrap();
    festival
        .update()
        .status(FestivalStatus::Published)
        .exec(&mut db)
        .await
        .unwrap();
    assert_eq!(session(&admin).await.ok()["festival"]["year"], 2027);
    test_db.drop().await;
}

#[tokio::test]
async fn invalid_festivals_are_rejected_with_the_field() {
    let (test_db, mut db, _app, admin) = start().await;
    let cases = [
        (request(Uuid::new_v4(), 2027), "year"),
        (request(Uuid::new_v4(), 28), "year"),
        (
            json!({ "id": Uuid::new_v4(), "year": 2028, "name": "A" }),
            "edition",
        ),
        (
            json!({ "id": Uuid::new_v4(), "year": 2028, "edition": 2 }),
            "name",
        ),
    ];
    for (body, field) in cases {
        let reply = create(&admin, body.clone()).await;
        assert_eq!(reply.code(), "invalid_argument", "{body}");
        assert_eq!(reply.body["message"], format!("invalid input: {field}"));
    }
    assert_eq!(Festival::all().exec(&mut db).await.unwrap().len(), 1);
    test_db.drop().await;
}

#[tokio::test]
async fn basic_information_is_edited_and_undone() {
    let s = setup().await;
    let get = async || {
        let reply = s.admin.call("FestivalService/GetFestival", json!({})).await;
        reply.ok()
    };
    let update = |version: &Value, content: Value| {
        s.admin.call(
            "FestivalService/UpdateFestival",
            json!({ "version": version, "content": content }),
        )
    };
    let opened = get().await;
    assert_eq!(opened["canEdit"], true);
    let content = json!({
        "edition": 3,
        "name": " 第3回電波祭 ",
        "theme": "つながる",
        "greetingStudent": "ようこそ。\n楽しんでください。",
    });
    // ほかのデータの変更は、基本情報の保存とぶつからない。
    save(&s.admin, &s.booth, json!({ "name": "変更後" }))
        .await
        .ok();
    update(&opened["version"], content.clone()).await.ok();
    let saved = get().await;
    assert_eq!(saved["content"]["name"], "第3回電波祭");
    assert_eq!(saved["content"]["theme"], "つながる");
    let reply = update(&opened["version"], content).await;
    assert_eq!(reply.code(), "aborted");

    for (field, value) in [
        ("edition", json!(0)),
        ("name", json!("")),
        ("theme", json!("1\n2")),
    ] {
        let mut wrong = saved["content"].clone();
        wrong[field] = value;
        let reply = update(&saved["version"], wrong).await;
        assert_eq!(info(&reply).field, field);
    }
    for method in ["GetFestival", "UpdateFestival"] {
        let reply = s
            .member
            .call(&format!("FestivalService/{method}"), json!({}))
            .await;
        assert_eq!(reply.code(), "permission_denied", "{method}");
    }

    let filter = json!({ "entityType": "ENTITY_TYPE_FESTIVAL" });
    let logs = s
        .admin
        .call("AuditService/ListAuditLogs", filter)
        .await
        .ok();
    restore(&s.admin, logs["items"][0]["entityId"].as_str().unwrap())
        .await
        .ok();
    assert_eq!(get().await["content"], opened["content"]);
    s.test_db.drop().await;
}
