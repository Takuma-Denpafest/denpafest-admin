//! 使われていない写真の整理
//!
//! 消すのは、どのデータからも使われていない写真のうち、確定した年度のものと、
//! 外してから [`RETENTION_DAYS`] が過ぎたものだけ。

use std::collections::HashSet;

use anyhow::Context;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use toasty::Db;
use uuid::Uuid;

use crate::{
    change::{Actor, Record, record},
    error::AppError,
    images::ImageStore,
    model::{
        AuditAction, BoothImage, EntityType, EventImage, Festival, FestivalStatus, Image, MenuItem,
        NewsImage, Organization, Sponsor,
    },
};

/// 外した写真を残す日数。この間は、変更を元に戻すと写真も戻る。
pub const RETENTION_DAYS: u32 = 30;

/// 写真の枚数とバイト数。監査ログにも残す
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageTotal {
    pub count: u32,
    pub size: u64,
}

impl ImageTotal {
    fn add(&mut self, image: &Image) {
        self.count += 1;
        self.size += u64::try_from(image.size).unwrap_or_default();
    }
}

/// 一度でもデータに付けた写真の内訳
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub used: ImageTotal,
    /// 外したばかりで、まだ消せない
    pub recent: ImageTotal,
    pub expired: ImageTotal,
    pub past_years: ImageTotal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Used,
    Recent,
    Expired,
    PastYear,
}

impl State {
    fn is_deletable(self) -> bool {
        matches!(self, Self::Expired | Self::PastYear)
    }
}

/// 写真を見分けるための、ある時点の様子
struct Criteria {
    referenced: HashSet<Uuid>,
    /// 確定した年度の団体。削除された団体は年度が分からないので、外した日だけで決める
    closed: HashSet<Uuid>,
    /// これより前に外した写真は消せる
    before: Timestamp,
}

impl Criteria {
    async fn load(db: &mut Db, now: Timestamp) -> Result<Self, AppError> {
        let festivals = Festival::filter(Festival::fields().status().eq(FestivalStatus::Closed))
            .exec(db)
            .await?;
        let mut closed = HashSet::new();
        for festival in festivals {
            let organizations = Organization::filter_by_festival_id(festival.id).exec(db);
            closed.extend(organizations.await?.into_iter().map(|o| o.id));
        }
        Ok(Self {
            referenced: referenced(db, None).await?,
            closed,
            before: now - SignedDuration::from_hours(24 * i64::from(RETENTION_DAYS)),
        })
    }

    fn state(&self, image: &Image) -> State {
        if self.referenced.contains(&image.id) {
            State::Used
        } else if self.closed.contains(&image.organization_id) {
            State::PastYear
        } else if image.removed_at.is_some_and(|at| at < self.before) {
            State::Expired
        } else {
            State::Recent
        }
    }
}

/// データが使っている写真。`id` があれば、その写真だけを調べる。
async fn referenced(
    db: &mut impl toasty::Executor,
    id: Option<Uuid>,
) -> Result<HashSet<Uuid>, AppError> {
    let mut ids = HashSet::new();
    macro_rules! collect {
        ($($model:ident.$field:ident),+) => {$(
            let query = match id {
                Some(id) => $model::filter($model::fields().$field().eq(id)),
                None => $model::all(),
            };
            ids.extend(query.exec(db).await?.into_iter().flat_map(|row| Option::<Uuid>::from(row.$field)));
        )+};
    }
    collect!(
        BoothImage.image_id,
        MenuItem.image_id,
        EventImage.image_id,
        NewsImage.image_id,
        Sponsor.banner_image_id,
        Sponsor.person_photo_id
    );
    Ok(ids)
}

/// 一度でもデータに付けた写真。付けていない写真は [`ImageStore::clean_up`] が消す。
async fn attached(db: &mut Db) -> Result<Vec<Image>, AppError> {
    Ok(Image::filter(Image::fields().used().eq(true))
        .order_by(Image::fields().id().asc())
        .exec(db)
        .await?)
}

impl Usage {
    pub async fn load(db: &mut Db, now: Timestamp) -> Result<Self, AppError> {
        let criteria = Criteria::load(db, now).await?;
        let mut usage = Self::default();
        for image in attached(db).await? {
            match criteria.state(&image) {
                State::Used => &mut usage.used,
                State::Recent => &mut usage.recent,
                State::Expired => &mut usage.expired,
                State::PastYear => &mut usage.past_years,
            }
            .add(&image);
        }
        Ok(usage)
    }
}

/// 使われていない写真を消し、消した分を返す。`by` は、操作した人と開いていた年度
pub async fn delete(
    db: Db,
    images: ImageStore,
    by: (Actor, Uuid),
    now: Timestamp,
) -> Result<ImageTotal, AppError> {
    // 画面を閉じて要求が切れても、監査ログを残すところまで続ける。
    tokio::spawn(run(db, images, by, now))
        .await
        .context("deleting unused images stopped unexpectedly")?
}

async fn run(
    mut db: Db,
    images: ImageStore,
    (actor, festival_id): (Actor, Uuid),
    now: Timestamp,
) -> Result<ImageTotal, AppError> {
    let db = &mut db;
    let mut criteria = Criteria::load(db, now).await?;
    let mut deleted = ImageTotal::default();
    let mut result = Ok(());
    for image in attached(db).await? {
        if !criteria.state(&image).is_deletable() {
            continue;
        }
        match delete_one(db, &images, &mut criteria, image.id).await {
            Ok(true) => deleted.add(&image),
            Ok(false) => {}
            Err(error) => {
                result = Err(error);
                break;
            }
        }
    }
    // 途中で失敗しても、そこまでに消した分は残す。
    if deleted.count > 0 {
        let entry = Record {
            before: Some(serde_json::to_value(deleted).map_err(anyhow::Error::from)?),
            ..Record::event(AuditAction::Delete, EntityType::Image, festival_id, "")
        };
        record(db, &actor, festival_id, entry).await?;
        tracing::info!(count = deleted.count, "deleted unused images");
    }
    result.map(|()| deleted)
}

/// 調べた後に使われていたら、消さずに `false` を返す。
async fn delete_one(
    db: &mut Db,
    images: &ImageStore,
    criteria: &mut Criteria,
    id: Uuid,
) -> Result<bool, AppError> {
    let mut tx = db.transaction().await?;
    // 先に行を更新して、この写真を使う保存や巻き戻しが終わるのを待つ。後から来たものは、
    // 消し終わるまで待ってから、写真がないことに気づく。
    Image::filter_by_id(id)
        .update()
        .used(true)
        .exec(&mut tx)
        .await?;
    let Some(image) = Image::filter_by_id(id).first().exec(&mut tx).await? else {
        return Ok(false);
    };
    criteria.referenced.remove(&id);
    criteria
        .referenced
        .extend(referenced(&mut tx, Some(id)).await?);
    if !criteria.state(&image).is_deletable() {
        return Ok(false);
    }
    image.delete().exec(&mut tx).await?;
    // 行の削除を確定する前に本体を消す。本体を消せなければ、次に消すときにやり直す。
    images.delete(id).await?;
    tx.commit().await?;
    Ok(true)
}
