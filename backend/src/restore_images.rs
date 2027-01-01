//! 失われた写真を、同期先から写真の保存先に戻す

use anyhow::{Context, anyhow};
use toasty::Db;

use crate::{
    images::ImageStore,
    model::Image,
    publish::{destination::Destination, settings},
    secret::SecretKey,
};

/// 枚数
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Restored {
    pub restored: usize,
    /// 保存先に残っていた
    pub kept: usize,
    /// 一度も公開していないので、同期先にもない
    pub missing: usize,
}

/// 途中で失敗しても、もう一度実行すれば続きから戻る。同期先の写真は変えない。
pub async fn restore(
    db: &mut Db,
    secret: &SecretKey,
    images: &ImageStore,
) -> anyhow::Result<Restored> {
    let Destination(source) = Destination::load(&settings::load(db).await?, secret)?
        .context("the sync destination is not set")?;
    let mut result = Restored::default();
    for image in Image::all().exec(db).await? {
        let key = Image::key(image.id);
        if images.has(&key).await? {
            result.kept += 1;
            continue;
        }
        match source.get(&key).await {
            Ok(content) => {
                images.put(&key, content).await?;
                result.restored += 1;
            }
            Err(object_store::Error::NotFound { .. }) => {
                tracing::warn!(key, "the image is not in the sync destination");
                result.missing += 1;
            }
            Err(error) => {
                let detail = source.describe(&error);
                return Err(anyhow!("failed to read {key}: {detail}"));
            }
        }
    }
    Ok(result)
}
