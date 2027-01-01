use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{content, live::Live};
use crate::{
    access::Access,
    entity::{Entity, KaraokeContent},
    proto::denpafest::admin::v1::{
        CreateKaraokeRequest, CreateKaraokeResponse, DeleteKaraokeRequest, DeleteKaraokeResponse,
        GetKaraokeRequest, GetKaraokeResponse, KaraokeService, UpdateKaraokeRequest,
        UpdateKaraokeResponse,
    },
};

pub struct KaraokeRpc(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl KaraokeService for KaraokeRpc {
    async fn get_karaoke(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, GetKaraokeRequest>,
    ) -> ServiceResult<GetKaraokeResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = auth.resource;
        let can_edit = self.0.can_on_festival(&auth.principal, "editKaraoke")?;
        let live = Live::load(&mut auth.db, id).await?;
        let mut change = auth.read().await?;
        let (version, content) = KaraokeContent::load(&mut change, id).await?.unzip();
        Response::ok(GetKaraokeResponse {
            version: version.unwrap_or_default(),
            content: content.as_ref().map(Into::into).into(),
            live_state: live.only("karaoke").into(),
            can_edit,
            ..Default::default()
        })
    }

    async fn create_karaoke(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateKaraokeRequest>,
    ) -> ServiceResult<CreateKaraokeResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let content = content::karaoke(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.create_only(content).await?;
        change.commit().await?;
        Response::ok(CreateKaraokeResponse::default())
    }

    async fn update_karaoke(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateKaraokeRequest>,
    ) -> ServiceResult<UpdateKaraokeResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let version = req.version;
        let content = content::karaoke(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.update(change.festival_id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateKaraokeResponse::default())
    }

    async fn delete_karaoke(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteKaraokeRequest>,
    ) -> ServiceResult<DeleteKaraokeResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let version = req.version;
        let mut change = auth.begin().await?;
        change
            .delete::<KaraokeContent>(change.festival_id, version)
            .await?;
        change.commit().await?;
        Response::ok(DeleteKaraokeResponse::default())
    }
}
