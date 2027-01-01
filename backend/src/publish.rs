//! 公開JSONの出力。定期の同期と「今すぐ公開」の両方が、同じ処理を使う。

pub mod destination;
pub mod documents;
pub mod settings;

use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use anyhow::Context;
use jiff::Timestamp;
use serde_json::Value;
use toasty::{Db, Json};
use tokio::{sync::Notify, time::Instant};
use uuid::Uuid;

use self::{
    destination::Destination,
    documents::{Checker, Snapshot},
};
use crate::{
    change::{Actor, Record, record},
    error::AppError,
    images::ImageStore,
    model::{
        AuditAction, EntityType, Publication, PublicationStatus, PublishFailure, SyncSettings,
    },
    proto::denpafest::admin::v1::ErrorReason,
    secret::SecretKey,
};

/// 設定を読めないときに、次に試すまでの時間
const FALLBACK_INTERVAL: Duration = Duration::from_mins(5);

#[derive(Clone)]
pub struct Publisher(Arc<Inner>);

struct Inner {
    db: Db,
    secret: SecretKey,
    images: ImageStore,
    checker: Checker,
    /// 公開は1つずつ順に行う。
    running: tokio::sync::Mutex<()>,
    next_run_at: Mutex<Option<Timestamp>>,
    interval_changed: Notify,
}

/// 公開する前に組み立てた内容と、前回までの状態
pub struct Plan {
    pub snapshot: Snapshot,
    pub documents: Value,
    /// 今の同期先に、最後に成功した公開
    pub last_success: Option<Publication>,
    /// 最後に行った公開
    pub latest: Option<Publication>,
    /// 前回の公開から変わったか、前回失敗したか
    pub needs_publish: bool,
}

impl Plan {
    /// 公開中の年度がなければ `None`
    pub async fn load(db: &mut Db) -> Result<Option<Self>, AppError> {
        let Some(snapshot) = Snapshot::read(db).await? else {
            return Ok(None);
        };
        let settings = settings::load(db).await?;
        let documents = snapshot.documents();
        let latest = latest(db).await?;
        let last_success = last_success(db, &settings, snapshot.festival.id).await?;
        // 失敗すると新旧のファイルが混ざっていることがあるので、内容が同じでも送り直す。
        let up_to_date = latest.as_ref().is_some_and(|latest| {
            latest.status == PublicationStatus::Succeeded
                && is_sent_to(latest, &settings)
                && latest.documents.0 == documents
        });
        Ok(Some(Self {
            snapshot,
            documents,
            last_success,
            latest,
            needs_publish: !up_to_date,
        }))
    }
}

pub async fn latest(db: &mut Db) -> Result<Option<Publication>, AppError> {
    Ok(Publication::all()
        .order_by(Publication::fields().id().desc())
        .first()
        .exec(db)
        .await?)
}

async fn last_success(
    db: &mut Db,
    settings: &SyncSettings,
    festival_id: Uuid,
) -> Result<Option<Publication>, AppError> {
    let (Some(endpoint), Some(bucket)) = (&settings.endpoint, &settings.bucket) else {
        return Ok(None);
    };
    Ok(Publication::filter_by_festival_id(festival_id)
        .filter(
            Publication::fields()
                .status()
                .eq(PublicationStatus::Succeeded),
        )
        .filter(Publication::fields().endpoint().eq(endpoint))
        .filter(Publication::fields().bucket().eq(bucket))
        .order_by(Publication::fields().id().desc())
        .first()
        .exec(db)
        .await?)
}

fn is_sent_to(publication: &Publication, settings: &SyncSettings) -> bool {
    settings.endpoint.as_ref() == Some(&publication.endpoint)
        && settings.bucket.as_ref() == Some(&publication.bucket)
}

struct Failure {
    reason: PublishFailure,
    detail: Option<String>,
}

impl From<PublishFailure> for Failure {
    fn from(reason: PublishFailure) -> Self {
        Self {
            reason,
            detail: None,
        }
    }
}

impl Publisher {
    pub fn new(db: Db, secret: SecretKey, images: ImageStore) -> anyhow::Result<Self> {
        Ok(Self(Arc::new(Inner {
            db,
            secret,
            images,
            checker: Checker::new()?,
            running: tokio::sync::Mutex::new(()),
            next_run_at: Mutex::new(None),
            interval_changed: Notify::new(),
        })))
    }

    /// 変更があれば公開し、その記録を返す。変更がなければ何もしない。
    ///
    /// `actor` は、すぐに公開した人。定期の同期なら `None`
    pub async fn publish(&self, actor: Option<Actor>) -> Result<Option<Publication>, AppError> {
        let publisher = self.clone();
        // 画面を閉じて要求が切れても、途中で止めずに最後まで書き込む。
        tokio::spawn(async move { publisher.run(actor).await })
            .await
            .context("publishing stopped unexpectedly")?
    }

    async fn run(&self, actor: Option<Actor>) -> Result<Option<Publication>, AppError> {
        let _running = self.0.running.lock().await;
        let mut db = self.0.db.clone();
        let db = &mut db;
        let destination = Destination::load(&settings::load(db).await?, &self.0.secret)?
            .ok_or(AppError::NotReady(ErrorReason::DestinationNotSet))?;
        let plan = Plan::load(db)
            .await?
            .ok_or(AppError::NotReady(ErrorReason::NoPublishedFestival))?;
        if !plan.needs_publish {
            return Ok(None);
        }

        let previous = match plan.latest {
            // 同時に2つは動かないので、実行中のまま残っているのは途中で止まったもの。
            Some(stopped) if stopped.status == PublicationStatus::Running => {
                Some(finish(db, stopped, Err(PublishFailure::Interrupted.into())).await?)
            }
            previous => previous,
        };
        let (organization_id, organization_name) =
            actor.as_ref().and_then(|a| a.organization.clone()).unzip();
        let publication = toasty::create!(Publication {
            id: Uuid::now_v7(),
            festival_id: plan.snapshot.festival.id,
            organization_id: organization_id,
            organization_name: organization_name,
            status: PublicationStatus::Running,
            endpoint: destination.0.endpoint.clone(),
            bucket: destination.0.name.clone(),
            documents: Json(plan.documents.clone()),
            started_at: Timestamp::now(),
        })
        .exec(db)
        .await?;
        if let Some(actor) = &actor {
            let id = SyncSettings::ID;
            let event = Record::event(AuditAction::Publish, EntityType::Sync, id, "");
            record(db, actor, plan.snapshot.festival.id, event).await?;
        }

        let sent = plan
            .last_success
            .map(|last| documents::image_keys(&last.documents.0))
            .unwrap_or_default();
        let result = self.write(&destination, &plan.documents, &sent).await;
        let publication = finish(db, publication, result).await?;
        if publication.status == PublicationStatus::Succeeded {
            tracing::info!(id = %publication.id, "published");
            return Ok(Some(publication));
        }
        tracing::warn!(id = %publication.id, reason = ?publication.failure, "failed to publish");
        // 定期の同期で同じ失敗が続くときは、履歴を1件にまとめる。
        match previous {
            Some(mut previous)
                if actor.is_none()
                    && previous.failure == publication.failure
                    && previous.failure_detail == publication.failure_detail
                    && previous.endpoint == publication.endpoint
                    && previous.bucket == publication.bucket =>
            {
                let mut tx = db.transaction().await?;
                previous
                    .update()
                    .finished_at(publication.finished_at)
                    .exec(&mut tx)
                    .await?;
                publication.delete().exec(&mut tx).await?;
                tx.commit().await?;
                Ok(Some(previous))
            }
            _ => Ok(Some(publication)),
        }
    }

    /// 検査してから、すべての公開JSONを書き込む。検査に失敗したら何も書き込まない。
    ///
    /// `sent` は、前の公開で同期先に送った写真。消すことはないので、改めて調べない。
    async fn write(
        &self,
        destination: &Destination,
        documents: &Value,
        sent: &BTreeSet<String>,
    ) -> Result<(), Failure> {
        if documents["festival"]["days"] == Value::Array(Vec::new()) {
            return Err(PublishFailure::NoFestivalDays.into());
        }
        let problems = self.0.checker.problems(documents);
        if !problems.is_empty() {
            return Err(Failure {
                reason: PublishFailure::InvalidDocument,
                detail: Some(problems.join(", ")),
            });
        }
        // 写真を先に送る。逆にすると、まだない写真を指す時間ができる。
        for key in documents::image_keys(documents).difference(sent) {
            if !destination.has(key).await? {
                let content = self.0.images.read(key).await.map_err(|_| Failure {
                    reason: PublishFailure::ImageUnavailable,
                    detail: None,
                })?;
                destination.put_image(key, content).await?;
            }
        }
        let now = Timestamp::now();
        for name in documents::NAMES {
            let file = documents::file(documents, name, now);
            destination.put_json(name, &file).await?;
        }
        Ok(())
    }

    /// 決めた間隔で同期を続ける。サーバーを起動したときに1回だけ呼ぶ。
    pub async fn run_periodically(self) {
        loop {
            let started = Instant::now();
            let started_at = Timestamp::now();
            match self.publish(None).await {
                // まだ設定や準備が終わっていないだけなので、次の回を待つ。
                Ok(_) | Err(AppError::NotReady(_)) => {}
                Err(error) => {
                    let error = anyhow::Error::from(error);
                    tracing::error!("periodic sync failed: {error:#}");
                }
            }
            loop {
                // 間隔が変わったら、前回の開始から数え直す。
                let interval = self.interval().await;
                self.set_next_run(started_at.checked_add(interval).ok());
                tokio::select! {
                    () = tokio::time::sleep_until(started + interval) => break,
                    () = self.0.interval_changed.notified() => {}
                }
            }
        }
    }

    async fn interval(&self) -> Duration {
        let mut db = self.0.db.clone();
        settings::load(&mut db)
            .await
            .ok()
            .and_then(|settings| u64::try_from(settings.interval_seconds).ok())
            .map_or(FALLBACK_INTERVAL, Duration::from_secs)
    }

    /// 間隔を変えたことを、定期の同期に伝える。
    pub fn interval_changed(&self) {
        self.0.interval_changed.notify_one();
    }

    fn set_next_run(&self, at: Option<Timestamp>) {
        *self
            .0
            .next_run_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = at;
    }

    pub fn next_run_at(&self) -> Option<Timestamp> {
        *self
            .0
            .next_run_at
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

async fn finish(
    db: &mut Db,
    mut publication: Publication,
    result: Result<(), Failure>,
) -> Result<Publication, AppError> {
    let (status, failure, detail) = match result {
        Ok(()) => (PublicationStatus::Succeeded, None, None),
        Err(Failure { reason, detail }) => (PublicationStatus::Failed, Some(reason), detail),
    };
    publication
        .update()
        .status(status)
        .failure(failure)
        .failure_detail(detail)
        .finished_at(Timestamp::now())
        .exec(db)
        .await?;
    Ok(publication)
}
