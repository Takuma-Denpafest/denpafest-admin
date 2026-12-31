use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};

use super::{by_name, parse_id};
use crate::{
    access::Access,
    credential,
    error::AppError,
    model::{Credential, Organization, OrganizationType},
    proto::denpafest::admin::v1::{
        self as pb, CreateOrganizationRequest, CreateOrganizationResponse, ErrorReason,
        GetOrganizationRequest, GetOrganizationResponse, ListOrganizationsRequest,
        ListOrganizationsResponse, OrganizationService, list_organizations_response::Item,
    },
    secret::SecretKey,
};

const MAX_NAME_CHARS: usize = 100;

pub struct Organizations {
    pub access: Access,
    pub secret: SecretKey,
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
        let mut auth = self.access.festival(&ctx).await?;
        let mut credentials = Credential::filter(
            Credential::fields()
                .organization()
                .festival_id()
                .eq(auth.resource),
        )
        .include(Credential::fields().organization())
        .exec(&mut auth.db)
        .await
        .map_err(AppError::from)?;
        credentials.sort_by(by_name);
        Response::ok(ListOrganizationsResponse {
            items: credentials
                .iter()
                .map(|credential| Item {
                    organization: Some(credential.organization.get().into()).into(),
                    password_issued_at: Some(timestamp(credential.issued_at)).into(),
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
        let auth = self
            .access
            .organization(&ctx, parse_id("id", req.id)?)
            .await?;
        Response::ok(GetOrganizationResponse {
            organization: Some((&auth.resource).into()).into(),
            ..Default::default()
        })
    }

    async fn create_organization(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, CreateOrganizationRequest>,
    ) -> ServiceResult<CreateOrganizationResponse> {
        let mut auth = self.access.festival(&ctx).await?;
        let id = parse_id("id", req.id)?;
        let name = validate_name(req.name)?;
        let org_type = validate_type(req.r#type.as_known())?;

        let existing = Organization::filter_by_id(id)
            .first()
            .exec(&mut auth.db)
            .await
            .map_err(AppError::from)?;
        let (organization, password) = match existing {
            // 応答が届かずに送り直した場合。登録済みの内容を返す。
            Some(existing)
                if existing.festival_id == auth.resource
                    && existing.name == name
                    && existing.org_type == org_type =>
            {
                let password = credential::password(&mut auth.db, &self.secret, id).await?;
                (existing, password)
            }
            Some(_) => {
                return Err(AppError::InvalidInput {
                    field: "id",
                    reason: ErrorReason::InvalidValue,
                }
                .into());
            }
            None => {
                credential::create_organization(
                    &mut auth.db,
                    &self.secret,
                    id,
                    auth.resource,
                    name,
                    org_type,
                )
                .await?
            }
        };
        Response::ok(CreateOrganizationResponse {
            organization: Some((&organization).into()).into(),
            password,
            ..Default::default()
        })
    }
}

fn validate_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    let reason = if name.is_empty() {
        ErrorReason::Required
    } else if name.chars().count() > MAX_NAME_CHARS {
        ErrorReason::TooLong
    } else if name.chars().any(char::is_control) {
        ErrorReason::InvalidValue
    } else {
        return Ok(name);
    };
    Err(AppError::InvalidInput {
        field: "name",
        reason,
    })
}

/// 実行委員の団体は年度に1つで、コマンドで作る。画面からは増やせない。
fn validate_type(value: Option<pb::OrganizationType>) -> Result<OrganizationType, AppError> {
    let reason = match value {
        Some(pb::OrganizationType::Commercial) => return Ok(OrganizationType::Commercial),
        Some(pb::OrganizationType::NonCommercial) => return Ok(OrganizationType::NonCommercial),
        Some(pb::OrganizationType::NoBooth) => return Ok(OrganizationType::NoBooth),
        Some(pb::OrganizationType::Unspecified) => ErrorReason::Required,
        Some(pb::OrganizationType::Admin) | None => ErrorReason::InvalidValue,
    };
    Err(AppError::InvalidInput {
        field: "type",
        reason,
    })
}

fn timestamp(value: jiff::Timestamp) -> buffa_types::google::protobuf::Timestamp {
    buffa_types::google::protobuf::Timestamp {
        seconds: value.as_second(),
        nanos: value.subsec_nanosecond(),
        ..Default::default()
    }
}
