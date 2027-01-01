use buffa_types::google::protobuf::Timestamp as PbTimestamp;
use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use jiff::Timestamp;
use serde_json::Value;
use uuid::Uuid;

use super::{parse_id, timestamp};
use crate::{
    access::Access,
    change::Change,
    entity::{
        BoothContent, Entity, EventContent, FestivalDayContent, LocationContent, NewsContent,
        OrganizationContent, optional,
    },
    error::AppError,
    model::{AuditAction, AuditLog, EntityType},
    proto::denpafest::admin::v1::{
        self as pb, AuditService, GetAuditLogRequest, GetAuditLogResponse, ListAuditLogsRequest,
        ListAuditLogsResponse, RestoreRequest, RestoreResponse, content::Kind,
    },
    publish::settings::SyncSettingsContent,
};

const PAGE_SIZE: usize = 50;

pub struct Audit(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl AuditService for Audit {
    async fn list_audit_logs(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ListAuditLogsRequest>,
    ) -> ServiceResult<ListAuditLogsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let req = req.to_owned_message();
        let id = |field, value: &str| {
            optional(value)
                .map(|value| parse_id(field, &value))
                .transpose()
        };

        let mut query = AuditLog::filter_by_festival_id(auth.resource);
        if let Some(id) = id("organization_id", &req.organization_id)? {
            query = query.filter(AuditLog::fields().organization_id().eq(id));
        }
        if let Some(entity_type) = req.entity_type.as_known().and_then(entity_type) {
            query = query.filter(AuditLog::fields().entity_type().eq(entity_type));
        }
        if let Some(id) = id("entity_id", &req.entity_id)? {
            query = query.filter(AuditLog::fields().entity_id().eq(id));
        }
        if let Some(from) = parse_timestamp("from", req.from.into_option())? {
            query = query.filter(AuditLog::fields().occurred_at().ge(from));
        }
        if let Some(until) = parse_timestamp("until", req.until.into_option())? {
            query = query.filter(AuditLog::fields().occurred_at().lt(until));
        }
        if let Some(last) = id("page_token", &req.page_token)? {
            query = query.filter(AuditLog::fields().id().lt(last));
        }
        // 続きがあるかを知るために、1件多く読む。
        let mut logs = query
            .order_by(AuditLog::fields().id().desc())
            .limit(PAGE_SIZE + 1)
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        let more = logs.len() > PAGE_SIZE;
        logs.truncate(PAGE_SIZE);
        Response::ok(ListAuditLogsResponse {
            next_page_token: logs
                .last()
                .filter(|_| more)
                .map(|log| log.id.to_string())
                .unwrap_or_default(),
            items: logs.iter().map(Into::into).collect(),
            ..Default::default()
        })
    }

    async fn get_audit_log(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, GetAuditLogRequest>,
    ) -> ServiceResult<GetAuditLogResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = parse_id("id", req.id)?;
        let log = AuditLog::filter_by_id(id)
            .filter(AuditLog::fields().festival_id().eq(auth.resource))
            .first()
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?
            .ok_or(AppError::NotFound)?;
        let mut change = auth.read().await?;
        let entity_id = log.entity_id;
        let (version, current) = match log.entity_type {
            EntityType::FestivalDay => {
                current::<FestivalDayContent>(&mut change, entity_id).await?
            }
            EntityType::Organization => {
                current::<OrganizationContent>(&mut change, entity_id).await?
            }
            EntityType::Location => current::<LocationContent>(&mut change, entity_id).await?,
            EntityType::Booth => current::<BoothContent>(&mut change, entity_id).await?,
            EntityType::Event => current::<EventContent>(&mut change, entity_id).await?,
            EntityType::News => current::<NewsContent>(&mut change, entity_id).await?,
            EntityType::Festival | EntityType::Sync => (0, None),
        };
        drop(change);
        let read = |json: &Option<toasty::Json<Value>>| {
            json.as_ref()
                .map(|json| read_content(log.entity_type, json.0.clone()))
                .transpose()
        };
        Response::ok(GetAuditLogResponse {
            log: Some((&log).into()).into(),
            before: read(&log.before)?.into(),
            after: read(&log.after)?.into(),
            current: current.into(),
            current_version: version,
            can_restore: log.before.is_some()
                && log.entity_type != EntityType::Sync
                && self.0.can_on_festival(&auth.principal, "restore")?,
            ..Default::default()
        })
    }

    async fn restore(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, RestoreRequest>,
    ) -> ServiceResult<RestoreResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let (log_id, version) = (
            parse_id("audit_log_id", req.audit_log_id)?,
            req.current_version,
        );
        let mut change = auth.begin().await?;
        let log = AuditLog::filter_by_id(log_id)
            .filter(AuditLog::fields().festival_id().eq(change.festival_id))
            .first()
            .exec(&mut change.tx)
            .await
            .map_err(AppError::from)?
            .ok_or(AppError::NotFound)?;
        let content = log.before.ok_or(AppError::NotFound)?.0;
        let id = log.entity_id;
        match log.entity_type {
            EntityType::FestivalDay => {
                change
                    .restore::<FestivalDayContent>(id, version, content)
                    .await
            }
            EntityType::Organization => {
                change
                    .restore::<OrganizationContent>(id, version, content)
                    .await
            }
            EntityType::Location => {
                change
                    .restore::<LocationContent>(id, version, content)
                    .await
            }
            EntityType::Booth => change.restore::<BoothContent>(id, version, content).await,
            EntityType::Event => change.restore::<EventContent>(id, version, content).await,
            EntityType::News => change.restore::<NewsContent>(id, version, content).await,
            EntityType::Festival | EntityType::Sync => Err(AppError::NotFound),
        }?;
        change.commit().await?;
        Response::ok(RestoreResponse::default())
    }
}

/// 対象の今の版番号と内容。削除済みなら0となし
async fn current<E: Entity>(
    change: &mut Change<'_>,
    id: Uuid,
) -> Result<(u64, Option<pb::Content>), AppError>
where
    Kind: for<'a> From<&'a E>,
{
    Ok(match E::load(change, id).await? {
        Some((version, content)) => (version, Some(wrap((&content).into()))),
        None => (0, None),
    })
}

fn read_content(entity_type: EntityType, json: Value) -> Result<pb::Content, AppError> {
    fn parse<E: Entity>(json: Value) -> Result<Kind, AppError>
    where
        Kind: for<'a> From<&'a E>,
    {
        let content: E = serde_json::from_value(json).map_err(anyhow::Error::from)?;
        Ok((&content).into())
    }
    let kind = match entity_type {
        EntityType::FestivalDay => parse::<FestivalDayContent>(json)?,
        EntityType::Organization => parse::<OrganizationContent>(json)?,
        EntityType::Location => parse::<LocationContent>(json)?,
        EntityType::Booth => parse::<BoothContent>(json)?,
        EntityType::Event => parse::<EventContent>(json)?,
        EntityType::News => parse::<NewsContent>(json)?,
        EntityType::Sync => {
            let settings: SyncSettingsContent =
                serde_json::from_value(json).map_err(anyhow::Error::from)?;
            Kind::Sync(Box::new((&settings).into()))
        }
        EntityType::Festival => return Err(anyhow::anyhow!("festivals have no content").into()),
    };
    Ok(wrap(kind))
}

fn wrap(kind: Kind) -> pb::Content {
    pb::Content {
        kind: Some(kind),
        ..Default::default()
    }
}

impl From<&FestivalDayContent> for Kind {
    fn from(content: &FestivalDayContent) -> Self {
        Self::FestivalDay(Box::new(content.into()))
    }
}

impl From<&OrganizationContent> for Kind {
    fn from(content: &OrganizationContent) -> Self {
        Self::Organization(Box::new(content.into()))
    }
}

impl From<&LocationContent> for Kind {
    fn from(content: &LocationContent) -> Self {
        Self::Location(Box::new(content.into()))
    }
}

impl From<&BoothContent> for Kind {
    fn from(content: &BoothContent) -> Self {
        Self::Booth(Box::new(content.into()))
    }
}

impl From<&EventContent> for Kind {
    fn from(content: &EventContent) -> Self {
        Self::Event(Box::new(content.into()))
    }
}

impl From<&NewsContent> for Kind {
    fn from(content: &NewsContent) -> Self {
        Self::News(Box::new(content.into()))
    }
}

fn parse_timestamp(
    field: &'static str,
    value: Option<PbTimestamp>,
) -> Result<Option<Timestamp>, AppError> {
    value
        .map(|value| Timestamp::new(value.seconds, value.nanos))
        .transpose()
        .map_err(|_| AppError::invalid(field, pb::ErrorReason::InvalidValue))
}

fn entity_type(value: pb::EntityType) -> Option<EntityType> {
    match value {
        pb::EntityType::Unspecified => None,
        pb::EntityType::Festival => Some(EntityType::Festival),
        pb::EntityType::FestivalDay => Some(EntityType::FestivalDay),
        pb::EntityType::Organization => Some(EntityType::Organization),
        pb::EntityType::Location => Some(EntityType::Location),
        pb::EntityType::Booth => Some(EntityType::Booth),
        pb::EntityType::Sync => Some(EntityType::Sync),
        pb::EntityType::Event => Some(EntityType::Event),
        pb::EntityType::News => Some(EntityType::News),
    }
}

impl From<&AuditLog> for pb::AuditLog {
    fn from(log: &AuditLog) -> Self {
        let action = match log.action {
            AuditAction::Create => pb::AuditAction::Create,
            AuditAction::Edit => pb::AuditAction::Update,
            AuditAction::Delete => pb::AuditAction::Delete,
            AuditAction::Restore => pb::AuditAction::Restore,
            AuditAction::Reorder => pb::AuditAction::Reorder,
            AuditAction::Login => pb::AuditAction::Login,
            AuditAction::ViewPassword => pb::AuditAction::ViewPassword,
            AuditAction::ReissuePassword => pb::AuditAction::ReissuePassword,
            AuditAction::Publish => pb::AuditAction::Publish,
            AuditAction::Close => pb::AuditAction::Close,
        };
        let entity_type = match log.entity_type {
            EntityType::Festival => pb::EntityType::Festival,
            EntityType::FestivalDay => pb::EntityType::FestivalDay,
            EntityType::Organization => pb::EntityType::Organization,
            EntityType::Location => pb::EntityType::Location,
            EntityType::Booth => pb::EntityType::Booth,
            EntityType::Sync => pb::EntityType::Sync,
            EntityType::Event => pb::EntityType::Event,
            EntityType::News => pb::EntityType::News,
        };
        Self {
            id: log.id.to_string(),
            occurred_at: Some(timestamp(log.occurred_at)).into(),
            organization_name: log.organization_name.clone().unwrap_or_default(),
            action: action.into(),
            entity_type: entity_type.into(),
            entity_id: log.entity_id.to_string(),
            entity_name: log.entity_name.clone().unwrap_or_default(),
            ..Default::default()
        }
    }
}
