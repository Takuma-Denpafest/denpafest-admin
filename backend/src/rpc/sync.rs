use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{parse_id, timestamp};
use crate::{
    access::Access,
    bucket::Bucket,
    entity::optional,
    error::AppError,
    model::{Publication, PublicationStatus, PublishFailure, SyncSettings},
    proto::denpafest::admin::v1::{
        self as pb, ErrorInfo, ErrorReason, GetSyncStatusRequest, GetSyncStatusResponse,
        ListPublicationsRequest, ListPublicationsResponse, PublishNowRequest, PublishNowResponse,
        SyncService, UpdateSyncDestinationRequest, UpdateSyncDestinationResponse,
        UpdateSyncIntervalRequest, UpdateSyncIntervalResponse, pending_change::Kind,
        publication::Status,
    },
    publish::{
        Plan, Publisher,
        destination::{Destination, check_bucket, parse_endpoint},
        documents::{ChangeKind, Difference, differences},
        latest,
        settings::{self, SyncSettingsContent},
    },
};

const PAGE_SIZE: usize = 20;
/// 1日
const MAX_INTERVAL_MINUTES: i32 = 24 * 60;
const MAX_KEY_CHARS: usize = 200;

pub struct Sync {
    pub access: Access,
    pub publisher: Publisher,
}

impl Sync {
    /// 入力された同期先に、変えない鍵を補う。
    fn destination(
        &self,
        request: &UpdateSyncDestinationRequest,
        settings: &SyncSettings,
    ) -> Result<Destination, AppError> {
        let endpoint = parse_endpoint(&request.endpoint)?;
        let bucket = request.bucket.trim().to_owned();
        check_bucket(&bucket)?;
        let current = Destination::load(settings, self.access.secret())?;
        let keys = [&request.access_key_id, &request.secret_access_key].map(|key| optional(key));
        let (access_key_id, secret_access_key) = match (keys, current) {
            ([None, None], Some(Destination(current))) => {
                (current.access_key_id, current.secret_access_key)
            }
            ([Some(id), Some(secret)], _) => (id, secret),
            ([None, _], _) => {
                return Err(AppError::invalid("access_key_id", ErrorReason::Required));
            }
            ([_, None], _) => {
                return Err(AppError::invalid(
                    "secret_access_key",
                    ErrorReason::Required,
                ));
            }
        };
        for (field, key) in [
            ("access_key_id", &access_key_id),
            ("secret_access_key", &secret_access_key),
        ] {
            // HTTPのヘッダーに入れられない文字は、接続を試す前に止める。
            if key.len() > MAX_KEY_CHARS || !key.bytes().all(|byte| byte.is_ascii_graphic()) {
                return Err(AppError::invalid(field, ErrorReason::InvalidValue));
            }
        }
        Ok(Destination(Bucket {
            endpoint,
            name: bucket,
            access_key_id,
            secret_access_key,
        }))
    }
}

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl SyncService for Sync {
    async fn get_sync_status(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, GetSyncStatusRequest>,
    ) -> ServiceResult<GetSyncStatusResponse> {
        let mut auth = self.access.festival(&ctx).await?;
        let db = &mut auth.db;
        let settings = settings::load(db).await?;
        let response = GetSyncStatusResponse {
            settings: Some((&SyncSettingsContent::from(&settings)).into()).into(),
            settings_version: settings.version,
            next_run_at: self.publisher.next_run_at().map(timestamp).into(),
            ..Default::default()
        };
        let Some(plan) = Plan::load(db).await? else {
            return Response::ok(GetSyncStatusResponse {
                latest: latest(db).await?.as_ref().map(Into::into).into(),
                ..response
            });
        };
        let published = plan.last_success.as_ref().map(|last| &last.documents.0);
        Response::ok(GetSyncStatusResponse {
            festival: Some((&plan.snapshot.festival).into()).into(),
            changes: differences(published, &plan.documents)
                .into_iter()
                .map(Into::into)
                .collect(),
            last_success: plan.last_success.as_ref().map(Into::into).into(),
            latest: plan.latest.as_ref().map(Into::into).into(),
            needs_publish: plan.needs_publish,
            ..response
        })
    }

    async fn list_publications(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ListPublicationsRequest>,
    ) -> ServiceResult<ListPublicationsResponse> {
        let mut auth = self.access.festival(&ctx).await?;
        let mut query = Publication::all();
        if !req.page_token.is_empty() {
            let last = parse_id("page_token", req.page_token)?;
            query = query.filter(Publication::fields().id().lt(last));
        }
        // 続きがあるかを知るために、1件多く読む。
        let mut items = query
            .order_by(Publication::fields().id().desc())
            .limit(PAGE_SIZE + 1)
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        let more = items.len() > PAGE_SIZE;
        items.truncate(PAGE_SIZE);
        Response::ok(ListPublicationsResponse {
            next_page_token: items
                .last()
                .filter(|_| more)
                .map(|item| item.id.to_string())
                .unwrap_or_default(),
            items: items.iter().map(Into::into).collect(),
            ..Default::default()
        })
    }

    async fn publish_now(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, PublishNowRequest>,
    ) -> ServiceResult<PublishNowResponse> {
        let auth = self.access.festival(&ctx).await?;
        let publication = self.publisher.publish(Some(auth.actor())).await?;
        Response::ok(PublishNowResponse {
            publication: publication.as_ref().map(Into::into).into(),
            ..Default::default()
        })
    }

    async fn update_sync_interval(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateSyncIntervalRequest>,
    ) -> ServiceResult<UpdateSyncIntervalResponse> {
        let mut auth = self.access.festival(&ctx).await?;
        let minutes = req.interval_minutes;
        if !(1..=MAX_INTERVAL_MINUTES).contains(&minutes) {
            return Err(AppError::invalid("interval_minutes", ErrorReason::InvalidValue).into());
        }
        let actor = auth.actor();
        let by = (&actor, auth.resource);
        settings::set_interval(&mut auth.db, req.version, minutes * 60, by).await?;
        self.publisher.interval_changed();
        Response::ok(UpdateSyncIntervalResponse::default())
    }

    async fn update_sync_destination(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateSyncDestinationRequest>,
    ) -> ServiceResult<UpdateSyncDestinationResponse> {
        let mut auth = self.access.festival(&ctx).await?;
        let request = req.to_owned_message();
        let settings = settings::load(&mut auth.db).await?;
        if settings.version != request.version {
            return Err(AppError::Conflict.into());
        }
        let destination = self.destination(&request, &settings)?;
        if let Err(failure) = destination.check().await {
            let field = match failure {
                PublishFailure::BucketNotFound => "bucket",
                PublishFailure::DestinationDenied => "secret_access_key",
                _ => "endpoint",
            };
            return Err(AppError::invalid(field, failure.into()).into());
        }
        let actor = auth.actor();
        settings::set_destination(
            &mut auth.db,
            self.access.secret(),
            request.version,
            &destination,
            (&actor, auth.resource),
        )
        .await?;
        Response::ok(UpdateSyncDestinationResponse::default())
    }
}

impl From<PublishFailure> for ErrorReason {
    fn from(failure: PublishFailure) -> Self {
        match failure {
            PublishFailure::NoFestivalDays => Self::NoFestivalDays,
            PublishFailure::InvalidDocument => Self::InvalidDocument,
            PublishFailure::DestinationFailed => Self::DestinationFailed,
            PublishFailure::DestinationDenied => Self::DestinationDenied,
            PublishFailure::BucketNotFound => Self::BucketNotFound,
            PublishFailure::Interrupted => Self::Interrupted,
            PublishFailure::ImageUnavailable => Self::ImageStorageFailed,
        }
    }
}

impl From<&SyncSettingsContent> for pb::SyncSettings {
    fn from(settings: &SyncSettingsContent) -> Self {
        Self {
            interval_minutes: settings.interval_seconds / 60,
            endpoint: settings.endpoint.clone().unwrap_or_default(),
            bucket: settings.bucket.clone().unwrap_or_default(),
            ..Default::default()
        }
    }
}

impl From<&Publication> for pb::Publication {
    fn from(publication: &Publication) -> Self {
        let status = match publication.status {
            PublicationStatus::Running => Status::Running,
            PublicationStatus::Succeeded => Status::Succeeded,
            PublicationStatus::Failed => Status::Failed,
        };
        Self {
            id: publication.id.to_string(),
            status: status.into(),
            started_at: Some(timestamp(publication.started_at)).into(),
            finished_at: publication.finished_at.map(timestamp).into(),
            organization_name: publication.organization_name.clone().unwrap_or_default(),
            endpoint: publication.endpoint.clone(),
            bucket: publication.bucket.clone(),
            failure: publication
                .failure
                .map(|failure| ErrorInfo {
                    reason: ErrorReason::from(failure).into(),
                    related: publication.failure_detail.iter().cloned().collect(),
                    ..Default::default()
                })
                .into(),
            ..Default::default()
        }
    }
}

impl From<Difference> for pb::PendingChange {
    fn from(difference: Difference) -> Self {
        let document = match difference.document {
            "festival" => pb::Document::Festival,
            "locations" => pb::Document::Locations,
            "booths" => pb::Document::Booths,
            "events" => pb::Document::Events,
            "karaoke" => pb::Document::Karaoke,
            "bus" => pb::Document::Bus,
            "news" => pb::Document::News,
            "sponsors" => pb::Document::Sponsors,
            _ => pb::Document::Unspecified,
        };
        let kind = match difference.kind {
            ChangeKind::Added => Kind::Added,
            ChangeKind::Changed => Kind::Changed,
            ChangeKind::Removed => Kind::Removed,
            ChangeKind::Reordered => Kind::Reordered,
        };
        Self {
            document: document.into(),
            kind: kind.into(),
            names: difference.names,
            ..Default::default()
        }
    }
}
