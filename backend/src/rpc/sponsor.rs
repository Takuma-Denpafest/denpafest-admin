use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use uuid::Uuid;

use super::{check_order, content, live::Live, parse_id};
use crate::{
    access::Access,
    change::Record,
    entity::{Entity, SponsorContent},
    error::AppError,
    model::{AuditAction, EntityType, Sponsor},
    proto::denpafest::admin::v1::{
        self as pb, CreateSponsorRequest, CreateSponsorResponse, DeleteSponsorRequest,
        DeleteSponsorResponse, GetSponsorRequest, GetSponsorResponse, ListSponsorsRequest,
        ListSponsorsResponse, ReorderSponsorsRequest, ReorderSponsorsResponse, SponsorService,
        UpdateSponsorRequest, UpdateSponsorResponse, list_sponsors_response::Item,
    },
};

pub struct Sponsors(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl SponsorService for Sponsors {
    async fn list_sponsors(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, ListSponsorsRequest>,
    ) -> ServiceResult<ListSponsorsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let sponsors = Sponsor::filter_by_festival_id(auth.resource)
            .order_by(Sponsor::fields().position().asc())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        let live = Live::load(&mut auth.db, auth.resource).await?;
        Response::ok(ListSponsorsResponse {
            can_edit: self.0.can_on_festival(&auth.principal, "editSponsor")?,
            items: sponsors
                .into_iter()
                .map(|sponsor| Item {
                    id: sponsor.id.to_string(),
                    name: sponsor.name,
                    url: sponsor.url.unwrap_or_default(),
                    status: pb::PublishStatus::from(sponsor.status).into(),
                    live_state: live.state("sponsors", sponsor.id).into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn get_sponsor(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, GetSponsorRequest>,
    ) -> ServiceResult<GetSponsorResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = parse_id("id", req.id)?;
        let can_edit = self.0.can_on_festival(&auth.principal, "editSponsor")?;
        let live = Live::load(&mut auth.db, auth.resource).await?;
        let mut change = auth.read().await?;
        let (version, content) = SponsorContent::load(&mut change, id)
            .await?
            .ok_or(AppError::NotFound)?;
        Response::ok(GetSponsorResponse {
            version,
            content: Some((&content).into()).into(),
            live_state: live.state("sponsors", id).into(),
            can_edit,
            ..Default::default()
        })
    }

    async fn create_sponsor(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateSponsorRequest>,
    ) -> ServiceResult<CreateSponsorResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = parse_id("id", req.id)?;
        let content = SponsorContent::draft(req.name.trim().to_owned());
        let mut change = auth.begin().await?;
        change.create(id, content).await?;
        change.commit().await?;
        Response::ok(CreateSponsorResponse::default())
    }

    async fn update_sponsor(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateSponsorRequest>,
    ) -> ServiceResult<UpdateSponsorResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let content = content::sponsor(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.update(id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateSponsorResponse::default())
    }

    async fn delete_sponsor(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteSponsorRequest>,
    ) -> ServiceResult<DeleteSponsorResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut change = auth.begin().await?;
        change.delete::<SponsorContent>(id, version).await?;
        change.commit().await?;
        Response::ok(DeleteSponsorResponse::default())
    }

    async fn reorder_sponsors(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ReorderSponsorsRequest>,
    ) -> ServiceResult<ReorderSponsorsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let ids = req
            .ids
            .iter()
            .map(|id| parse_id("ids", id))
            .collect::<Result<Vec<Uuid>, _>>()?;
        let mut change = auth.begin().await?;
        let sponsors = Sponsor::filter_by_festival_id(change.festival_id)
            .exec(&mut change.tx)
            .await
            .map_err(AppError::from)?;
        check_order(&ids, sponsors.iter().map(|sponsor| sponsor.id))?;
        for (position, id) in (0..).zip(&ids) {
            // 内容の編集とぶつからないように、版番号は変えない。
            Sponsor::filter_by_id(id)
                .update()
                .position(position)
                .exec(&mut change.tx)
                .await
                .map_err(AppError::from)?;
        }
        let festival_id = change.festival_id;
        change
            .record(Record::event(
                AuditAction::Reorder,
                EntityType::Sponsor,
                festival_id,
                "",
            ))
            .await?;
        change.commit().await?;
        Response::ok(ReorderSponsorsResponse::default())
    }
}
