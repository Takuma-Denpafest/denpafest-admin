use std::collections::HashMap;

use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{content, live::Live, parse_id};
use crate::{
    access::Access,
    entity::EventContent,
    error::AppError,
    model::{Event, Location},
    proto::denpafest::admin::v1::{
        self as pb, CreateEventRequest, CreateEventResponse, DeleteEventRequest,
        DeleteEventResponse, EventService, GetEventRequest, GetEventResponse, ListEventsRequest,
        ListEventsResponse, UpdateEventRequest, UpdateEventResponse, list_events_response::Item,
    },
};

pub struct Events(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl EventService for Events {
    async fn list_events(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ListEventsRequest>,
    ) -> ServiceResult<ListEventsResponse> {
        let mut auth = self.0.list(&ctx, req.organization_id).await?;
        let own = &auth.principal.organization;
        let festival_id = own.festival_id;
        let locations: HashMap<_, _> = Location::filter_by_festival_id(festival_id)
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?
            .into_iter()
            .map(|location| (location.id, location.name))
            .collect();
        let mut query = Event::filter(Event::fields().organization().festival_id().eq(festival_id));
        if let Some(id) = auth.resource {
            query = query.filter(Event::fields().organization_id().eq(id));
        }
        let mut events = query
            .include(Event::fields().organization())
            .include(Event::fields().sessions().festival_day())
            .include(Event::fields().images())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        Event::sort(&mut events);
        let live = Live::load(&mut auth.db, festival_id).await?;
        Response::ok(ListEventsResponse {
            can_create: self
                .0
                .can_on_organization(&auth.principal, "createEvent", own)?,
            items: events
                .into_iter()
                .map(|event| Item {
                    id: event.id.to_string(),
                    sessions: pb::EventContent::from(&EventContent::from(&event)).sessions,
                    organization_name: event.organization.into_inner().name,
                    location_name: event
                        .location_id
                        .and_then(|id| locations.get(&id).cloned())
                        .unwrap_or_default(),
                    title: event.title,
                    status: pb::PublishStatus::from(event.status).into(),
                    live_state: live.state("events", event.id).into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn get_event(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, GetEventRequest>,
    ) -> ServiceResult<GetEventResponse> {
        let mut auth = self.0.owned::<Event>(&ctx, parse_id("id", req.id)?).await?;
        let festival_id = auth.principal.organization.festival_id;
        let live = Live::load(&mut auth.db, festival_id).await?;
        let owner = auth.resource.organization.get();
        let can = |action| self.0.can_on_organization(&auth.principal, action, owner);
        Response::ok(GetEventResponse {
            version: auth.resource.version,
            content: Some((&EventContent::from(&auth.resource)).into()).into(),
            organization_name: owner.name.clone(),
            live_state: live.state("events", auth.resource.id).into(),
            can_edit: can("editEvent")?,
            can_assign_location: can("assignLocation")?,
            ..Default::default()
        })
    }

    async fn create_event(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateEventRequest>,
    ) -> ServiceResult<CreateEventResponse> {
        let organization_id = parse_id("organization_id", req.organization_id)?;
        let mut auth = self.0.organization(&ctx, organization_id).await?;
        let id = parse_id("id", req.id)?;
        let content = EventContent::draft(organization_id, req.title.trim().to_owned());
        let mut change = auth.begin().await?;
        change.create(id, content).await?;
        change.commit().await?;
        Response::ok(CreateEventResponse::default())
    }

    async fn update_event(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateEventRequest>,
    ) -> ServiceResult<UpdateEventResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.owned::<Event>(&ctx, id).await?;
        let content = content::event(req.to_owned_message().content.into_option())?;
        let owner = auth.resource.organization.get();
        // 持ち主は変えられない。変えると、ほかの団体の企画を作れてしまう。
        if content.organization_id != owner.id {
            return Err(AppError::PermissionDenied.into());
        }
        let can_assign_location =
            self.0
                .can_on_organization(&auth.principal, "assignLocation", owner)?;
        let mut change = auth.begin().await?;
        if !can_assign_location {
            change
                .keep(id, version, &content, |event| &event.location_id)
                .await?;
        }
        let version = change.update(id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateEventResponse {
            version,
            ..Default::default()
        })
    }

    async fn delete_event(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteEventRequest>,
    ) -> ServiceResult<DeleteEventResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.owned::<Event>(&ctx, id).await?;
        let mut change = auth.begin().await?;
        change.delete::<EventContent>(id, version).await?;
        change.commit().await?;
        Response::ok(DeleteEventResponse::default())
    }
}
