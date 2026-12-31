use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use uuid::Uuid;

use super::parse_id;
use crate::{
    access::Access,
    change::{Record, record},
    credential,
    error::AppError,
    model::{AuditAction, EntityType, Organization},
    proto::denpafest::admin::v1::{
        CredentialService, ListPasswordsRequest, ListPasswordsResponse, ReissuePasswordRequest,
        ReissuePasswordResponse, list_passwords_response::Item,
    },
};

pub struct Credentials(pub Access);

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl CredentialService for Credentials {
    async fn list_passwords(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ListPasswordsRequest>,
    ) -> ServiceResult<ListPasswordsResponse> {
        let mut auth = self.0.festival(&ctx).await?;
        let ids = req
            .organization_ids
            .iter()
            .map(|id| parse_id("organization_ids", id))
            .collect::<Result<Vec<Uuid>, _>>()?;
        let all = ids.is_empty();

        // 年度で絞るので、ほかの年度の団体を指定しても返さない。
        let mut query = Organization::filter_by_festival_id(auth.resource);
        if !all {
            query = query.filter(Organization::fields().id().in_list(ids));
        }
        let mut organizations = query
            .include(Organization::fields().credential())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        organizations.sort_by(|a, b| a.name.cmp(&b.name));

        // 記録できなければ、パスワードも返さない。
        let (actor, view) = (auth.actor(), AuditAction::ViewPassword);
        if all {
            let festival = auth.principal.organization.festival.get();
            let event = Record::event(view, EntityType::Festival, festival.id, &festival.name);
            record(&mut auth.db, &actor, auth.resource, event).await?;
        } else {
            for organization in &organizations {
                let (id, name) = (organization.id, &organization.name);
                let event = Record::event(view, EntityType::Organization, id, name);
                record(&mut auth.db, &actor, auth.resource, event).await?;
            }
        }

        let items = organizations
            .into_iter()
            .map(|organization| {
                let credential = organization.credential.get();
                Ok(Item {
                    password: auth
                        .secret
                        .decrypt(credential.id, &credential.password_encrypted)?,
                    organization_id: organization.id.to_string(),
                    organization_name: organization.name,
                    ..Default::default()
                })
            })
            .collect::<Result<_, AppError>>()?;
        Response::ok(ListPasswordsResponse {
            items,
            ..Default::default()
        })
    }

    async fn reissue_password(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, ReissuePasswordRequest>,
    ) -> ServiceResult<ReissuePasswordResponse> {
        let mut auth = self
            .0
            .organization(&ctx, parse_id("organization_id", req.organization_id)?)
            .await?;
        let (id, credential_id) = (auth.resource.id, auth.resource.credential_id);
        let name = auth.resource.name.clone();
        let session_id = auth.principal.session_id;
        let mut change = auth.begin().await?;
        let password = credential::reissue(&mut change, credential_id, session_id).await?;
        change
            .record(Record::event(
                AuditAction::ReissuePassword,
                EntityType::Organization,
                id,
                &name,
            ))
            .await?;
        change.commit().await?;
        Response::ok(ReissuePasswordResponse {
            password,
            ..Default::default()
        })
    }
}
