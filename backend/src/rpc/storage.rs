use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use jiff::Timestamp;

use crate::{
    access::Access,
    images::ImageStore,
    proto::denpafest::admin::v1::{
        self as pb, DeleteUnusedImagesRequest, DeleteUnusedImagesResponse, GetImageUsageRequest,
        GetImageUsageResponse, StorageService,
    },
    unused_images::{self, ImageTotal, RETENTION_DAYS, Usage},
};

pub struct Storage {
    pub access: Access,
    pub images: ImageStore,
}

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl StorageService for Storage {
    async fn get_image_usage(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, GetImageUsageRequest>,
    ) -> ServiceResult<GetImageUsageResponse> {
        let mut auth = self.access.festival(&ctx).await?;
        let usage = Usage::load(&mut auth.db, Timestamp::now()).await?;
        let total = |total: ImageTotal| Some(total.into()).into();
        Response::ok(GetImageUsageResponse {
            used: total(usage.used),
            recent: total(usage.recent),
            expired: total(usage.expired),
            past_years: total(usage.past_years),
            retention_days: RETENTION_DAYS,
            ..Default::default()
        })
    }

    async fn delete_unused_images(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, DeleteUnusedImagesRequest>,
    ) -> ServiceResult<DeleteUnusedImagesResponse> {
        let auth = self.access.festival(&ctx).await?;
        let by = (auth.actor(), auth.resource);
        let (db, images) = (auth.db, self.images.clone());
        let deleted = unused_images::delete(db, images, by, Timestamp::now()).await?;
        Response::ok(DeleteUnusedImagesResponse {
            deleted: Some(deleted.into()).into(),
            ..Default::default()
        })
    }
}

impl From<ImageTotal> for pb::ImageTotal {
    fn from(total: ImageTotal) -> Self {
        Self {
            count: total.count,
            size: total.size,
            ..Default::default()
        }
    }
}
