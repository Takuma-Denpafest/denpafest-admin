use toasty::Db;
use uuid::Uuid;

use crate::{
    error::AppError,
    proto::denpafest::admin::v1::LiveState,
    publish::{Plan, documents::find},
};

/// 公開中の年度の、これから公開する内容と、すでに公開した内容
pub struct Live(Option<Plan>);

impl Live {
    /// `festival_id` が公開中の年度でなければ、状態はどれも分からないものとして扱う。
    pub async fn load(db: &mut Db, festival_id: Uuid) -> Result<Self, AppError> {
        let plan = Plan::load(db).await?;
        Ok(Self(
            plan.filter(|plan| plan.snapshot.festival.id == festival_id),
        ))
    }

    pub fn state(&self, document: &str, id: Uuid) -> LiveState {
        let Some(plan) = &self.0 else {
            return LiveState::Unspecified;
        };
        // 下書きは、これから公開する内容にも入っていない。
        let Some(next) = find(&plan.documents, document, id) else {
            return LiveState::Unspecified;
        };
        let published = plan.last_success.as_ref();
        match published.and_then(|last| find(&last.documents.0, document, id)) {
            None => LiveState::Waiting,
            Some(live) if live == next => LiveState::Live,
            Some(_) => LiveState::LiveWithChanges,
        }
    }
}
