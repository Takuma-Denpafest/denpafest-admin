use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{content, live::Live, parse_id, timestamp};
use crate::{
    access::Access,
    entity::NewsContent,
    error::AppError,
    model::News,
    proto::denpafest::admin::v1::{
        self as pb, CreateNewsRequest, CreateNewsResponse, DeleteNewsRequest, DeleteNewsResponse,
        GetNewsRequest, GetNewsResponse, ListNewsRequest, ListNewsResponse, NewsService,
        UpdateNewsRequest, UpdateNewsResponse, list_news_response::Item,
    },
};

pub struct NewsRpc(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl NewsService for NewsRpc {
    async fn list_news(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ListNewsRequest>,
    ) -> ServiceResult<ListNewsResponse> {
        let mut auth = self.0.list(&ctx, req.organization_id).await?;
        let own = &auth.principal.organization;
        let festival_id = own.festival_id;
        let mut query = News::filter(News::fields().organization().festival_id().eq(festival_id));
        if let Some(id) = auth.resource {
            query = query.filter(News::fields().organization_id().eq(id));
        }
        let news = query
            .include(News::fields().organization())
            .order_by(News::fields().created_at().desc())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        let live = Live::load(&mut auth.db, festival_id).await?;
        Response::ok(ListNewsResponse {
            can_create: self
                .0
                .can_on_organization(&auth.principal, "createNews", own)?,
            items: news
                .into_iter()
                .map(|news| Item {
                    id: news.id.to_string(),
                    organization_name: news.organization.into_inner().name,
                    title: news.title,
                    important: news.important,
                    missing_body: news.body.is_none(),
                    status: pb::PublishStatus::from(news.status).into(),
                    live_state: live.state("news", news.id).into(),
                    created_at: Some(timestamp(news.created_at)).into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn get_news(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, GetNewsRequest>,
    ) -> ServiceResult<GetNewsResponse> {
        let mut auth = self.0.owned::<News>(&ctx, parse_id("id", req.id)?).await?;
        let festival_id = auth.principal.organization.festival_id;
        let live = Live::load(&mut auth.db, festival_id).await?;
        let news = &auth.resource;
        let owner = news.organization.get();
        let can = |action| self.0.can_on_organization(&auth.principal, action, owner);
        Response::ok(GetNewsResponse {
            version: news.version,
            content: Some((&NewsContent::from(news)).into()).into(),
            organization_name: owner.name.clone(),
            live_state: live.state("news", news.id).into(),
            can_edit: can("editNews")?,
            can_mark_important: can("markNewsImportant")?,
            created_at: Some(timestamp(news.created_at)).into(),
            updated_at: Some(timestamp(news.updated_at)).into(),
            ..Default::default()
        })
    }

    async fn create_news(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateNewsRequest>,
    ) -> ServiceResult<CreateNewsResponse> {
        let organization_id = parse_id("organization_id", req.organization_id)?;
        let mut auth = self.0.organization(&ctx, organization_id).await?;
        let id = parse_id("id", req.id)?;
        let content = NewsContent::draft(organization_id, req.title.trim().to_owned());
        let mut change = auth.begin().await?;
        change.create(id, content).await?;
        change.commit().await?;
        Response::ok(CreateNewsResponse::default())
    }

    async fn update_news(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateNewsRequest>,
    ) -> ServiceResult<UpdateNewsResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.owned::<News>(&ctx, id).await?;
        let content = content::news(req.to_owned_message().content.into_option())?;
        let owner = auth.resource.organization.get();
        // 持ち主は変えられない。変えると、ほかの団体のお知らせを作れてしまう。
        if content.organization_id != owner.id {
            return Err(AppError::PermissionDenied.into());
        }
        let can_mark_important =
            self.0
                .can_on_organization(&auth.principal, "markNewsImportant", owner)?;
        let mut change = auth.begin().await?;
        if !can_mark_important {
            change
                .keep(id, version, &content, |news| &news.important)
                .await?;
        }
        let version = change.update(id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateNewsResponse {
            version,
            ..Default::default()
        })
    }

    async fn delete_news(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteNewsRequest>,
    ) -> ServiceResult<DeleteNewsResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.owned::<News>(&ctx, id).await?;
        let mut change = auth.begin().await?;
        change.delete::<NewsContent>(id, version).await?;
        change.commit().await?;
        Response::ok(DeleteNewsResponse::default())
    }
}
