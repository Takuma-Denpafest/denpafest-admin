use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::parse_id;
use crate::{
    access::Access,
    entity::check_name,
    error::AppError,
    festival,
    proto::denpafest::admin::v1::{
        CreateFestivalRequest, CreateFestivalResponse, ErrorReason, FestivalService,
    },
};

pub struct Festivals(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl FestivalService for Festivals {
    async fn create_festival(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateFestivalRequest>,
    ) -> ServiceResult<CreateFestivalResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        check_name("name", req.name)?;
        let actor = auth.actor();
        let festival = festival::create(
            &mut auth.db,
            &auth.secret,
            parse_id("id", req.id)?,
            // 年は後の並びや既定の年度を決めるので、打ち間違いをここで止める。
            in_range("year", req.year, 2000, 2100)?,
            in_range("edition", req.edition, 1, 999)?,
            req.name.trim(),
            &actor,
        )
        .await?;
        Response::ok(CreateFestivalResponse {
            festival: Some((&festival).into()).into(),
            ..Default::default()
        })
    }
}

fn in_range(field: &'static str, value: i32, min: i32, max: i32) -> Result<i32, AppError> {
    let reason = if value == 0 {
        ErrorReason::Required
    } else if (min..=max).contains(&value) {
        return Ok(value);
    } else {
        ErrorReason::InvalidValue
    };
    Err(AppError::invalid(field, reason))
}
