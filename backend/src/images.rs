//! 写真の変換と保存

use std::{io::Cursor, sync::Arc, time::Duration};

use anyhow::{Context, anyhow};
use axum::body::Bytes;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, imageops::FilterType};
use jiff::{SignedDuration, Timestamp};
use moxcms::{ColorProfile, Layout, TransformOptions};
use toasty::Db;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::{
    bucket::Bucket, error::AppError, model::Image, proto::denpafest::admin::v1::ErrorReason,
};

pub const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;
/// 変換した後の長辺
const MAX_SIDE: u32 = 1600;
const QUALITY: f32 = 80.0;
/// 小さなファイルが展開で巨大になるのを防ぐ上限。約1億画素のJPEGまで読める
const MAX_DECODED_BYTES: u64 = 320 * 1024 * 1024;
/// 変換は多くのメモリーを使うので、同時に行う数を絞る。
const MAX_CONVERSIONS: usize = 2;
pub const CONTENT_TYPE: &str = "image/webp";

/// アップロードしただけで使われない写真を残す時間
const UNUSED_LIFETIME: SignedDuration = SignedDuration::from_hours(24);
const CLEANUP_INTERVAL: Duration = Duration::from_hours(1);

#[derive(Clone)]
pub struct ImageStore(Arc<Inner>);

struct Inner {
    bucket: Bucket,
    conversions: Semaphore,
}

impl ImageStore {
    pub fn new(bucket: Bucket) -> Self {
        Self(Arc::new(Inner {
            bucket,
            conversions: Semaphore::new(MAX_CONVERSIONS),
        }))
    }

    /// 変換して保存し、IDを返す。元のファイルは残さない。
    pub async fn upload(
        &self,
        db: &mut Db,
        organization_id: Uuid,
        file: Bytes,
    ) -> Result<Uuid, AppError> {
        let converted = {
            let _permit = self
                .0
                .conversions
                .acquire()
                .await
                .context("image conversion was stopped")?;
            tokio::task::spawn_blocking(move || convert(&file))
                .await
                .context("image conversion stopped unexpectedly")??
        };
        let id = Uuid::now_v7();
        let size = converted.content.len();
        // 先に本体を置く。逆にすると、本体のない写真を付けられる間ができる。
        self.put(&Image::key(id), converted.content).await?;
        toasty::create!(Image {
            id: id,
            organization_id: organization_id,
            width: i32::try_from(converted.width).map_err(anyhow::Error::from)?,
            height: i32::try_from(converted.height).map_err(anyhow::Error::from)?,
            size: i32::try_from(size).map_err(anyhow::Error::from)?,
            created_at: Timestamp::now(),
            used: false,
            removed_at: None,
        })
        .exec(db)
        .await?;
        Ok(id)
    }

    /// 本体を消す。すでになければ何もしない。
    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = self.0.bucket.delete(&Image::key(id)).await;
        result.map_err(|error| self.failure(&error))
    }

    pub async fn put(&self, key: &str, content: Bytes) -> Result<(), AppError> {
        let result = self.0.bucket.put(key, content, CONTENT_TYPE).await;
        result.map_err(|error| self.failure(&error))
    }

    pub async fn has(&self, key: &str) -> Result<bool, AppError> {
        let result = self.0.bucket.exists(key).await;
        result.map_err(|error| self.failure(&error))
    }

    /// キーから本体を読む。
    pub async fn read(&self, key: &str) -> Result<Bytes, AppError> {
        self.0.bucket.get(key).await.map_err(|error| match error {
            object_store::Error::NotFound { .. } => AppError::NotFound,
            error => self.failure(&error),
        })
    }

    fn failure(&self, error: &object_store::Error) -> AppError {
        let detail = self.0.bucket.describe(error);
        tracing::error!(error = detail, "image storage failed");
        AppError::ImageStorage
    }

    /// 一度も使われなかった写真を消し続ける。サーバーを起動したときに1回だけ呼ぶ。
    pub async fn clean_up_periodically(self, mut db: Db) {
        // 設定の誤りに、写真を使う前に気づけるようにする。
        if let Err(error) = self.0.bucket.check("images/connection-test").await {
            self.failure(&error);
        }
        loop {
            let before = Timestamp::now() - UNUSED_LIFETIME;
            if let Err(error) = self.clean_up(&mut db, before).await {
                let error = anyhow::Error::from(error);
                tracing::warn!("failed to remove unused images: {error:#}");
            }
            tokio::time::sleep(CLEANUP_INTERVAL).await;
        }
    }

    /// `before` より前にアップロードされ、一度も使われていない写真を消す。
    pub async fn clean_up(&self, db: &mut Db, before: Timestamp) -> Result<(), AppError> {
        let unused = Image::filter(Image::fields().used().eq(false))
            .filter(Image::fields().created_at().lt(before))
            .exec(db)
            .await?;
        for image in unused {
            // 行の削除を確定する前に本体を消す。本体を消せなければ、次の掃除でやり直す。
            let mut tx = db.transaction().await?;
            // 調べた後に使われていたら消さない。
            Image::filter_by_id(image.id)
                .filter(Image::fields().used().eq(false))
                .delete()
                .exec(&mut tx)
                .await?;
            let remaining = Image::filter_by_id(image.id).first().exec(&mut tx).await?;
            if remaining.is_none() {
                self.delete(image.id).await?;
            }
            tx.commit().await?;
        }
        Ok(())
    }
}

struct Converted {
    content: Bytes,
    width: u32,
    height: u32,
}

/// 縮小してWebPにする。撮影場所などの付加情報は引き継がない。
fn convert(file: &[u8]) -> Result<Converted, AppError> {
    let mut image = decode(file).map_err(|error| {
        tracing::info!("rejected an image: {error:#}");
        AppError::invalid("image", ErrorReason::InvalidImage)
    })?;
    if image.width().max(image.height()) > MAX_SIDE {
        image = image.resize(MAX_SIDE, MAX_SIDE, FilterType::Lanczos3);
    }
    let (width, height) = (image.width(), image.height());
    let content = if image.color().has_alpha() {
        webp::Encoder::from_rgba(&image.into_rgba8(), width, height).encode(QUALITY)
    } else {
        webp::Encoder::from_rgb(&image.into_rgb8(), width, height).encode(QUALITY)
    };
    Ok(Converted {
        content: Bytes::copy_from_slice(&content),
        width,
        height,
    })
}

/// 向きと色を直した状態で読む。
fn decode(file: &[u8]) -> anyhow::Result<DynamicImage> {
    let mut reader = ImageReader::new(Cursor::new(file)).with_guessed_format()?;
    // 拡張子や申告された種類ではなく、中身で見分ける。
    match reader.format() {
        Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP) => {}
        format => return Err(anyhow!("unsupported format: {format:?}")),
    }
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODED_BYTES);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    anyhow::ensure!(
        decoder.total_bytes() <= MAX_DECODED_BYTES,
        "too many pixels: {:?}",
        decoder.dimensions()
    );
    let orientation = decoder.orientation()?;
    let profile = decoder.icc_profile().ok().flatten();
    let mut image = DynamicImage::from_decoder(decoder)?;
    // スマートフォンの写真はsRGBより広い色で撮られている。色の情報を捨てる前に合わせる。
    if let Some(converted) = profile.and_then(|profile| to_srgb(&image, &profile)) {
        image = converted;
    }
    image.apply_orientation(orientation);
    Ok(image)
}

/// 変換できない色の情報は無視する。
fn to_srgb(image: &DynamicImage, profile: &[u8]) -> Option<DynamicImage> {
    let profile = ColorProfile::new_from_slice(profile).ok()?;
    let srgb = ColorProfile::new_srgb();
    let convert = |layout, source: &[u8]| {
        let transform = profile
            .create_transform_8bit(layout, &srgb, layout, TransformOptions::default())
            .ok()?;
        let mut converted = vec![0; source.len()];
        transform.transform(source, &mut converted).ok()?;
        Some(converted)
    };
    let (width, height) = (image.width(), image.height());
    match image {
        DynamicImage::ImageRgb8(pixels) => {
            let converted = convert(Layout::Rgb, pixels)?;
            image::RgbImage::from_raw(width, height, converted).map(Into::into)
        }
        DynamicImage::ImageRgba8(pixels) => {
            let converted = convert(Layout::Rgba, pixels)?;
            image::RgbaImage::from_raw(width, height, converted).map(Into::into)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use image::{
        ExtendedColorType, ImageEncoder, codecs::jpeg::JpegEncoder, metadata::Orientation,
    };

    use super::*;

    /// 左半分が赤、右半分が青
    fn jpeg(
        width: u32,
        height: u32,
        prepare: impl FnOnce(&mut JpegEncoder<&mut Vec<u8>>),
    ) -> Vec<u8> {
        let pixels = image::RgbImage::from_fn(width, height, |x, _| {
            image::Rgb(if x < width / 2 {
                [200, 0, 0]
            } else {
                [0, 0, 200]
            })
        });
        let mut file = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut file, 95);
        prepare(&mut encoder);
        encoder
            .write_image(&pixels, width, height, ExtendedColorType::Rgb8)
            .unwrap();
        file
    }

    fn converted(file: &[u8]) -> image::RgbImage {
        let converted = convert(file).unwrap();
        let image = image::load_from_memory_with_format(&converted.content, ImageFormat::WebP)
            .unwrap()
            .into_rgb8();
        assert_eq!(image.dimensions(), (converted.width, converted.height));
        image
    }

    #[test]
    fn large_photos_are_shrunk_and_small_ones_are_kept() {
        assert_eq!(
            converted(&jpeg(3200, 1200, |_| {})).dimensions(),
            (1600, 600)
        );
        assert_eq!(converted(&jpeg(300, 200, |_| {})).dimensions(), (300, 200));
    }

    #[test]
    fn rotation_is_applied_and_metadata_is_dropped() {
        // 撮影情報（Exif）で、時計回りに90度回すように指定する。
        let mut exif =
            b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0".to_vec();
        exif.extend(b"SECRET-PLACE");
        assert_eq!(
            Orientation::from_exif_chunk(&exif),
            Some(Orientation::Rotate90)
        );
        let file = jpeg(80, 40, |encoder| encoder.set_exif_metadata(exif).unwrap());
        assert!(file.windows(12).any(|part| part == b"SECRET-PLACE"));

        let image = converted(&file);
        assert_eq!(image.dimensions(), (40, 80));
        let [top, bottom] = [5, 75].map(|y| *image.get_pixel(20, y));
        assert!(top[0] > 150 && bottom[2] > 150, "{top:?} {bottom:?}");
        let content = convert(&file).unwrap().content;
        assert!(!content.windows(12).any(|part| part == b"SECRET-PLACE"));
    }

    #[test]
    fn wide_colors_are_converted_to_srgb() {
        let profile = ColorProfile::new_display_p3().encode().unwrap();
        let file = jpeg(80, 40, |encoder| encoder.set_icc_profile(profile).unwrap());
        let (plain, wide) = (converted(&jpeg(80, 40, |_| {})), converted(&file));
        // 同じ値でも、Display P3の赤はsRGBの赤より鮮やか。
        assert!(wide.get_pixel(10, 20)[0] > plain.get_pixel(10, 20)[0] + 5);
    }

    #[test]
    fn other_files_are_rejected() {
        let mut gif = b"GIF89a".to_vec();
        gif.extend([0; 100]);
        let mut broken = jpeg(80, 40, |_| {});
        broken.truncate(200);
        for file in [&b""[..], b"<svg></svg>", &gif, &broken] {
            assert!(convert(file).is_err());
        }
    }
}
