use buffa_types::google::protobuf::Timestamp as PbTimestamp;
use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use jiff::Timestamp;
use serde_json::Value;

use super::{parse_id, timestamp};
use crate::{
    access::{Access, Principal},
    change::Change,
    entity::{
        BoothContent, BusContent, Entity, EventContent, FestivalContent, FestivalDayContent,
        KaraokeContent, LocationContent, NewsContent, OrganizationContent, SponsorContent,
        optional,
    },
    error::AppError,
    model::{AuditAction, AuditLog, EntityType},
    proto::denpafest::admin::v1::{
        self as pb, AuditService, GetAuditLogRequest, GetAuditLogResponse, ListAuditLogsRequest,
        ListAuditLogsResponse, RestoreRequest, RestoreResponse, content::Kind,
    },
    publish::settings::SyncSettingsContent,
    unused_images::ImageTotal,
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
        let req = req.to_owned_message();
        let mut auth = self.0.list(&ctx, &req.organization_id).await?;
        let id = |field, value: &str| {
            optional(value)
                .map(|value| parse_id(field, &value))
                .transpose()
        };

        let mut query = AuditLog::filter_by_festival_id(auth.principal.organization.festival_id);
        if let Some(id) = auth.resource {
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
        let mut auth = self.0.operation(&ctx, parse_id("id", req.id)?).await?;
        let log = auth.resource.log.clone();
        let rights = Rights {
            restore: self
                .0
                .can_on_operation(&auth.principal, "restore", &auth.resource)?,
            limited: self.limited(&auth.principal, log.entity_type)?,
        };
        let mut change = auth.read().await?;
        let target = match log.entity_type {
            EntityType::FestivalDay => {
                target::<FestivalDayContent>(&mut change, &log, rights).await?
            }
            EntityType::Organization => {
                target::<OrganizationContent>(&mut change, &log, rights).await?
            }
            EntityType::Location => target::<LocationContent>(&mut change, &log, rights).await?,
            EntityType::Booth => target::<BoothContent>(&mut change, &log, rights).await?,
            EntityType::Event => target::<EventContent>(&mut change, &log, rights).await?,
            EntityType::News => target::<NewsContent>(&mut change, &log, rights).await?,
            EntityType::Festival => target::<FestivalContent>(&mut change, &log, rights).await?,
            EntityType::Sponsor => target::<SponsorContent>(&mut change, &log, rights).await?,
            EntityType::Karaoke => target::<KaraokeContent>(&mut change, &log, rights).await?,
            EntityType::Bus => target::<BusContent>(&mut change, &log, rights).await?,
            EntityType::Sync | EntityType::Image => Target::default(),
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
            current: target.current.into(),
            current_version: target.version,
            restored: target.restored.into(),
            ..Default::default()
        })
    }

    async fn restore(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, RestoreRequest>,
    ) -> ServiceResult<RestoreResponse> {
        let version = req.current_version;
        let id = parse_id("audit_log_id", req.audit_log_id)?;
        let mut auth = self.0.operation(&ctx, id).await?;
        let log = auth.resource.log.clone();
        let limited = self.limited(&auth.principal, log.entity_type)?;
        let mut change = auth.begin().await?;
        match log.entity_type {
            EntityType::FestivalDay => {
                change
                    .restore::<FestivalDayContent>(&log, version, limited)
                    .await
            }
            EntityType::Organization => {
                change
                    .restore::<OrganizationContent>(&log, version, limited)
                    .await
            }
            EntityType::Location => {
                change
                    .restore::<LocationContent>(&log, version, limited)
                    .await
            }
            EntityType::Booth => change.restore::<BoothContent>(&log, version, limited).await,
            EntityType::Event => change.restore::<EventContent>(&log, version, limited).await,
            EntityType::News => change.restore::<NewsContent>(&log, version, limited).await,
            EntityType::Festival => {
                change
                    .restore::<FestivalContent>(&log, version, limited)
                    .await
            }
            EntityType::Sponsor => {
                change
                    .restore::<SponsorContent>(&log, version, limited)
                    .await
            }
            EntityType::Karaoke => {
                change
                    .restore::<KaraokeContent>(&log, version, limited)
                    .await
            }
            EntityType::Bus => change.restore::<BusContent>(&log, version, limited).await,
            EntityType::Sync | EntityType::Image => Err(AppError::NotFound),
        }?;
        change.commit().await?;
        Response::ok(RestoreResponse::default())
    }
}

impl Audit {
    /// 編集のほかに権限が要る項目を、変えられない人か
    fn limited(&self, principal: &Principal, entity_type: EntityType) -> Result<bool, AppError> {
        let action = match entity_type {
            EntityType::Booth => "assignBoothLocation",
            EntityType::News => "markNewsImportant",
            EntityType::Organization => "changeOrganizationType",
            EntityType::Festival
            | EntityType::FestivalDay
            | EntityType::Location
            | EntityType::Event
            | EntityType::Sponsor
            | EntityType::Karaoke
            | EntityType::Bus
            | EntityType::Sync
            | EntityType::Image => return Ok(false),
        };
        // 団体が戻せるのは自分のデータだけなので、対象の持ち主は自分の団体になる。
        Ok(!self
            .0
            .can_on_organization(principal, action, &principal.organization)?)
    }
}

#[derive(Clone, Copy)]
struct Rights {
    restore: bool,
    limited: bool,
}

/// 変更された対象の、今の様子
#[derive(Default)]
struct Target {
    /// 削除済みなら0
    version: u64,
    current: Option<pb::Content>,
    restored: Option<pb::Content>,
}

async fn target<E: Entity>(
    change: &mut Change<'_>,
    log: &AuditLog,
    rights: Rights,
) -> Result<Target, AppError>
where
    Kind: for<'a> From<&'a E>,
{
    let (version, current) = E::load(change, log.entity_id).await?.unzip();
    let restored = if rights.restore {
        change
            .restorable::<E>(log, current.as_ref(), rights.limited)
            .await?
    } else {
        None
    };
    let wrap = |content: Option<E>| content.map(|content| wrap((&content).into()));
    Ok(Target {
        version: version.unwrap_or_default(),
        current: wrap(current),
        restored: wrap(restored),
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
        EntityType::Sponsor => parse::<SponsorContent>(json)?,
        EntityType::Karaoke => parse::<KaraokeContent>(json)?,
        EntityType::Bus => parse::<BusContent>(json)?,
        EntityType::Sync => {
            let settings: SyncSettingsContent =
                serde_json::from_value(json).map_err(anyhow::Error::from)?;
            Kind::Sync(Box::new((&settings).into()))
        }
        EntityType::Image => {
            let total: ImageTotal = serde_json::from_value(json).map_err(anyhow::Error::from)?;
            Kind::Images(Box::new(total.into()))
        }
        EntityType::Festival => parse::<FestivalContent>(json)?,
    };
    Ok(wrap(kind))
}

fn wrap(kind: Kind) -> pb::Content {
    pb::Content {
        kind: Some(kind),
        ..Default::default()
    }
}

impl From<&FestivalContent> for Kind {
    fn from(content: &FestivalContent) -> Self {
        Self::Festival(Box::new(content.into()))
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

impl From<&SponsorContent> for Kind {
    fn from(content: &SponsorContent) -> Self {
        Self::Sponsor(Box::new(content.into()))
    }
}

impl From<&KaraokeContent> for Kind {
    fn from(content: &KaraokeContent) -> Self {
        Self::Karaoke(Box::new(content.into()))
    }
}

impl From<&BusContent> for Kind {
    fn from(content: &BusContent) -> Self {
        Self::Bus(Box::new(content.into()))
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
        pb::EntityType::Sponsor => Some(EntityType::Sponsor),
        pb::EntityType::Karaoke => Some(EntityType::Karaoke),
        pb::EntityType::Bus => Some(EntityType::Bus),
        pb::EntityType::Image => Some(EntityType::Image),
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
            EntityType::Sponsor => pb::EntityType::Sponsor,
            EntityType::Karaoke => pb::EntityType::Karaoke,
            EntityType::Bus => pb::EntityType::Bus,
            EntityType::Image => pb::EntityType::Image,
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
