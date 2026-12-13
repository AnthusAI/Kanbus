//! Board membership: who may use which board, decided by records the service owns so that
//! adding or removing a person takes effect on the next request with no redeploy and no
//! call to the identity provider.
//!
//! Two kinds of control record live in a reserved namespace: one per tenant listing its
//! owners, and one per board listing its members with roles. A person is matched by the
//! verified subject or by the verified email an owner invited. Every read-modify-write is
//! conditional on the record revision.

use super::*;

const MEMBERSHIP_TENANT: &str = "_kanbus";
const MEMBERSHIP_PROJECT: &str = "members";
const MEMBERSHIP_ATTEMPTS: usize = 16;

/// What a person may do on one board.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "snake_case")]
pub enum BoardRole {
    /// Read the board.
    Reader,
    /// Read and write issues.
    Member,
    /// Member, plus manage the board's members.
    BoardOwner,
    /// Owner of every board of the tenant, set at tenant level.
    TenantOwner,
}

/// Verified person behind a request, taken from claims the gateway verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// Stable verified subject.
    pub subject: String,
    /// Lowercase email, present only when the provider verified it.
    pub email: Option<String>,
}

impl Identity {
    pub(crate) fn from_claims(claims: &Value) -> Self {
        let verified = match claims.get("email_verified") {
            Some(Value::Bool(value)) => *value,
            Some(Value::String(value)) => value == "true",
            _ => false,
        };
        let email = claims
            .get("email")
            .and_then(Value::as_str)
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| verified && value.contains('@'));
        Self {
            subject: claims
                .get("sub")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            email,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct MemberEntry {
    #[serde(default)]
    subject: Option<String>,
    #[serde(default)]
    email: Option<String>,
    handle: String,
    role: BoardRole,
    added_by: String,
    added_at: String,
}

impl MemberEntry {
    fn matches(&self, identity: &Identity) -> bool {
        self.subject.as_deref() == Some(identity.subject.as_str())
            || (self.email.is_some() && self.email == identity.email)
    }

    fn is_addressed_by(&self, key: &str) -> bool {
        self.subject.as_deref() == Some(key) || self.email.as_deref() == Some(key)
    }
}

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct MemberList {
    #[serde(default)]
    members: Vec<MemberEntry>,
}

/// Resolved access of one person to one board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Access {
    pub(crate) role: BoardRole,
    pub(crate) handle: String,
}

/// Membership records, kept in their own reserved namespace of an object store.
#[derive(Clone)]
pub struct Memberships {
    objects: Arc<dyn ObjectStore>,
    operators: Vec<String>,
}

fn membership_scope() -> Scope {
    Scope::new(MEMBERSHIP_TENANT, MEMBERSHIP_PROJECT)
        .expect("the membership scope is statically valid")
}

fn tenant_path(tenant: &str) -> String {
    format!("tenants/{tenant}.json")
}

fn board_path(scope: &Scope) -> String {
    format!("boards/{}/{}.json", scope.tenant(), scope.project())
}

fn handle_from_email(email: &str) -> String {
    email
        .split('@')
        .next()
        .unwrap_or(email)
        .chars()
        .filter(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
        .collect::<String>()
        .to_ascii_lowercase()
}

fn invalid_membership(message: &'static str) -> ApiError {
    ApiError::new(503, "invalid_membership", message)
}

impl Memberships {
    /// Keep membership records in `objects`, which may be the same store as the boards.
    /// `operators` are the verified emails or subjects that may create tenants.
    pub fn new(objects: Arc<dyn ObjectStore>, operators: Vec<String>) -> Self {
        Self {
            objects,
            operators: operators
                .into_iter()
                .map(|value| value.trim().to_ascii_lowercase())
                .collect(),
        }
    }

    pub(crate) fn is_operator(&self, identity: &Identity) -> bool {
        self.operators
            .contains(&identity.subject.to_ascii_lowercase())
            || identity
                .email
                .as_ref()
                .is_some_and(|email| self.operators.contains(email))
    }

    async fn load(&self, path: &str) -> Result<Option<(MemberList, String)>, ApiError> {
        let Some(object) = self
            .objects
            .get_control(&membership_scope(), path)
            .await
            .map_err(storage_error)?
        else {
            return Ok(None);
        };
        let list = serde_json::from_slice(&object.bytes)
            .map_err(|_| invalid_membership("A membership record is not valid JSON."))?;
        Ok(Some((list, object.revision)))
    }

    async fn update(
        &self,
        path: &str,
        mut change: impl FnMut(&mut MemberList) -> Result<(), ApiError>,
    ) -> Result<MemberList, ApiError> {
        for _ in 0..MEMBERSHIP_ATTEMPTS {
            let (mut list, condition) = match self.load(path).await? {
                Some((list, revision)) => (list, WriteCondition::Revision(revision)),
                None => (MemberList::default(), WriteCondition::Absent),
            };
            change(&mut list)?;
            match self
                .objects
                .put_control(&membership_scope(), path, &json_bytes(&list), condition)
                .await
            {
                Ok(_) => return Ok(list),
                Err(StoreError::Conflict) => continue,
                Err(error) => return Err(storage_error(error)),
            }
        }
        Err(ApiError::new(
            409,
            "membership_contended",
            "Membership is being changed by someone else; retry.",
        ))
    }

    pub(crate) async fn access(
        &self,
        identity: &Identity,
        scope: &Scope,
    ) -> Result<Option<Access>, ApiError> {
        if let Some((owners, _)) = self.load(&tenant_path(scope.tenant())).await? {
            if let Some(owner) = owners.members.iter().find(|entry| entry.matches(identity)) {
                return Ok(Some(Access {
                    role: BoardRole::TenantOwner,
                    handle: owner.handle.clone(),
                }));
            }
        }
        let Some((members, _)) = self.load(&board_path(scope)).await? else {
            return Ok(None);
        };
        Ok(members
            .members
            .iter()
            .find(|entry| entry.matches(identity))
            .map(|entry| Access {
                role: entry.role,
                handle: entry.handle.clone(),
            }))
    }

    pub(crate) async fn create_tenant(
        &self,
        tenant: &str,
        owner_email: &str,
        actor: &str,
        now: String,
    ) -> Result<(), ApiError> {
        Scope::new(tenant, "tenant-check").map_err(|error| invalid(error.to_string()))?;
        let email = owner_email.trim().to_ascii_lowercase();
        if !email.contains('@') {
            return Err(invalid("owner_email must be an email address."));
        }
        if self.load(&tenant_path(tenant)).await?.is_some() {
            return Err(ApiError::new(
                409,
                "tenant_exists",
                "This tenant already exists.",
            ));
        }
        let entry = MemberEntry {
            subject: None,
            handle: handle_from_email(&email),
            email: Some(email),
            role: BoardRole::TenantOwner,
            added_by: actor.to_string(),
            added_at: now,
        };
        self.update(&tenant_path(tenant), |list| {
            if !list.members.is_empty() {
                return Err(ApiError::new(
                    409,
                    "tenant_exists",
                    "This tenant already exists.",
                ));
            }
            list.members.push(entry.clone());
            Ok(())
        })
        .await
        .map(|_| ())
    }

    pub(crate) async fn list(&self, scope: &Scope) -> Result<Value, ApiError> {
        let members = self
            .load(&board_path(scope))
            .await?
            .map(|(list, _)| list.members)
            .unwrap_or_default();
        Ok(json!({"members": members.iter().map(|entry| json!({
            "subject": entry.subject,
            "email": entry.email,
            "handle": entry.handle,
            "role": entry.role,
        })).collect::<Vec<_>>()}))
    }

    pub(crate) async fn set_member(
        &self,
        scope: &Scope,
        key: &str,
        body: &Value,
        actor: &str,
        now: String,
    ) -> Result<(), ApiError> {
        let role: BoardRole = body
            .get("role")
            .cloned()
            .map(serde_json::from_value)
            .transpose()
            .map_err(|_| invalid("role must be reader, member or board_owner."))?
            .ok_or_else(|| invalid("role is required."))?;
        if role == BoardRole::TenantOwner {
            return Err(invalid("Tenant owners are set at tenant level."));
        }
        let key = key.trim().to_ascii_lowercase();
        if key.is_empty() || key.len() > 256 {
            return Err(invalid("A member needs an email or subject."));
        }
        let handle = match body.get("handle") {
            Some(Value::String(handle)) if actor_value_is_valid_handle(handle) => handle.clone(),
            Some(_) => return Err(invalid("handle must use letters, digits, - _ . only.")),
            None if key.contains('@') => handle_from_email(&key),
            None => key.clone(),
        };
        self.update(&board_path(scope), |list| {
            let (subject, email) = if key.contains('@') {
                (None, Some(key.clone()))
            } else {
                (Some(key.clone()), None)
            };
            list.members.retain(|entry| !entry.is_addressed_by(&key));
            list.members.push(MemberEntry {
                subject,
                email,
                handle: handle.clone(),
                role,
                added_by: actor.to_string(),
                added_at: now.clone(),
            });
            if list.members.len() > 1000 {
                return Err(ApiError::new(
                    422,
                    "membership_full",
                    "A board may have at most 1000 members.",
                ));
            }
            Ok(())
        })
        .await
        .map(|_| ())
    }

    pub(crate) async fn remove_member(
        &self,
        scope: &Scope,
        key: &str,
        caller_is_tenant_owner: bool,
    ) -> Result<(), ApiError> {
        let key = key.trim().to_ascii_lowercase();
        let mut removed = false;
        self.update(&board_path(scope), |list| {
            let before = list.members.len();
            let leaves_no_owner = list
                .members
                .iter()
                .filter(|entry| !entry.is_addressed_by(&key))
                .all(|entry| entry.role != BoardRole::BoardOwner);
            let removes_an_owner = list
                .members
                .iter()
                .any(|entry| entry.is_addressed_by(&key) && entry.role == BoardRole::BoardOwner);
            if removes_an_owner && leaves_no_owner && !caller_is_tenant_owner {
                return Err(ApiError::new(
                    409,
                    "last_owner",
                    "The last board owner cannot be removed.",
                ));
            }
            list.members.retain(|entry| !entry.is_addressed_by(&key));
            removed = list.members.len() != before;
            Ok(())
        })
        .await?;
        if removed {
            Ok(())
        } else {
            Err(ApiError::new(404, "not_found", "No such member."))
        }
    }
}

fn actor_value_is_valid_handle(handle: &str) -> bool {
    !handle.is_empty()
        && handle.len() <= 64
        && handle.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

fn needs_role(minimum: BoardRole) -> ApiError {
    ApiError::new(
        403,
        "forbidden",
        format!("This action needs the {minimum:?} role on the board."),
    )
}

impl Api {
    pub(crate) fn whoami(&self, request: &ApiRequest) -> Result<ApiResponse, ApiError> {
        let identity = request.principal.identity.as_ref();
        ApiResponse::checked(
            200,
            json!({
                "subject": identity.map(|identity| identity.subject.clone()),
                "email": identity.and_then(|identity| identity.email.clone()),
                "actor": request.principal.actor,
            }),
        )
    }

    pub(crate) async fn create_tenant(
        &self,
        request: &ApiRequest,
    ) -> Result<ApiResponse, ApiError> {
        let (Some(memberships), Some(identity)) = (&self.memberships, &request.principal.identity)
        else {
            return Err(ApiError::new(404, "not_found", "Route not found."));
        };
        if !memberships.is_operator(identity) {
            return Err(forbidden());
        }
        let text = |name: &str| {
            request
                .body
                .get(name)
                .and_then(Value::as_str)
                .ok_or_else(|| invalid(format!("{name} is required.")))
        };
        memberships
            .create_tenant(
                text("tenant")?,
                text("owner_email")?,
                &request.principal.actor,
                (self.clock)().to_rfc3339(),
            )
            .await?;
        ApiResponse::checked(201, json!({"tenant": text("tenant")?}))
    }

    pub(crate) async fn authorize_board_request(
        &self,
        request: &mut ApiRequest,
        scope: &Scope,
        rest: &[&str],
    ) -> Result<Option<Access>, ApiError> {
        let granted = request.principal.allows(scope);
        let access = match (&self.memberships, &request.principal.identity) {
            (Some(memberships), Some(identity)) => memberships.access(identity, scope).await?,
            _ => None,
        };
        if granted {
            return Ok(access);
        }
        let Some(access) = access else {
            return Err(forbidden());
        };
        let writing = request.method != "GET";
        let managing_members = rest.first() == Some(&"members");
        let creating_board = request.method == "PUT" && rest == ["config"];
        if creating_board && access.role != BoardRole::TenantOwner {
            return Err(needs_role(BoardRole::TenantOwner));
        }
        if creating_board && request.body.get("configuration").is_none() {
            return Err(ApiError::new(
                422,
                "project_key_required",
                "Creating a board needs its configuration, including a project key; the default key is for provisioning services only.",
            ));
        }
        if managing_members && writing && access.role < BoardRole::BoardOwner {
            return Err(needs_role(BoardRole::BoardOwner));
        }
        if !managing_members && writing && access.role < BoardRole::Member {
            return Err(needs_role(BoardRole::Member));
        }
        request.principal.actor = access.handle.clone();
        request.principal.provision = request.principal.provision || creating_board;
        Ok(Some(access))
    }

    pub(crate) async fn membership_route(
        &self,
        scope: &Scope,
        access: Option<&Access>,
        request: &ApiRequest,
        rest: &[&str],
    ) -> Result<Option<ApiResponse>, ApiError> {
        let Some(memberships) = &self.memberships else {
            return Ok(None);
        };
        let is_manager = access.is_some_and(|access| access.role >= BoardRole::BoardOwner)
            || request.principal.provision;
        let now = (self.clock)().to_rfc3339();
        let body = match (request.method.as_str(), rest) {
            ("GET", ["members"]) => memberships.list(scope).await?,
            ("PUT", ["members", key]) => {
                if !is_manager {
                    return Err(needs_role(BoardRole::BoardOwner));
                }
                memberships
                    .set_member(scope, key, &request.body, &request.principal.actor, now)
                    .await?;
                memberships.list(scope).await?
            }
            ("DELETE", ["members", key]) => {
                if !is_manager {
                    return Err(needs_role(BoardRole::BoardOwner));
                }
                let caller_is_tenant_owner =
                    access.is_some_and(|access| access.role == BoardRole::TenantOwner);
                memberships
                    .remove_member(scope, key, caller_is_tenant_owner)
                    .await?;
                memberships.list(scope).await?
            }
            _ => return Ok(None),
        };
        Ok(Some(ApiResponse::checked(200, body)?))
    }
}
