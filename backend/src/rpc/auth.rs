use std::{
    net::{IpAddr, Ipv4Addr},
    time::Instant,
};

use connectrpc::{RequestContext, Response, ServiceRequest, ServiceResult};
use http::header::SET_COOKIE;
use jiff::{SignedDuration, Timestamp};
use uuid::Uuid;

use crate::{
    access::{
        Access, SESSION_COOKIE, open_organizations, request_id, select_default, session_token,
    },
    change::{Actor, Record, record},
    error::AppError,
    http::ClientIp,
    login_limiter::LoginLimiter,
    model::{AuditAction, Credential, EntityType, LoginSession},
    proto::denpafest::admin::v1::{
        AuthService, GetSessionRequest, GetSessionResponse, LoginRequest, LoginResponse,
        LogoutRequest, LogoutResponse,
    },
    secret::{generate_session_token, hash_session_token},
};

/// ログインが切れるまでの時間
const SESSION_LIFETIME: SignedDuration = SignedDuration::from_hours(24 * 7);

pub struct Auth {
    access: Access,
    limiter: LoginLimiter,
}

impl Auth {
    pub fn new(access: Access) -> Self {
        Self {
            access,
            limiter: LoginLimiter::default(),
        }
    }

    /// ログインし、Cookieに入れる値を返す。
    async fn log_in(&self, ctx: &RequestContext, password: &str) -> Result<String, AppError> {
        let mut db = self.access.public(ctx)?;
        let db = &mut db;
        let ip = ctx
            .extensions()
            .get::<ClientIp>()
            .map_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED), |ip| ip.0);
        if let Some(retry_after) = self.limiter.blocked_for(ip, Instant::now()) {
            return Err(AppError::TooManyLoginAttempts { retry_after });
        }
        let credential =
            Credential::filter_by_password_hmac(self.access.secret().password_hmac(password)?)
                .first()
                .exec(db)
                .await?;
        let mut organizations = match &credential {
            Some(credential) => open_organizations(db, credential.id).await?,
            None => Vec::new(),
        };
        let (Some(credential), Some(selected)) = (credential, select_default(&organizations))
        else {
            self.limiter.record_failure(ip, Instant::now());
            return Err(AppError::InvalidPassword);
        };
        let organization = organizations.swap_remove(selected);

        let now = Timestamp::now();
        let mut tx = db.transaction().await?;
        LoginSession::filter(LoginSession::fields().expires_at().le(now))
            .delete()
            .exec(&mut tx)
            .await?;
        let (token, token_hash) = generate_session_token();
        toasty::create!(LoginSession {
            id: Uuid::now_v7(),
            credential_id: credential.id,
            password_issued_at: credential.issued_at,
            token_hash: token_hash,
            expires_at: now + SESSION_LIFETIME,
        })
        .exec(&mut tx)
        .await?;
        let (id, name) = (organization.id, organization.name);
        let login = Record::event(AuditAction::Login, EntityType::Organization, id, &name);
        let actor = Actor {
            organization: Some((id, name.clone())),
            request_id: request_id(ctx),
        };
        record(&mut tx, &actor, organization.festival_id, login).await?;
        tx.commit().await?;
        Ok(token)
    }
}

/// HTTPだけで公開するので `Secure` は付けない。
fn cookie(value: &str, max_age: i64) -> String {
    format!("{SESSION_COOKIE}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite=Strict")
}

#[expect(
    refining_impl_trait,
    reason = "生成されたtraitより具体的な型を返す。connectrpcの標準の書き方"
)]
impl AuthService for Auth {
    async fn login(
        &self,
        ctx: RequestContext,
        req: ServiceRequest<'_, LoginRequest>,
    ) -> ServiceResult<LoginResponse> {
        let token = self.log_in(&ctx, req.password).await?;
        Ok(Response::new(LoginResponse::default())
            .with_header(SET_COOKIE, cookie(&token, SESSION_LIFETIME.as_secs())))
    }

    async fn logout(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, LogoutRequest>,
    ) -> ServiceResult<LogoutResponse> {
        let mut db = self.access.public(&ctx)?;
        if let Some(token) = session_token(&ctx) {
            LoginSession::filter_by_token_hash(hash_session_token(token))
                .delete()
                .exec(&mut db)
                .await
                .map_err(AppError::from)?;
        }
        Ok(Response::new(LogoutResponse::default()).with_header(SET_COOKIE, cookie("", 0)))
    }

    async fn get_session(
        &self,
        ctx: RequestContext,
        _req: ServiceRequest<'_, GetSessionRequest>,
    ) -> ServiceResult<GetSessionResponse> {
        let principal = self.access.own_organization(&ctx).await?.principal;
        Response::ok(GetSessionResponse {
            organization: Some((&principal.organization).into()).into(),
            festival: Some(principal.organization.festival.get().into()).into(),
            festivals: principal.festivals(),
            can_manage_organizations: self
                .access
                .can_on_festival(&principal, "listOrganizations")?,
            can_create_festival: self.access.can_on_festival(&principal, "createFestival")?,
            can_edit_festival: self.access.can_on_festival(&principal, "createLocation")?,
            can_view_audit_logs: self.access.can_on_festival(&principal, "viewAuditLogs")?,
            ..Default::default()
        })
    }
}
