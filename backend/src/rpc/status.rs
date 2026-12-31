use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use crate::{
    access::Access,
    error::AppError,
    model::{Festival, FestivalStatus},
    proto::denpafest::admin::v1::{
        GetStatusRequest, GetStatusResponse, PublishedFestival, StatusService,
    },
};

pub struct Status {
    pub access: Access,
}

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl StatusService for Status {
    async fn get_status(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, GetStatusRequest>,
    ) -> ServiceResult<GetStatusResponse> {
        let mut db = self.access.public(&ctx)?;
        let festival = Festival::filter(Festival::fields().status().eq(FestivalStatus::Published))
            .first()
            .exec(&mut db)
            .await
            .map_err(AppError::from)?;

        Response::ok(GetStatusResponse {
            server_version: env!("CARGO_PKG_VERSION").to_owned(),
            published_festival: festival
                .map(|f| PublishedFestival {
                    year: f.year,
                    name: f.name,
                    ..Default::default()
                })
                .into(),
            ..Default::default()
        })
    }
}
