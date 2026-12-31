use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use uuid::Uuid;

use super::{by_name, parse_id};
use crate::{
    access::Access,
    credential,
    error::AppError,
    model::Credential,
    proto::denpafest::admin::v1::{
        CredentialService, ListPasswordsRequest, ListPasswordsResponse, ReissuePasswordRequest,
        ReissuePasswordResponse, list_passwords_response::Item,
    },
    secret::SecretKey,
};

pub struct Credentials {
    pub access: Access,
    pub secret: SecretKey,
}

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
        let mut auth = self.access.festival(&ctx).await?;
        let ids = req
            .organization_ids
            .iter()
            .map(|id| parse_id("organization_ids", id))
            .collect::<Result<Vec<Uuid>, _>>()?;

        // 年度で絞るので、ほかの年度の団体を指定しても返さない。
        let mut query = Credential::filter(
            Credential::fields()
                .organization()
                .festival_id()
                .eq(auth.resource),
        );
        if !ids.is_empty() {
            query = query.filter(Credential::fields().organization_id().in_list(ids));
        }
        let mut credentials = query
            .include(Credential::fields().organization())
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        credentials.sort_by(by_name);
        let items = credentials
            .iter()
            .map(|credential| {
                let organization = credential.organization.get();
                Ok(Item {
                    organization_id: organization.id.to_string(),
                    organization_name: organization.name.clone(),
                    password: self
                        .secret
                        .decrypt(organization.id, &credential.password_encrypted)?,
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
            .access
            .organization(&ctx, parse_id("organization_id", req.organization_id)?)
            .await?;
        let password = credential::reissue(
            &mut auth.db,
            &self.secret,
            auth.resource.id,
            auth.principal.session_id,
        )
        .await?;
        Response::ok(ReissuePasswordResponse {
            password,
            ..Default::default()
        })
    }
}
