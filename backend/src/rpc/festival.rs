use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{content, parse_id};
use crate::{
    access::Access,
    entity::{FestivalContent, check_edition, check_name},
    error::AppError,
    festival,
    proto::denpafest::admin::v1::{
        CreateFestivalRequest, CreateFestivalResponse, ErrorReason, FestivalService,
        GetFestivalRequest, GetFestivalResponse, PublishFestivalRequest, PublishFestivalResponse,
        UpdateFestivalRequest, UpdateFestivalResponse,
    },
};

pub struct Festivals(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl FestivalService for Festivals {
    async fn get_festival(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, GetFestivalRequest>,
    ) -> ServiceResult<GetFestivalResponse> {
        let principal = self.0.festival(&ctx).await?.principal;
        let festival = principal.organization.festival.get();
        Response::ok(GetFestivalResponse {
            version: festival.info_version,
            content: Some((&FestivalContent::from(festival)).into()).into(),
            can_edit: self.0.can_on_festival(&principal, "editFestival")?,
            ..Default::default()
        })
    }

    async fn update_festival(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateFestivalRequest>,
    ) -> ServiceResult<UpdateFestivalResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let version = req.version;
        let content = content::festival(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.update(change.festival_id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateFestivalResponse::default())
    }

    async fn create_festival(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateFestivalRequest>,
    ) -> ServiceResult<CreateFestivalResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        check_name("name", req.name)?;
        check_edition(req.edition)?;
        let actor = auth.actor();
        let festival = festival::create(
            &mut auth.db,
            &auth.secret,
            parse_id("id", req.id)?,
            // 年は後の並びや既定の年度を決めるので、打ち間違いをここで止める。
            year(req.year)?,
            req.edition,
            req.name.trim(),
            &actor,
        )
        .await?;
        Response::ok(CreateFestivalResponse {
            festival: Some((&festival).into()).into(),
            ..Default::default()
        })
    }

    async fn publish_festival(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, PublishFestivalRequest>,
    ) -> ServiceResult<PublishFestivalResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let mut change = auth.begin().await?;
        let closing_year = Some(req.closing_year).filter(|year| *year != 0);
        festival::publish(&mut change, closing_year).await?;
        change.commit().await?;
        Response::ok(PublishFestivalResponse::default())
    }
}

fn year(year: i32) -> Result<i32, AppError> {
    let reason = match year {
        0 => ErrorReason::Required,
        2000..=2100 => return Ok(year),
        _ => ErrorReason::InvalidValue,
    };
    Err(AppError::invalid("year", reason))
}
