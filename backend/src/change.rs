//! データの変更。検査、保存、監査ログを1つのトランザクションにまとめる。
//!
//! 変更はすべて [`Change`] を通す。種類ごとの読み書きは [`Entity`] が受け持つ。

use jiff::Timestamp;
use serde_json::Value;
use toasty::{Json, Transaction};
use uuid::Uuid;

use crate::{
    access::Authorized,
    entity::{BoothContent, Entity},
    error::AppError,
    model::{AuditAction, AuditLog, EntityType, Festival, FestivalStatus},
    proto::denpafest::admin::v1::ErrorReason,
    secret::SecretKey,
};

/// 1回の保存
pub struct Change<'a> {
    pub tx: Transaction<'a>,
    pub festival_id: Uuid,
    /// 変更したデータに付ける版番号
    pub version: u64,
    pub secret: SecretKey,
    pub actor: Actor,
}

/// 監査ログに残す、操作した人
#[derive(Debug, Clone, Default)]
pub struct Actor {
    pub organization: Option<(Uuid, String)>,
    pub request_id: Option<String>,
}

/// 監査ログの対象と内容
pub struct Record<'a> {
    pub action: AuditAction,
    pub entity_type: EntityType,
    pub entity_id: Uuid,
    pub entity_name: Option<&'a str>,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

impl<'a> Record<'a> {
    /// 内容の変化を伴わない操作
    pub fn event(action: AuditAction, entity_type: EntityType, id: Uuid, name: &'a str) -> Self {
        Self {
            action,
            entity_type,
            entity_id: id,
            entity_name: Some(name).filter(|name| !name.is_empty()),
            before: None,
            after: None,
        }
    }
}

/// 監査ログを1件加える。
pub async fn record(
    db: &mut impl toasty::Executor,
    actor: &Actor,
    festival_id: Uuid,
    record: Record<'_>,
) -> Result<(), AppError> {
    let (organization_id, organization_name) = actor.organization.clone().unzip();
    toasty::create!(AuditLog {
        id: Uuid::now_v7(),
        festival_id: festival_id,
        organization_id: organization_id,
        organization_name: organization_name,
        request_id: actor.request_id.clone(),
        occurred_at: Timestamp::now(),
        action: record.action,
        entity_type: record.entity_type,
        entity_id: record.entity_id,
        entity_name: record.entity_name.map(str::to_owned),
        before: record.before.map(Json),
        after: record.after.map(Json),
    })
    .exec(db)
    .await?;
    Ok(())
}

impl<R> Authorized<R> {
    /// 変更を始める。[`Change::commit`] を呼ぶまで何も保存されない。
    ///
    /// 同じ年度の変更は1つずつ順に行う。検査してから保存するまでの間に、
    /// 参照先が消えるといった食い違いが起きない。
    pub async fn begin(&mut self) -> Result<Change<'_>, AppError> {
        let mut change = self.read().await?;
        // この行を先に更新することで、ほかの変更が終わるまで待つ。
        Festival::filter_by_id(change.festival_id)
            .update()
            .changed_at(Timestamp::now())
            .exec(&mut change.tx)
            .await?;
        // 権限を判定した後に年度が確定していたら、ここで止める。
        let festival = Festival::get_by_id(&mut change.tx, change.festival_id).await?;
        if festival.status == FestivalStatus::Closed {
            return Err(AppError::FestivalLocked);
        }
        change.version = festival.version;
        Ok(change)
    }

    /// 変更と同じ読み方で、読むだけにする。確定した年度でも使える。
    pub async fn read(&mut self) -> Result<Change<'_>, AppError> {
        let actor = self.actor();
        Ok(Change {
            tx: self.db.transaction().await?,
            festival_id: self.principal.organization.festival_id,
            version: 0,
            secret: self.secret.clone(),
            actor,
        })
    }

    pub fn actor(&self) -> Actor {
        let organization = &self.principal.organization;
        Actor {
            organization: Some((organization.id, organization.name.clone())),
            request_id: self.request_id.clone(),
        }
    }
}

impl Change<'_> {
    pub async fn commit(self) -> Result<(), AppError> {
        Ok(self.tx.commit().await?)
    }

    pub async fn record(&mut self, entry: Record<'_>) -> Result<(), AppError> {
        record(&mut self.tx, &self.actor, self.festival_id, entry).await
    }

    /// 追加する。同じIDで同じ内容がすでにあれば、送り直しとみなして何もしない。
    pub async fn create<E: Entity>(&mut self, id: Uuid, content: E) -> Result<(), AppError> {
        match E::load(self, id).await? {
            Some((_, existing)) if existing == content => Ok(()),
            Some(_) => Err(AppError::invalid("id", ErrorReason::InvalidValue)),
            None => {
                content.check(self, id).await?;
                content.insert(self, id).await?;
                self.record_content(AuditAction::Create, id, None, Some(&content))
                    .await
            }
        }
    }

    /// 開いたときの版から変わっていなければ置き換え、新しい版番号を返す。
    pub async fn update<E: Entity>(
        &mut self,
        id: Uuid,
        version: u64,
        content: E,
    ) -> Result<u64, AppError> {
        let before = self.current::<E>(id, version).await?;
        if before == content {
            return Ok(version);
        }
        content.check(self, id).await?;
        content.replace(self, id).await?;
        self.record_content(AuditAction::Edit, id, Some(&before), Some(&content))
            .await?;
        Ok(self.version)
    }

    pub async fn delete<E: Entity>(&mut self, id: Uuid, version: u64) -> Result<(), AppError> {
        let before = self.current::<E>(id, version).await?;
        let used_by = before.used_by(self, id).await?;
        if !used_by.is_empty() {
            return Err(AppError::InUse { used_by });
        }
        before.remove(self, id).await?;
        self.record_content(AuditAction::Delete, id, Some(&before), None)
            .await
    }

    /// 選んだ内容に戻す。`version` は、確認したときの版番号。削除済みなら0
    pub async fn restore<E: Entity>(
        &mut self,
        id: Uuid,
        version: u64,
        content: Value,
    ) -> Result<(), AppError> {
        let content: E = serde_json::from_value(content).map_err(anyhow::Error::from)?;
        let before = match E::load(self, id).await? {
            Some((current, before)) if current == version => Some(before),
            None if version == 0 => None,
            _ => return Err(AppError::Conflict),
        };
        if before.as_ref() == Some(&content) {
            return Ok(());
        }
        content.check(self, id).await?;
        if before.is_some() {
            content.replace(self, id).await?;
        } else {
            content.insert(self, id).await?;
        }
        self.record_content(AuditAction::Restore, id, before.as_ref(), Some(&content))
            .await
    }

    /// 場所を割り当てられない人の保存で、場所が変わっていないことを確かめる。
    pub async fn keep_location(
        &mut self,
        id: Uuid,
        version: u64,
        content: &BoothContent,
    ) -> Result<(), AppError> {
        let current = self.current::<BoothContent>(id, version).await?;
        if current.location_id == content.location_id {
            Ok(())
        } else {
            Err(AppError::PermissionDenied)
        }
    }

    async fn current<E: Entity>(&mut self, id: Uuid, version: u64) -> Result<E, AppError> {
        let (current, content) = E::load(self, id).await?.ok_or(AppError::NotFound)?;
        if current == version {
            Ok(content)
        } else {
            Err(AppError::Conflict)
        }
    }

    async fn record_content<E: Entity>(
        &mut self,
        action: AuditAction,
        id: Uuid,
        before: Option<&E>,
        after: Option<&E>,
    ) -> Result<(), AppError> {
        let name = after.or(before).map(Entity::name);
        let json = |content: Option<&E>| {
            content
                .map(serde_json::to_value)
                .transpose()
                .map_err(anyhow::Error::from)
        };
        self.record(Record {
            action,
            entity_type: E::TYPE,
            entity_id: id,
            entity_name: name.as_deref(),
            before: json(before)?,
            after: json(after)?,
        })
        .await
    }

    /// 参照先がなければ、最後に使われていた名前を添えて失敗する。
    pub async fn missing(&mut self, field: String, id: Uuid) -> AppError {
        let last = AuditLog::filter_by_entity_id(id)
            .order_by(AuditLog::fields().id().desc())
            .first()
            .exec(&mut self.tx)
            .await;
        match last {
            Ok(log) => AppError::MissingReference {
                field,
                name: log.and_then(|log| log.entity_name),
            },
            Err(error) => error.into(),
        }
    }
}
