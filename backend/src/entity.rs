//! 1件として保存し、巻き戻すデータ

mod booth;
mod bus;
mod event;
mod festival;
mod festival_day;
mod karaoke;
mod location;
mod news;
mod organization;
mod parts;
mod sponsor;

pub use booth::{BoothContent, MenuItemContent};
pub use bus::{BusContent, BusDirectionContent, BusTripContent};
pub use event::EventContent;
pub use festival::{FestivalContent, check_edition};
pub use festival_day::{FestivalDayContent, TimetableItemContent};
pub use karaoke::{KaraokeContent, KaraokeEntryContent, KaraokeSongContent};
pub use location::LocationContent;
pub use news::NewsContent;
pub use organization::OrganizationContent;
pub use parts::SessionContent;
pub use sponsor::SponsorContent;

use std::collections::HashSet;

use serde::{Serialize, de::DeserializeOwned};
use uuid::Uuid;

use crate::{change::Change, error::AppError, model::EntityType, proto::denpafest::admin::v1};

/// 監査ログにそのまま残す内容。項目を変えるときは、古い記録も読めるようにする。
///
/// 一時的に触れるだけの版番号や表示順は含めない。
#[expect(
    async_fn_in_trait,
    reason = "このクレートの中だけで使い、Sendが要る場面では具体的な型になっている"
)]
pub trait Entity: Serialize + DeserializeOwned + PartialEq {
    const TYPE: EntityType;

    fn name(&self) -> String;

    /// 年度の中から探し、版番号と一緒に返す。
    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError>;

    /// 編集のほかに権限が要る項目を、`current` と同じにする。
    fn keep_restricted(&mut self, _current: &Self) {}

    /// 使っている写真
    fn images(&self) -> Vec<Uuid> {
        Vec::new()
    }

    /// `existing` にない写真を外す。
    fn drop_missing_images(&mut self, _existing: &HashSet<Uuid>) {}

    /// 値の誤りと、参照先があるかを調べる。追加、変更、巻き戻しの前に必ず呼ばれる。
    async fn check(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError>;

    async fn insert(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError>;

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError>;

    /// これを使っているデータの名前。あれば削除できない。
    async fn used_by(&self, change: &mut Change<'_>, id: Uuid) -> Result<Vec<String>, AppError>;

    async fn remove(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError>;
}

const MAX_NAME_CHARS: usize = 100;
const MAX_TEXT_CHARS: usize = 2000;

/// 前後の空白を除いた、1行の必須の文字
pub fn check_name(field: &str, name: &str) -> Result<(), AppError> {
    let reason = if name.trim().is_empty() {
        v1::ErrorReason::Required
    } else if name.chars().count() > MAX_NAME_CHARS {
        v1::ErrorReason::TooLong
    } else if name.chars().any(char::is_control) {
        v1::ErrorReason::InvalidValue
    } else {
        return Ok(());
    };
    Err(AppError::invalid(field.to_owned(), reason))
}

/// 改行してもよい、任意の文章
fn check_text(field: &str, text: Option<&str>) -> Result<(), AppError> {
    if text.is_some_and(|text| text.chars().count() > MAX_TEXT_CHARS) {
        return Err(AppError::invalid(
            field.to_owned(),
            v1::ErrorReason::TooLong,
        ));
    }
    Ok(())
}

/// 空の文字を「なし」にそろえる。
pub fn optional(text: &str) -> Option<String> {
    Some(text.trim().to_owned()).filter(|text| !text.is_empty())
}
