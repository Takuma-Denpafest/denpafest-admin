//! 同期の間隔と同期先の変更

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use toasty::{Db, Transaction};
use uuid::Uuid;

use super::destination::Destination;
use crate::{
    change::{Actor, Record, record},
    error::AppError,
    model::{AuditAction, EntityType, SyncSettings},
    secret::SecretKey,
};

/// 監査ログに残す内容。鍵は記録しない。
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncSettingsContent {
    pub interval_seconds: i32,
    pub endpoint: Option<String>,
    pub bucket: Option<String>,
}

impl From<&SyncSettings> for SyncSettingsContent {
    fn from(settings: &SyncSettings) -> Self {
        Self {
            interval_seconds: settings.interval_seconds,
            endpoint: settings.endpoint.clone(),
            bucket: settings.bucket.clone(),
        }
    }
}

pub async fn load(db: &mut impl toasty::Executor) -> Result<SyncSettings, AppError> {
    Ok(SyncSettings::get_by_id(db, SyncSettings::ID).await?)
}

/// 開いたときの版から変わっていなければ、設定を開いてほかの変更を待たせる。
async fn open(tx: &mut Transaction<'_>, version: u64) -> Result<SyncSettings, AppError> {
    // この行を先に更新することで、ほかの変更が終わるまで待つ。版番号も1つ増える。
    SyncSettings::filter_by_id(SyncSettings::ID)
        .update()
        .updated_at(Timestamp::now())
        .exec(&mut *tx)
        .await?;
    let settings = load(tx).await?;
    if settings.version == version + 1 {
        Ok(settings)
    } else {
        Err(AppError::Conflict)
    }
}

/// `by` は、操作した人と、そのとき開いていた年度
pub async fn set_interval(
    db: &mut Db,
    version: u64,
    seconds: i32,
    by: (&Actor, Uuid),
) -> Result<(), AppError> {
    let mut tx = db.transaction().await?;
    let mut settings = open(&mut tx, version).await?;
    let before = (&settings).into();
    settings
        .update()
        .interval_seconds(seconds)
        .exec(&mut tx)
        .await?;
    save(tx, before, &settings, by).await
}

pub async fn set_destination(
    db: &mut Db,
    secret: &SecretKey,
    version: u64,
    destination: &Destination,
    by: (&Actor, Uuid),
) -> Result<(), AppError> {
    let encrypted = secret.encrypt(SyncSettings::ID, &destination.secret_access_key)?;
    let mut tx = db.transaction().await?;
    let mut settings = open(&mut tx, version).await?;
    let before = (&settings).into();
    settings
        .update()
        .endpoint(destination.endpoint.clone())
        .bucket(destination.bucket.clone())
        .access_key_id(destination.access_key_id.clone())
        .secret_encrypted(encrypted)
        .exec(&mut tx)
        .await?;
    save(tx, before, &settings, by).await
}

async fn save(
    mut tx: Transaction<'_>,
    before: SyncSettingsContent,
    settings: &SyncSettings,
    (actor, festival_id): (&Actor, Uuid),
) -> Result<(), AppError> {
    let after = SyncSettingsContent::from(settings);
    let json = |content| serde_json::to_value(content).map_err(anyhow::Error::from);
    let entry = Record {
        action: AuditAction::Edit,
        entity_type: EntityType::Sync,
        entity_id: SyncSettings::ID,
        entity_name: None,
        before: Some(json(before)?),
        after: Some(json(after)?),
    };
    record(&mut tx, actor, festival_id, entry).await?;
    Ok(tx.commit().await?)
}
