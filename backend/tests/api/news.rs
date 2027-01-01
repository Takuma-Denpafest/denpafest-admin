use denpafest_admin::proto::denpafest::admin::v1::ErrorReason;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    booth::{info, setup},
    login::register,
    support::{Client, Reply},
};

pub async fn create(client: &Client, organization: &str, title: &str) -> (String, Reply) {
    let id = Uuid::new_v4().to_string();
    let body = json!({ "id": id, "organizationId": organization, "title": title });
    let reply = client.call("NewsService/CreateNews", body).await;
    (id, reply)
}

pub async fn get(client: &Client, id: &str) -> Reply {
    client
        .call("NewsService/GetNews", json!({ "id": id }))
        .await
}

/// 今の内容の一部を変えて保存する。
pub async fn save(client: &Client, id: &str, changes: Value) -> Reply {
    let mut body = get(client, id).await.ok();
    for (key, value) in changes.as_object().unwrap() {
        body["content"][key] = value.clone();
    }
    let request = json!({ "id": id, "version": body["version"], "content": body["content"] });
    client.call("NewsService/UpdateNews", request).await
}

#[tokio::test]
async fn only_admins_mark_news_as_important() {
    let s = setup().await;
    let (news, reply) = create(&s.member, &s.organization, "売り切れ").await;
    reply.ok();
    let body = get(&s.member, &news).await.ok();
    assert!(body.get("canMarkImportant").is_none());

    let reply = save(&s.member, &news, json!({ "important": true })).await;
    assert_eq!(reply.code(), "permission_denied");
    save(&s.admin, &news, json!({ "important": true }))
        .await
        .ok();
    // 付いた「重要」は、団体の保存では変わらず、外すこともできない。
    save(&s.member, &news, json!({ "body": "完売しました" }))
        .await
        .ok();
    let reply = save(&s.member, &news, json!({ "important": false })).await;
    assert_eq!(reply.code(), "permission_denied");
    let content = get(&s.member, &news).await.ok()["content"].clone();
    assert_eq!(content["important"], true);
    assert_eq!(content["body"], "完売しました");
    s.test_db.drop().await;
}

#[tokio::test]
async fn news_needs_a_body_and_an_owner() {
    let s = setup().await;
    let (first, reply) = create(&s.member, &s.organization, "売り切れ").await;
    reply.ok();
    let published = json!({ "status": "PUBLISH_STATUS_PUBLISHED" });
    let reply = save(&s.member, &first, published).await;
    assert_eq!(info(&reply).field, "body");
    assert_eq!(info(&reply).reason, ErrorReason::Required);

    let (other, password) = register(&s.admin, "軽音楽部").await;
    let mut stranger = Client::new(&s.app);
    stranger.log_in(&password).await.ok();
    for reply in [
        get(&stranger, &first).await,
        create(&stranger, &s.organization, "なりすまし").await.1,
        stranger.call("NewsService/ListNews", json!({})).await,
        save(&s.member, &first, json!({ "organizationId": other })).await,
    ] {
        assert_eq!(reply.code(), "permission_denied");
    }

    // 新しい順に並び、団体には自分のものだけが見える。
    create(&stranger, &other, "開演が遅れます").await.1.ok();
    let titles = async |client: &Client, organization: &str| {
        let body = json!({ "organizationId": organization });
        let list = client.call("NewsService/ListNews", body).await.ok();
        let items = list["items"].as_array().unwrap().iter();
        items
            .map(|item| item["title"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(titles(&s.admin, "").await, ["開演が遅れます", "売り切れ"]);
    assert_eq!(titles(&stranger, &other).await, ["開演が遅れます"]);
    s.test_db.drop().await;
}
