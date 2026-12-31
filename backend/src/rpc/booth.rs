use std::collections::HashMap;

use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use uuid::Uuid;

use super::{check_order, content, live::Live, parse_id};
use crate::{
    access::{Access, Authorized},
    change::Record,
    entity::BoothContent,
    error::AppError,
    model::{AuditAction, Booth, EntityType, Location, OrganizationType},
    proto::denpafest::admin::v1::{
        self as pb, BoothService, CreateBoothRequest, CreateBoothResponse, DeleteBoothRequest,
        DeleteBoothResponse, GetBoothRequest, GetBoothResponse, ListBoothsRequest,
        ListBoothsResponse, ReorderBoothsRequest, ReorderBoothsResponse, UpdateBoothRequest,
        UpdateBoothResponse, list_booths_response::Item,
    },
};

pub struct Booths(pub Access);

impl Booths {
    async fn list<R>(
        &self,
        mut auth: Authorized<R>,
        organization_id: Option<Uuid>,
        can_create: bool,
    ) -> Result<ListBoothsResponse, AppError> {
        let festival_id = auth.principal.organization.festival_id;
        let locations: HashMap<_, _> = Location::filter_by_festival_id(festival_id)
            .exec(&mut auth.db)
            .await?
            .into_iter()
            .map(|location| (location.id, location.name))
            .collect();
        let mut query = Booth::filter(Booth::fields().organization().festival_id().eq(festival_id));
        if let Some(id) = organization_id {
            query = query.filter(Booth::fields().organization_id().eq(id));
        }
        let booths = query
            .include(Booth::fields().organization())
            .include(Booth::fields().sessions())
            .order_by(Booth::fields().position().asc())
            .exec(&mut auth.db)
            .await?;
        let live = Live::load(&mut auth.db, festival_id).await?;
        Ok(ListBoothsResponse {
            can_create,
            can_reorder: organization_id.is_none()
                && self.0.can_on_festival(&auth.principal, "reorderBooths")?,
            items: booths
                .into_iter()
                .map(|booth| Item {
                    id: booth.id.to_string(),
                    missing_sessions: booth.sessions.get().is_empty(),
                    organization_name: booth.organization.into_inner().name,
                    location_name: booth
                        .location_id
                        .and_then(|id| locations.get(&id).cloned())
                        .unwrap_or_default(),
                    name: booth.name,
                    status: pb::PublishStatus::from(booth.status).into(),
                    live_state: live.state("booths", booth.id).into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }
}

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl BoothService for Booths {
    async fn list_booths(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ListBoothsRequest>,
    ) -> ServiceResult<ListBoothsResponse> {
        let response = if req.organization_id.is_empty() {
            let auth = self.0.festival(&ctx).await?;
            let own = &auth.principal.organization;
            let can_create = self
                .0
                .can_on_organization(&auth.principal, "createBooth", own)?;
            self.list(auth, None, can_create).await?
        } else {
            let id = parse_id("organization_id", req.organization_id)?;
            let auth = self.0.organization(&ctx, id).await?;
            let can_create = auth.resource.org_type != OrganizationType::NoBooth
                && self
                    .0
                    .can_on_organization(&auth.principal, "createBooth", &auth.resource)?;
            self.list(auth, Some(id), can_create).await?
        };
        Response::ok(response)
    }

    async fn get_booth(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, GetBoothRequest>,
    ) -> ServiceResult<GetBoothResponse> {
        let mut auth = self.0.booth(&ctx, parse_id("id", req.id)?).await?;
        let festival_id = auth.principal.organization.festival_id;
        let live = Live::load(&mut auth.db, festival_id).await?;
        let owner = auth.resource.organization.get();
        let can = |action| self.0.can_on_organization(&auth.principal, action, owner);
        Response::ok(GetBoothResponse {
            version: auth.resource.version,
            content: Some((&BoothContent::from(&auth.resource)).into()).into(),
            organization_name: owner.name.clone(),
            live_state: live.state("booths", auth.resource.id).into(),
            can_edit: can("editBooth")?,
            can_assign_location: can("assignLocation")?,
            ..Default::default()
        })
    }

    async fn create_booth(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateBoothRequest>,
    ) -> ServiceResult<CreateBoothResponse> {
        let organization_id = parse_id("organization_id", req.organization_id)?;
        let mut auth = self.0.organization(&ctx, organization_id).await?;
        let id = parse_id("id", req.id)?;
        let content = BoothContent::draft(organization_id, req.name.trim().to_owned());
        let mut change = auth.begin().await?;
        change.create(id, content).await?;
        change.commit().await?;
        Response::ok(CreateBoothResponse::default())
    }

    async fn update_booth(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateBoothRequest>,
    ) -> ServiceResult<UpdateBoothResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.booth(&ctx, id).await?;
        let content = content::booth(req.to_owned_message().content.into_option())?;
        let owner = auth.resource.organization.get();
        // 持ち主は変えられない。変えると、ほかの団体の出展を作れてしまう。
        if content.organization_id != owner.id {
            return Err(AppError::PermissionDenied.into());
        }
        let can_assign_location =
            self.0
                .can_on_organization(&auth.principal, "assignLocation", owner)?;
        let mut change = auth.begin().await?;
        if !can_assign_location {
            change.keep_location(id, version, &content).await?;
        }
        let version = change.update(id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateBoothResponse {
            version,
            ..Default::default()
        })
    }

    async fn delete_booth(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteBoothRequest>,
    ) -> ServiceResult<DeleteBoothResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.booth(&ctx, id).await?;
        let mut change = auth.begin().await?;
        change.delete::<BoothContent>(id, version).await?;
        change.commit().await?;
        Response::ok(DeleteBoothResponse::default())
    }

    async fn reorder_booths(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ReorderBoothsRequest>,
    ) -> ServiceResult<ReorderBoothsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let ids = req
            .ids
            .iter()
            .map(|id| parse_id("ids", id))
            .collect::<Result<Vec<Uuid>, _>>()?;
        let mut change = auth.begin().await?;
        let festival_id = change.festival_id;
        let booths = Booth::filter(Booth::fields().organization().festival_id().eq(festival_id))
            .exec(&mut change.tx)
            .await
            .map_err(AppError::from)?;
        check_order(&ids, booths.iter().map(|booth| booth.id))?;
        for (position, id) in (0..).zip(&ids) {
            // 内容の編集とぶつからないように、版番号は変えない。
            Booth::filter_by_id(id)
                .update()
                .position(position)
                .exec(&mut change.tx)
                .await
                .map_err(AppError::from)?;
        }
        change
            .record(Record::event(
                AuditAction::Reorder,
                EntityType::Booth,
                festival_id,
                "",
            ))
            .await?;
        change.commit().await?;
        Response::ok(ReorderBoothsResponse::default())
    }
}
