use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{content, parse_id, timestamp};
use crate::{
    access::Access,
    credential,
    entity::OrganizationContent,
    error::AppError,
    model::{Booth, Organization, OrganizationType},
    proto::denpafest::admin::v1::{
        CreateOrganizationRequest, CreateOrganizationResponse, DeleteOrganizationRequest,
        DeleteOrganizationResponse, GetOrganizationRequest, GetOrganizationResponse,
        ListOrganizationsRequest, ListOrganizationsResponse, OrganizationBooth,
        OrganizationService, PublishStatus, UpdateOrganizationRequest, UpdateOrganizationResponse,
        list_organizations_response::Item,
    },
};

pub struct Organizations(pub Access);

fn summary(booth: &Booth) -> OrganizationBooth {
    OrganizationBooth {
        id: booth.id.to_string(),
        name: booth.name.clone(),
        status: PublishStatus::from(booth.status).into(),
        ..Default::default()
    }
}

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl OrganizationService for Organizations {
    async fn list_organizations(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, ListOrganizationsRequest>,
    ) -> ServiceResult<ListOrganizationsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let mut organizations = Organization::filter_by_festival_id(auth.resource)
            .include(Organization::fields().credential())
            .include(Organization::fields().booth())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        organizations.sort_by(|a, b| a.name.cmp(&b.name));
        Response::ok(ListOrganizationsResponse {
            items: organizations
                .iter()
                .map(|organization| Item {
                    organization: Some(organization.into()).into(),
                    password_issued_at: Some(timestamp(organization.credential.get().issued_at))
                        .into(),
                    booth: organization.booth.get().as_ref().map(summary).into(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
    }

    async fn get_organization(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, GetOrganizationRequest>,
    ) -> ServiceResult<GetOrganizationResponse> {
        let mut auth = self.0.organization(&ctx, parse_id("id", req.id)?).await?;
        let booth = Booth::filter_by_organization_id(auth.resource.id)
            .first()
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        let organization = &auth.resource;
        // 実行委員会は年度と一緒に作るもので、種類の変更も削除もできない。
        let fixed = organization.org_type == OrganizationType::Admin;
        let can = |action| {
            self.0
                .can_on_organization(&auth.principal, action, organization)
        };
        Response::ok(GetOrganizationResponse {
            version: organization.version,
            content: Some((&OrganizationContent::from(organization)).into()).into(),
            can_edit: can("editOrganization")?,
            can_change_type: !fixed && can("changeOrganizationType")?,
            can_delete: !fixed && can("deleteOrganization")?,
            can_create_booth: booth.is_none()
                && organization.org_type != OrganizationType::NoBooth
                && can("createBooth")?,
            booth: booth.as_ref().map(summary).into(),
            ..Default::default()
        })
    }

    async fn create_organization(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateOrganizationRequest>,
    ) -> ServiceResult<CreateOrganizationResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let id = parse_id("id", req.id)?;
        let content = OrganizationContent {
            name: req.name.trim().to_owned(),
            org_type: content::organization_type(req.r#type.as_known())?,
        };
        let mut change = auth.begin().await?;
        change.create(id, content).await?;
        change.commit().await?;
        let organization = Organization::filter_by_id(id)
            .first()
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?
            .ok_or(AppError::NotFound)?;
        let password =
            credential::password(&mut auth.db, &auth.secret, organization.credential_id).await?;
        Response::ok(CreateOrganizationResponse {
            organization: Some((&organization).into()).into(),
            password,
            ..Default::default()
        })
    }

    async fn update_organization(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, UpdateOrganizationRequest>,
    ) -> ServiceResult<UpdateOrganizationResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.organization(&ctx, id).await?;
        let content = content::organization(req.to_owned_message().content.into_option())?;
        if content.org_type != auth.resource.org_type
            && !self.0.can_on_organization(
                &auth.principal,
                "changeOrganizationType",
                &auth.resource,
            )?
        {
            return Err(AppError::PermissionDenied.into());
        }
        let mut change = auth.begin().await?;
        change.update(id, version, content).await?;
        change.commit().await?;
        Response::ok(UpdateOrganizationResponse::default())
    }

    async fn delete_organization(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, DeleteOrganizationRequest>,
    ) -> ServiceResult<DeleteOrganizationResponse> {
        let (id, version) = (parse_id("id", req.id)?, req.version);
        let mut auth = self.0.organization(&ctx, id).await?;
        let mut change = auth.begin().await?;
        change.delete::<OrganizationContent>(id, version).await?;
        change.commit().await?;
        Response::ok(DeleteOrganizationResponse::default())
    }
}
