use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use uuid::Uuid;

use super::{check_order, content, parse_id};
use crate::{
    access::Access,
    change::Record,
    entity::LocationContent,
    error::AppError,
    model::{AuditAction, EntityType, Location},
    proto::denpafest::admin::v1::{
        CreateLocationRequest, CreateLocationResponse, DeleteLocationRequest,
        DeleteLocationResponse, ListLocationsRequest, ListLocationsResponse, LocationService,
        ReorderLocationsRequest, ReorderLocationsResponse, UpdateLocationRequest,
        UpdateLocationResponse, list_locations_response::Item,
    },
};

pub struct Locations(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl LocationService for Locations {
    async fn list_locations(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, ListLocationsRequest>,
    ) -> ServiceResult<ListLocationsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let locations = Location::filter_by_festival_id(auth.resource)
            .order_by(Location::fields().position().asc())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        Response::ok(ListLocationsResponse {
            items: locations
                .iter()
                .map(|location| Item {
                    id: location.id.to_string(),
                    version: location.version,
                    content: Some((&LocationContent::from(location)).into()).into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn create_location(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateLocationRequest>,
    ) -> ServiceResult<CreateLocationResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = parse_id("id", req.id)?;
        let content = content::location(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.create(id, content).await?;
        change.commit().await?;
        Response::ok(CreateLocationResponse::default())
    }

    async fn update_location(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateLocationRequest>,
    ) -> ServiceResult<UpdateLocationResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let content = content::location(req.to_owned_message().content.into_option())?;
        let mut change = auth.begin().await?;
        change.update(id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateLocationResponse::default())
    }

    async fn delete_location(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteLocationRequest>,
    ) -> ServiceResult<DeleteLocationResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut change = auth.begin().await?;
        change.delete::<LocationContent>(id, version).await?;
        change.commit().await?;
        Response::ok(DeleteLocationResponse::default())
    }

    async fn reorder_locations(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ReorderLocationsRequest>,
    ) -> ServiceResult<ReorderLocationsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let ids = req
            .ids
            .iter()
            .map(|id| parse_id("ids", id))
            .collect::<Result<Vec<Uuid>, _>>()?;
        let mut change = auth.begin().await?;
        let locations = Location::filter_by_festival_id(change.festival_id)
            .exec(&mut change.tx)
            .await
            .map_err(AppError::from)?;
        check_order(&ids, locations.iter().map(|location| location.id))?;
        for (position, id) in (0..).zip(&ids) {
            // 内容の編集とぶつからないように、版番号は変えない。
            Location::filter_by_id(id)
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
                EntityType::Location,
                festival_id,
                "",
            ))
            .await?;
        change.commit().await?;
        Response::ok(ReorderLocationsResponse::default())
    }
}
