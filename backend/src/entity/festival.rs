use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Entity, check_name, check_text};
use crate::{
    change::Change,
    error::AppError,
    model::{EntityType, Festival},
    proto::denpafest::admin::v1::ErrorReason,
};

/// 年度の基本情報。開催年は、開催日やURLの元になるので変えられない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FestivalContent {
    pub edition: i32,
    pub name: String,
    pub theme: Option<String>,
    pub theme_description: Option<String>,
    pub greeting_student: Option<String>,
    pub greeting_principal: Option<String>,
}

impl Entity for FestivalContent {
    const TYPE: EntityType = EntityType::Festival;

    fn name(&self) -> String {
        self.name.clone()
    }

    async fn load(change: &mut Change<'_>, id: Uuid) -> Result<Option<(u64, Self)>, AppError> {
        if id != change.festival_id {
            return Ok(None);
        }
        let festival = Festival::get_by_id(&mut change.tx, id).await?;
        Ok(Some((festival.info_version, (&festival).into())))
    }

    async fn check(&self, _: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        check_edition(self.edition)?;
        check_name("name", &self.name)?;
        if let Some(theme) = &self.theme {
            check_name("theme", theme)?;
        }
        check_text("theme_description", self.theme_description.as_deref())?;
        check_text("greeting_student", self.greeting_student.as_deref())?;
        check_text("greeting_principal", self.greeting_principal.as_deref())
    }

    /// 年度は `festival::create` で作る。
    async fn insert(&self, _: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        Err(AppError::NotFound)
    }

    async fn replace(&self, change: &mut Change<'_>, id: Uuid) -> Result<(), AppError> {
        Festival::filter_by_id(id)
            .update()
            .info_version(change.version)
            .edition(self.edition)
            .name(&self.name)
            .theme(self.theme.clone())
            .theme_description(self.theme_description.clone())
            .greeting_student(self.greeting_student.clone())
            .greeting_principal(self.greeting_principal.clone())
            .exec(&mut change.tx)
            .await?;
        Ok(())
    }

    async fn used_by(&self, _: &mut Change<'_>, _: Uuid) -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }

    /// 年度は削除できない。
    async fn remove(&self, _: &mut Change<'_>, _: Uuid) -> Result<(), AppError> {
        Err(AppError::PermissionDenied)
    }
}

pub fn check_edition(edition: i32) -> Result<(), AppError> {
    let reason = match edition {
        0 => ErrorReason::Required,
        1..=999 => return Ok(()),
        _ => ErrorReason::InvalidValue,
    };
    Err(AppError::invalid("edition", reason))
}

impl From<&Festival> for FestivalContent {
    fn from(festival: &Festival) -> Self {
        Self {
            edition: festival.edition,
            name: festival.name.clone(),
            theme: festival.theme.clone(),
            theme_description: festival.theme_description.clone(),
            greeting_student: festival.greeting_student.clone(),
            greeting_principal: festival.greeting_principal.clone(),
        }
    }
}
