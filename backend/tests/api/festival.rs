use denpafest_admin::model::{Credential, Festival, FestivalStatus};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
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
