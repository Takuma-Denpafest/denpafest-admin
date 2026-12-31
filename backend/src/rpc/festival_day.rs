use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{content, parse_id};
use crate::{
    access::Access,
    entity::FestivalDayContent,
    error::AppError,
    model::FestivalDay,
    proto::denpafest::admin::v1::{
        CreateFestivalDayRequest, CreateFestivalDayResponse, DeleteFestivalDayRequest,
        DeleteFestivalDayResponse, FestivalDayService, ListFestivalDaysRequest,
        ListFestivalDaysResponse, list_festival_days_response::Item,
    },
};

pub struct FestivalDays(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl FestivalDayService for FestivalDays {
    async fn list_festival_days(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, ListFestivalDaysRequest>,
    ) -> ServiceResult<ListFestivalDaysResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let days = FestivalDay::filter_by_festival_id(auth.resource)
            .order_by(FestivalDay::fields().date().asc())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        Response::ok(ListFestivalDaysResponse {
            items: days
                .iter()
                .map(|day| Item {
                    id: day.id.to_string(),
                    version: day.version,
                    content: Some((&FestivalDayContent::from(day)).into()).into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn create_festival_day(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateFestivalDayRequest>,
    ) -> ServiceResult<CreateFestivalDayResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = parse_id("id", req.id)?;
        let content = content::festival_day(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.create(id, content).await?;
        change.commit().await?;
        Response::ok(CreateFestivalDayResponse::default())
    }

    async fn delete_festival_day(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteFestivalDayRequest>,
    ) -> ServiceResult<DeleteFestivalDayResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut change = auth.begin().await?;
        change.delete::<FestivalDayContent>(id, version).await?;
        change.commit().await?;
        Response::ok(DeleteFestivalDayResponse::default())
    }
}
