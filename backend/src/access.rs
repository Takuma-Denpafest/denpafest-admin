//! ログインの確認と権限の判定
//!
//! RPCの処理はDBを直接持たず、[`Access`] の判定を通ったときにだけ受け取る。
//! どの操作にあたるかはprotoに、だれが何をできるかはCedarのルールに書く。

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use anyhow::{Context as _, anyhow, bail};
use buffa::ExtensionSet;
use buffa_descriptor::generated::descriptor::FileDescriptorSet;
use cedar_policy::{
    Authorizer, Context, Decision, Entities, Entity, EntityId, EntityTypeName, EntityUid,
    PolicySet, Request, RestrictedExpression, Schema, ValidationMode, Validator,
};
use connectrpc::RequestContext;
use http::{HeaderValue, header::COOKIE};
use jiff::Timestamp;
use toasty::Db;
use uuid::Uuid;

use crate::{
    error::AppError,
    model::{
        AuditLog, Booth, Event, Festival, FestivalStatus, Image, LoginSession, News, Organization,
        OrganizationType,
    },
    proto::denpafest::admin::v1::{self as pb, ACCESS, access},
    secret::{SecretKey, hash_session_token},
};

pub const SESSION_COOKIE: &str = "session";
/// 操作する年度の開催年を入れるヘッダー
pub const FESTIVAL_YEAR: &str = "festival-year";
pub const UPLOAD_IMAGE: &str = "POST /api/images";
pub const VIEW_IMAGE: &str = "GET /api/images/{id}";

const DESCRIPTOR: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/descriptor.bin"));
const PACKAGE: &str = "denpafest.admin.v1";
const SCHEMA: &str = include_str!("../policy/schema.cedarschema");
const POLICY: &str = include_str!("../policy/policy.cedar");

/// RPCを呼べる条件
#[derive(Debug, Clone, PartialEq, Eq)]
enum Rule {
    Public,
    Action(EntityUid),
}

#[derive(Clone)]
pub struct Access(Arc<Inner>);

struct Inner {
    db: Db,
    secret: SecretKey,
    rules: HashMap<String, Rule>,
    policy: Policy,
}

/// ログインした人
#[derive(Debug)]
pub struct Principal {
    pub session_id: Uuid,
    /// 操作している年度の団体。年度（`festival`）も読み込み済み
    pub organization: Organization,
    /// 同じパスワードで開ける、ほかの年度の団体
    others: Vec<Organization>,
}

impl Principal {
    /// 開ける年度。新しい順
    pub fn festivals(&self) -> Vec<pb::Festival> {
        let mut festivals: Vec<_> = std::iter::once(&self.organization)
            .chain(&self.others)
            .map(|organization| organization.festival.get().into())
            .collect();
        festivals.sort_by_key(|festival: &pb::Festival| std::cmp::Reverse(festival.year));
        festivals
    }
}

/// 権限の判定を通った操作。`resource` は操作の対象。
pub struct Authorized<R> {
    pub db: Db,
    pub principal: Principal,
    pub resource: R,
    pub secret: SecretKey,
    /// 問い合わせ番号
    pub request_id: Option<String>,
}

/// 監査ログの1件
pub struct Operation {
    pub log: AuditLog,
    /// 操作した団体。コマンドでの操作か、削除済みの団体なら空
    operator: Option<Organization>,
}

/// 団体が持つデータ
pub trait Owned: Sized + Send {
    /// 年度の中から探す。持ち主の団体（年度も）と、編集する内容のすべてを読み込んで返す。
    fn find(
        db: &mut Db,
        festival_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<Self>, AppError>> + Send;

    fn owner(&self) -> &Organization;
}

impl Owned for Booth {
    async fn find(db: &mut Db, festival_id: Uuid, id: Uuid) -> Result<Option<Self>, AppError> {
        let booth = Self::filter_by_id(id)
            .filter(Self::fields().organization().festival_id().eq(festival_id))
            .include(Self::fields().organization().festival())
            .include(Self::fields().sessions().festival_day())
            .include(Self::fields().menu())
            .include(Self::fields().images())
            .first()
            .exec(db)
            .await?;
        Ok(booth)
    }

    fn owner(&self) -> &Organization {
        self.organization.get()
    }
}

impl Owned for Event {
    async fn find(db: &mut Db, festival_id: Uuid, id: Uuid) -> Result<Option<Self>, AppError> {
        let event = Self::filter_by_id(id)
            .filter(Self::fields().organization().festival_id().eq(festival_id))
            .include(Self::fields().organization().festival())
            .include(Self::fields().sessions().festival_day())
            .include(Self::fields().images())
            .first()
            .exec(db)
            .await?;
        Ok(event)
    }

    fn owner(&self) -> &Organization {
        self.organization.get()
    }
}

impl Owned for News {
    async fn find(db: &mut Db, festival_id: Uuid, id: Uuid) -> Result<Option<Self>, AppError> {
        let news = Self::filter_by_id(id)
            .filter(Self::fields().organization().festival_id().eq(festival_id))
            .include(Self::fields().organization().festival())
            .include(Self::fields().images())
            .first()
            .exec(db)
            .await?;
        Ok(news)
    }

    fn owner(&self) -> &Organization {
        self.organization.get()
    }
}

impl<R> Authorized<R> {
    fn map<T>(self, resource: impl FnOnce(R) -> T) -> Authorized<T> {
        Authorized {
            db: self.db,
            principal: self.principal,
            resource: resource(self.resource),
            secret: self.secret,
            request_id: self.request_id,
        }
    }
}

impl Access {
    /// protoとCedarのルールを読む。権限を書き忘れたRPCや誤ったルールがあれば失敗する。
    pub fn new(db: Db, secret: SecretKey) -> anyhow::Result<Self> {
        let policy = Policy::load()?;
        let rules = load_rules(DESCRIPTOR, &policy.schema)?;
        Ok(Self(Arc::new(Inner {
            db,
            secret,
            rules,
            policy,
        })))
    }

    pub fn secret(&self) -> &SecretKey {
        &self.0.secret
    }

    /// ログインなしで呼べるRPCで使う。
    pub fn public(&self, ctx: &RequestContext) -> Result<Db, AppError> {
        match self.rule(ctx)? {
            Rule::Public => Ok(self.0.db.clone()),
            Rule::Action(action) => Err(anyhow!("{action} requires authorization").into()),
        }
    }

    /// ログインした人の年度を対象とする操作
    pub async fn festival(&self, ctx: &RequestContext) -> Result<Authorized<Uuid>, AppError> {
        let action = self.action(ctx)?;
        let mut db = self.0.db.clone();
        let principal = authenticate(&mut db, ctx).await?;
        let festival = principal.organization.festival.get();
        self.0
            .policy
            .check(&principal.organization, action, &Target::Festival(festival))?;
        let id = festival.id;
        Ok(self.authorized(ctx, db, principal, id))
    }

    /// 1つの団体を対象とする操作
    pub async fn organization(
        &self,
        ctx: &RequestContext,
        id: Uuid,
    ) -> Result<Authorized<Organization>, AppError> {
        let action = self.action(ctx)?;
        let mut db = self.0.db.clone();
        let principal = authenticate(&mut db, ctx).await?;
        // 開いている年度と違う年度のデータは、取り違えを防ぐために見つからないものとして扱う。
        let resource = Organization::filter_by_id(id)
            .filter(
                Organization::fields()
                    .festival_id()
                    .eq(principal.organization.festival_id),
            )
            .include(Organization::fields().festival())
            .first()
            .exec(&mut db)
            .await?
            .ok_or(AppError::NotFound)?;
        self.0.policy.check(
            &principal.organization,
            action,
            &Target::Organization(&resource),
        )?;
        Ok(self.authorized(ctx, db, principal, resource))
    }

    /// 出展など、団体が持つデータを対象とする操作。持ち主の団体への操作として判定する。
    pub async fn owned<R: Owned>(
        &self,
        ctx: &RequestContext,
        id: Uuid,
    ) -> Result<Authorized<R>, AppError> {
        let action = self.action(ctx)?;
        let mut db = self.0.db.clone();
        let principal = authenticate(&mut db, ctx).await?;
        let festival_id = principal.organization.festival_id;
        let resource = R::find(&mut db, festival_id, id)
            .await?
            .ok_or(AppError::NotFound)?;
        self.0.policy.check(
            &principal.organization,
            action,
            &Target::Organization(resource.owner()),
        )?;
        Ok(self.authorized(ctx, db, principal, resource))
    }

    /// 団体が持つデータの一覧。`organization_id` が空なら年度全体を対象とする。
    ///
    /// 絞り込む団体を `resource` で返す。
    pub async fn list(
        &self,
        ctx: &RequestContext,
        organization_id: &str,
    ) -> Result<Authorized<Option<Uuid>>, AppError> {
        if organization_id.is_empty() {
            return Ok(self.festival(ctx).await?.map(|_| None));
        }
        let id = organization_id
            .parse()
            .map_err(|_| AppError::invalid("organization_id", pb::ErrorReason::InvalidValue))?;
        Ok(self
            .organization(ctx, id)
            .await?
            .map(|owner| Some(owner.id)))
    }

    /// 監査ログの1件を対象とする操作。その変更をした団体への操作として判定する。
    pub async fn operation(
        &self,
        ctx: &RequestContext,
        id: Uuid,
    ) -> Result<Authorized<Operation>, AppError> {
        let action = self.action(ctx)?;
        let mut db = self.0.db.clone();
        let principal = authenticate(&mut db, ctx).await?;
        let log = AuditLog::filter_by_id(id)
            .filter(
                AuditLog::fields()
                    .festival_id()
                    .eq(principal.organization.festival_id),
            )
            .first()
            .exec(&mut db)
            .await?
            .ok_or(AppError::NotFound)?;
        let operator = match log.organization_id {
            Some(id) => {
                Organization::filter_by_id(id)
                    .include(Organization::fields().festival())
                    .first()
                    .exec(&mut db)
                    .await?
            }
            None => None,
        };
        let operation = Operation { log, operator };
        self.0.policy.check(
            &principal.organization,
            action,
            &operation.target(&principal),
        )?;
        Ok(self.authorized(ctx, db, principal, operation))
    }

    /// 1枚の写真を対象とする操作。その写真を使う団体への操作として判定する。
    pub async fn image(
        &self,
        ctx: &RequestContext,
        id: Uuid,
    ) -> Result<Authorized<Organization>, AppError> {
        let mut db = self.0.db.clone();
        // ログインしていない人には、写真があるかどうかも教えない。
        authenticate(&mut db, ctx).await?;
        let image = Image::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await?
            .ok_or(AppError::NotFound)?;
        self.organization(ctx, image.organization_id).await
    }

    /// ログインした人自身の団体を対象とする操作
    pub async fn own_organization(&self, ctx: &RequestContext) -> Result<Authorized<()>, AppError> {
        let action = self.action(ctx)?;
        let mut db = self.0.db.clone();
        let principal = authenticate(&mut db, ctx).await?;
        let target = Target::Organization(&principal.organization);
        self.0
            .policy
            .check(&principal.organization, action, &target)?;
        Ok(self.authorized(ctx, db, principal, ()))
    }

    fn authorized<R>(
        &self,
        ctx: &RequestContext,
        db: Db,
        principal: Principal,
        resource: R,
    ) -> Authorized<R> {
        Authorized {
            db,
            principal,
            resource,
            secret: self.0.secret.clone(),
            request_id: request_id(ctx),
        }
    }

    /// 年度を対象とする別の操作ができるか。画面にボタンを出すかを決めるために使う。
    pub fn can_on_festival(&self, principal: &Principal, action: &str) -> Result<bool, AppError> {
        let festival = principal.organization.festival.get();
        self.can(principal, action, &Target::Festival(festival))
    }

    /// 監査ログの1件を対象とする別の操作ができるか
    pub fn can_on_operation(
        &self,
        principal: &Principal,
        action: &str,
        operation: &Operation,
    ) -> Result<bool, AppError> {
        self.can(principal, action, &operation.target(principal))
    }

    /// 団体を対象とする別の操作ができるか。項目ごとの制限にも使う。
    pub fn can_on_organization(
        &self,
        principal: &Principal,
        action: &str,
        organization: &Organization,
    ) -> Result<bool, AppError> {
        self.can(principal, action, &Target::Organization(organization))
    }

    fn can(
        &self,
        principal: &Principal,
        action: &str,
        target: &Target<'_>,
    ) -> Result<bool, AppError> {
        let action = action_uid(action)?;
        match self
            .0
            .policy
            .check(&principal.organization, &action, target)
        {
            Ok(()) => Ok(true),
            Err(AppError::PermissionDenied | AppError::FestivalLocked) => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn rule(&self, ctx: &RequestContext) -> Result<&Rule, AppError> {
        let path = ctx.path().context("request has no procedure path")?;
        Ok(self
            .0
            .rules
            .get(path)
            .with_context(|| format!("no access rule for {path}"))?)
    }

    fn action(&self, ctx: &RequestContext) -> Result<&EntityUid, AppError> {
        match self.rule(ctx)? {
            Rule::Action(action) => Ok(action),
            Rule::Public => Err(anyhow!("a public RPC asked for authorization").into()),
        }
    }
}

/// 応答とログに出しているものと同じ、問い合わせ番号
pub fn request_id(ctx: &RequestContext) -> Option<String> {
    Some(ctx.header("x-request-id")?.to_str().ok()?.to_owned())
}

/// Cookieの値。ブラウザはCookieを1つのヘッダーにまとめて送る。
pub fn session_token(ctx: &RequestContext) -> Option<&str> {
    ctx.header(COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}

async fn authenticate(db: &mut Db, ctx: &RequestContext) -> Result<Principal, AppError> {
    let token = session_token(ctx).ok_or(AppError::NotLoggedIn)?;
    let session = LoginSession::filter_by_token_hash(hash_session_token(token))
        .include(LoginSession::fields().credential())
        .first()
        .exec(db)
        .await?
        .filter(|session| session.expires_at > Timestamp::now())
        .ok_or(AppError::NotLoggedIn)?;
    if session.password_issued_at != session.credential.get().issued_at {
        return Err(AppError::NotLoggedIn);
    }
    let mut others = open_organizations(db, session.credential_id).await?;
    if others.is_empty() {
        return Err(AppError::NotLoggedIn);
    }
    let selected = select_year(&others, ctx.header(FESTIVAL_YEAR))?;
    Ok(Principal {
        session_id: session.id,
        organization: others.swap_remove(selected),
        others,
    })
}

/// パスワードで開ける団体を、年度とともに返す。
///
/// 確定した年度の団体のパスワードは使えない。実行委員は内容を見るために使える。
pub async fn open_organizations(
    db: &mut Db,
    credential_id: Uuid,
) -> Result<Vec<Organization>, AppError> {
    let mut organizations = Organization::filter_by_credential_id(credential_id)
        .include(Organization::fields().festival())
        .exec(db)
        .await?;
    organizations.retain(|organization| {
        organization.org_type == OrganizationType::Admin
            || organization.festival.get().status != FestivalStatus::Closed
    });
    Ok(organizations)
}

/// 指定された年度の位置を返す。
fn select_year(
    organizations: &[Organization],
    year: Option<&HeaderValue>,
) -> Result<usize, AppError> {
    let selected = if let Some(year) = year {
        let year: Option<i32> = year.to_str().ok().and_then(|year| year.parse().ok());
        organizations
            .iter()
            .position(|organization| Some(organization.festival.get().year) == year)
    } else {
        select_default(organizations)
    };
    selected.ok_or(AppError::NotFound)
}

/// 指定がないときの年度。公開中の年度、なければ最も新しい年度の位置を返す。
pub fn select_default(organizations: &[Organization]) -> Option<usize> {
    organizations
        .iter()
        .map(|organization| organization.festival.get())
        .enumerate()
        .max_by_key(|(_, f)| (f.status == FestivalStatus::Published, f.year))
        .map(|(index, _)| index)
}

/// 操作の対象
enum Target<'a> {
    Festival(&'a Festival),
    Organization(&'a Organization),
}

impl Operation {
    fn target<'a>(&'a self, principal: &'a Principal) -> Target<'a> {
        match &self.operator {
            Some(operator) => Target::Organization(operator),
            None => Target::Festival(principal.organization.festival.get()),
        }
    }
}

struct Policy {
    schema: Schema,
    policies: PolicySet,
}

impl Policy {
    fn load() -> anyhow::Result<Self> {
        let (schema, _) =
            Schema::from_cedarschema_str(SCHEMA).context("invalid schema.cedarschema")?;
        let policies: PolicySet = POLICY.parse().context("invalid policy.cedar")?;
        let result = Validator::new(schema.clone()).validate(&policies, ValidationMode::Strict);
        let problems: Vec<_> = result
            .validation_errors()
            .map(ToString::to_string)
            .chain(result.validation_warnings().map(ToString::to_string))
            .collect();
        if !problems.is_empty() {
            bail!(
                "policy.cedar does not match the schema: {}",
                problems.join("; ")
            );
        }
        Ok(Self { schema, policies })
    }

    fn check(
        &self,
        principal: &Organization,
        action: &EntityUid,
        target: &Target,
    ) -> Result<(), AppError> {
        let mut entities = HashMap::new();
        let principal_uid = add_organization(&mut entities, principal)?;
        let resource_uid = match target {
            Target::Festival(festival) => add_festival(&mut entities, festival)?,
            Target::Organization(organization) => add_organization(&mut entities, organization)?,
        };
        let entities = Entities::from_entities(entities.into_values(), Some(&self.schema))
            .context("failed to build Cedar entities")?;
        let request = Request::new(
            principal_uid,
            action.clone(),
            resource_uid,
            Context::empty(),
            Some(&self.schema),
        )
        .context("failed to build a Cedar request")?;

        let response = Authorizer::new().is_authorized(&request, &self.policies, &entities);
        if let Some(error) = response.diagnostics().errors().next() {
            return Err(anyhow!("failed to evaluate a Cedar policy: {error}").into());
        }
        if response.decision() == Decision::Allow {
            return Ok(());
        }
        let locked = response
            .diagnostics()
            .reason()
            .any(|id| self.policies.annotation(id, "reason") == Some("festival_locked"));
        Err(if locked {
            AppError::FestivalLocked
        } else {
            AppError::PermissionDenied
        })
    }
}

type EntityMap = HashMap<EntityUid, Entity>;

fn add_festival(entities: &mut EntityMap, festival: &Festival) -> anyhow::Result<EntityUid> {
    let uid = uid("Festival", &festival.id.to_string())?;
    let attributes = HashMap::from([(
        "locked".to_owned(),
        RestrictedExpression::new_bool(festival.status == FestivalStatus::Closed),
    )]);
    entities.insert(
        uid.clone(),
        Entity::new(uid.clone(), attributes, HashSet::new())?,
    );
    Ok(uid)
}

fn add_organization(
    entities: &mut EntityMap,
    organization: &Organization,
) -> anyhow::Result<EntityUid> {
    let uid = uid("Organization", &organization.id.to_string())?;
    let attributes = HashMap::from([
        (
            "isAdmin".to_owned(),
            RestrictedExpression::new_bool(organization.org_type == OrganizationType::Admin),
        ),
        (
            "festival".to_owned(),
            RestrictedExpression::new_entity_uid(add_festival(
                entities,
                organization.festival.get(),
            )?),
        ),
    ]);
    entities.insert(
        uid.clone(),
        Entity::new(uid.clone(), attributes, HashSet::new())?,
    );
    Ok(uid)
}

fn uid(type_name: &str, id: &str) -> anyhow::Result<EntityUid> {
    Ok(EntityUid::from_type_name_and_id(
        type_name.parse::<EntityTypeName>()?,
        EntityId::new(id),
    ))
}

/// RPCの経路ごとの条件を、protoのオプションから読む。
fn load_rules(descriptor: &[u8], schema: &Schema) -> anyhow::Result<HashMap<String, Rule>> {
    let set = <FileDescriptorSet as buffa::Message>::decode_from_slice(descriptor)
        .context("invalid proto descriptor")?;
    let actions: HashSet<_> = schema.actions().collect();
    let action = |path: &str, name: &str| {
        let action = action_uid(name)?;
        if !actions.contains(&action) {
            bail!("{path} names an unknown action: {name}");
        }
        Ok(Rule::Action(action))
    };
    // RPCではないHTTPの処理
    let mut rules = HashMap::from([
        (
            UPLOAD_IMAGE.to_owned(),
            action(UPLOAD_IMAGE, "uploadImage")?,
        ),
        (VIEW_IMAGE.to_owned(), action(VIEW_IMAGE, "viewImage")?),
    ]);
    for file in set
        .file
        .iter()
        .filter(|f| f.package.as_deref() == Some(PACKAGE))
    {
        for service in &file.service {
            for method in &service.method {
                let path = format!(
                    "/{PACKAGE}.{}/{}",
                    service.name.as_deref().unwrap_or_default(),
                    method.name.as_deref().unwrap_or_default(),
                );
                let rule = match method.options.extension(&ACCESS).and_then(|a| a.rule) {
                    Some(access::Rule::Public(true)) => Rule::Public,
                    Some(access::Rule::Action(name)) => action(&path, &name)?,
                    Some(access::Rule::Public(false)) | None => {
                        bail!("{path} has no access option in its proto definition")
                    }
                };
                rules.insert(path, rule);
            }
        }
    }
    Ok(rules)
}

fn action_uid(name: &str) -> anyhow::Result<EntityUid> {
    uid("Action", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn organization(org_type: OrganizationType, status: FestivalStatus) -> Organization {
        let festival = Festival {
            id: Uuid::from_u128(1),
            year: 2027,
            edition: 1,
            name: "テスト".to_owned(),
            theme: None,
            theme_description: None,
            greeting_student: None,
            greeting_principal: None,
            status,
            info_version: 1,
            changed_at: jiff::Timestamp::UNIX_EPOCH,
            version: 1,
        };
        Organization {
            id: Uuid::new_v4(),
            festival_id: festival.id,
            festival: festival.into(),
            credential_id: Uuid::from_u128(2),
            credential: toasty::Deferred::default(),
            booth: toasty::Deferred::default(),
            name: "テスト".to_owned(),
            org_type,
            version: 1,
        }
    }

    /// 操作ごとの結果。並びは、実行委員、自分の団体、ほかの団体
    fn decide(action: &str, status: FestivalStatus) -> [&'static str; 3] {
        let policy = Policy::load().unwrap();
        let action = action_uid(action).unwrap();
        let admin = organization(OrganizationType::Admin, status);
        let own = organization(OrganizationType::Commercial, status);
        let other = organization(OrganizationType::NoBooth, status);
        let on_festival = policy
            .schema
            .actions_for_principal_and_resource(
                &"Organization".parse().unwrap(),
                &"Festival".parse().unwrap(),
            )
            .any(|candidate| *candidate == action);
        [&admin, &own, &other].map(|principal| {
            let target = if on_festival {
                Target::Festival(own.festival.get())
            } else {
                Target::Organization(&own)
            };
            match policy.check(principal, &action, &target) {
                Ok(()) => "allow",
                Err(AppError::PermissionDenied) => "deny",
                Err(AppError::FestivalLocked) => "locked",
                Err(error) => panic!("{error:?}"),
            }
        })
    }

    #[test]
    fn policy_matches_the_design() {
        use FestivalStatus::{Closed, Preparing, Published};

        for status in [Preparing, Published] {
            for action in [
                "viewOrganization",
                "editOrganization",
                "viewBooth",
                "createBooth",
                "editBooth",
                "deleteBooth",
                "viewEvent",
                "createEvent",
                "editEvent",
                "deleteEvent",
                "viewNews",
                "createNews",
                "editNews",
                "deleteNews",
                "viewImage",
                "uploadImage",
            ] {
                assert_eq!(
                    decide(action, status),
                    ["allow", "allow", "deny"],
                    "{action}"
                );
            }
            // 自分の年度への操作なので、どの団体でも同じ結果になる。
            for action in ["listFestivalDays", "listLocations"] {
                assert_eq!(decide(action, status), ["allow"; 3], "{action}");
            }
            for action in [
                "assignBoothLocation",
                "markNewsImportant",
                "changeOrganizationType",
                "viewFestival",
                "editFestival",
                "viewFestivalDay",
                "editFestivalDay",
                "createFestivalDay",
                "createLocation",
                "deleteFestivalDay",
                "deleteLocation",
                "deleteOrganization",
                "editLocation",
                "listOrganizations",
                "listBooths",
                "listEvents",
                "listNews",
                "reorderBooths",
                "reorderLocations",
                "listSponsors",
                "viewSponsor",
                "createSponsor",
                "editSponsor",
                "deleteSponsor",
                "reorderSponsors",
                "viewKaraoke",
                "createKaraoke",
                "editKaraoke",
                "deleteKaraoke",
                "viewBus",
                "createBus",
                "editBus",
                "deleteBus",
                "publishFestival",
                "restore",
                "viewAuditLogs",
                "viewPasswords",
                "createOrganization",
                "reissuePassword",
            ] {
                assert_eq!(
                    decide(action, status),
                    ["allow", "deny", "deny"],
                    "{action}"
                );
            }
        }
        for status in [Preparing, Published, Closed] {
            for action in [
                "createFestival",
                "viewSync",
                "publishNow",
                "editSyncSettings",
                "viewStorage",
                "deleteUnusedImages",
            ] {
                assert_eq!(
                    decide(action, status),
                    ["allow", "deny", "deny"],
                    "{action}"
                );
            }
        }
        for action in [
            "createOrganization",
            "reissuePassword",
            "createLocation",
            "publishFestival",
            "restore",
        ] {
            assert_eq!(decide(action, Closed), ["locked"; 3], "{action}");
        }
        for action in [
            "listOrganizations",
            "listBooths",
            "viewAuditLogs",
            "viewFestival",
            "viewFestivalDay",
        ] {
            assert_eq!(
                decide(action, Closed),
                ["allow", "deny", "deny"],
                "{action}"
            );
        }
        // 団体は、自分の団体の一覧と、自分がした変更だけを扱える。
        let policy = Policy::load().unwrap();
        let [own, other] = [(); 2].map(|()| organization(OrganizationType::Commercial, Published));
        for action in ["listEvents", "listNews", "viewAuditLogs", "restore"] {
            let action = action_uid(action).unwrap();
            let allowed = |target| {
                let target = Target::Organization(target);
                policy.check(&own, &action, &target).is_ok()
            };
            assert!(allowed(&own) && !allowed(&other), "{action}");
        }
        // 確定した年度のデータは、団体も変えられない。
        assert_eq!(decide("editBooth", Closed), ["locked"; 3]);
    }

    #[test]
    fn every_rpc_needs_a_rule_with_a_known_action() {
        let schema = Policy::load().unwrap().schema;
        let rules = load_rules(DESCRIPTOR, &schema).unwrap();
        let public: HashSet<_> = rules
            .iter()
            .filter(|(_, rule)| **rule == Rule::Public)
            .map(|(path, _)| path.rsplit('/').next().unwrap())
            .collect();
        assert_eq!(public, HashSet::from(["GetStatus", "Login", "Logout"]));

        let mut set = <FileDescriptorSet as buffa::Message>::decode_from_slice(DESCRIPTOR).unwrap();
        for file in &mut set.file {
            for service in &mut file.service {
                service.method[0].options = None.into();
            }
        }
        let error = load_rules(&buffa::Message::encode_to_vec(&set), &schema).unwrap_err();
        assert!(
            error.to_string().contains("has no access option"),
            "{error}"
        );

        let (empty, _) = Schema::from_cedarschema_str("entity Organization;").unwrap();
        let error = load_rules(DESCRIPTOR, &empty).unwrap_err();
        assert!(error.to_string().contains("unknown action"), "{error}");
    }
}
