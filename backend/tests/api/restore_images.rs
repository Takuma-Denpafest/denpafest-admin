use denpafest_admin::restore_images::{Restored, restore};
use serde_json::json;

use crate::{
    booth::save,
    image::upload,
    support::{app_with, config, images},
    sync::ready,
};

#[tokio::test]
async fn lost_images_are_restored_from_the_destination() {
    let (mut s, storage, publisher) = ready().await;
    let images = images(&storage.endpoint);
    s.app = app_with(s.db.clone(), &images);
    s.member = s.member.on(&s.app);
    let path = |id: &str| format!("images/images/{id}.webp");

    let published = upload(&s.member, &s.organization).await;
    let kept = upload(&s.member, &s.organization).await;
    save(
        &s.member,
        &s.booth,
        json!({ "imageIds": [published, kept] }),
    )
    .await
    .ok();
    publisher.publish(None).await.unwrap().unwrap();
    let unpublished = upload(&s.member, &s.organization).await;
    let original = storage.read(&path(&published));
    storage.remove(&path(&published));
    storage.remove(&path(&unpublished));

    let secret = config().secret_key;
    let result = restore(&mut s.db, &secret, &images).await.unwrap();
    let expected = Restored {
        restored: 1,
        kept: 1,
        missing: 1,
    };
    assert_eq!(result, expected);
    assert_eq!(storage.read(&path(&published)), original);
    assert_eq!(storage.paths("images/").len(), 2);

    // もう一度実行しても、戻した写真はそのまま残る。
    let result = restore(&mut s.db, &secret, &images).await.unwrap();
    assert_eq!((result.restored, result.kept), (0, 2));
    s.test_db.drop().await;
}

#[tokio::test]
async fn restoring_needs_a_destination() {
    let (mut s, _storage, images) = crate::image::with_storage().await;
    let result = restore(&mut s.db, &config().secret_key, &images).await;
    let error = result.unwrap_err().to_string();
    assert_eq!(error, "the sync destination is not set");
    s.test_db.drop().await;
}
