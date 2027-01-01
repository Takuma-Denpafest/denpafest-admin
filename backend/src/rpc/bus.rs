use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{content, live::Live};
use crate::{
    access::Access,
    entity::{BusContent, Entity},
    proto::denpafest::admin::v1::{
        BusService, CreateBusRequest, CreateBusResponse, DeleteBusRequest, DeleteBusResponse,
        GetBusRequest, GetBusResponse, UpdateBusRequest, UpdateBusResponse,
    },
};

pub struct BusRpc(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl BusService for BusRpc {
    async fn get_bus(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, GetBusRequest>,
    ) -> ServiceResult<GetBusResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = auth.resource;
        let can_edit = self.0.can_on_festival(&auth.principal, "editBus")?;
        let live = Live::load(&mut auth.db, id).await?;
        let mut change = auth.read().await?;
        let (version, content) = BusContent::load(&mut change, id).await?.unzip();
        Response::ok(GetBusResponse {
            version: version.unwrap_or_default(),
            content: content.as_ref().map(Into::into).into(),
            live_state: live.only("bus").into(),
            can_edit,
            ..Default::default()
        })
    }

    async fn create_bus(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateBusRequest>,
    ) -> ServiceResult<CreateBusResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let content = content::bus(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.create_only(content).await?;
        change.commit().await?;
        Response::ok(CreateBusResponse::default())
    }

    async fn update_bus(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateBusRequest>,
    ) -> ServiceResult<UpdateBusResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let version = req.version;
        let content = content::bus(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.update(change.festival_id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateBusResponse::default())
    }

    async fn delete_bus(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteBusRequest>,
    ) -> ServiceResult<DeleteBusResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let version = req.version;
        let mut change = auth.begin().await?;
        change
            .delete::<BusContent>(change.festival_id, version)
            .await?;
        change.commit().await?;
        Response::ok(DeleteBusResponse::default())
    }
}
