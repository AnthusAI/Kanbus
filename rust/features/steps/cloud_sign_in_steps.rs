use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use cli_login::remote::{Body, Http, HttpResponse, RemoteOptions};
use cli_login::session::{ApiToken, Session};
use cli_login::testing::{
    make_access_token, FakeClock, FakeProvider, FakeStore, CLIENT_ID, ISSUER,
};
use cucumber::{given, then, when};
use kanbus::cloud_sign_in::{
    add_cloud_board_member, create_cloud_board, describe_signed_in_identity,
    list_cloud_board_members, parse_deployment_address, remove_cloud_board_member,
    sign_in_to_cloud_deployment, sign_out_of_cloud_deployment, CloudApiResponse, CloudApiTransport,
    CloudEnvironment, CLOUD_PRODUCT_NAMESPACE, DISCOVERY_DOCUMENT_PATH,
};
use kanbus::error::KanbusError;
use serde_json::{json, Map, Value};

use crate::step_definitions::initialization_steps::KanbusWorld;

const FORBIDDEN_TOKEN_FRAGMENTS: [&str; 2] = ["refresh-secret", "fixture-signature"];
const DEFAULT_DEPLOYMENT_ADDRESS: &str = "https://boards.example.com";
const BROKER_ADDRESS: &str = "https://broker.example.com";

#[derive(Clone, Debug)]
struct RecordedRequest {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: Option<Value>,
}

#[derive(Clone, Default)]
struct DeploymentBehavior {
    published_documents: Rc<RefCell<HashMap<String, Value>>>,
    requests: Rc<RefCell<Vec<RecordedRequest>>>,
    members: Rc<RefCell<Vec<Value>>>,
    refusal: Rc<RefCell<Option<(u16, String, String)>>>,
}

struct FakeDeploymentTransport {
    behavior: DeploymentBehavior,
}

impl CloudApiTransport for FakeDeploymentTransport {
    fn send(
        &self,
        method: &str,
        url: &str,
        headers: &BTreeMap<String, String>,
        body: Option<&Value>,
    ) -> Result<CloudApiResponse, KanbusError> {
        let parsed = url::Url::parse(url).expect("fake deployment url");
        let origin = format!(
            "https://{}{}",
            parsed.host_str().unwrap_or_default(),
            parsed
                .port()
                .map(|port| format!(":{port}"))
                .unwrap_or_default()
        );
        let path = parsed.path().to_string();
        if path == DISCOVERY_DOCUMENT_PATH {
            let documents = self.behavior.published_documents.borrow();
            return Ok(match documents.get(&origin) {
                Some(document) => CloudApiResponse {
                    status: 200,
                    body: document.clone(),
                },
                None => CloudApiResponse {
                    status: 404,
                    body: Value::Null,
                },
            });
        }
        self.behavior.requests.borrow_mut().push(RecordedRequest {
            method: method.to_string(),
            path: path.clone(),
            headers: headers.clone(),
            body: body.cloned(),
        });
        if path != "/api/me" {
            if let Some((status, code, message)) = self.behavior.refusal.borrow().clone() {
                return Ok(CloudApiResponse {
                    status,
                    body: json!({"error": code, "message": message}),
                });
            }
        }
        let body = match (method, path.as_str()) {
            ("GET", "/api/me") => {
                json!({"subject": "person-1", "email": "person@example.test", "actor": "person"})
            }
            ("GET", route) if route.ends_with("/api/members") => {
                json!({"members": self.behavior.members.borrow().clone()})
            }
            _ => json!({}),
        };
        Ok(CloudApiResponse { status: 200, body })
    }
}

struct FakeBrokerHttp {
    started_nonce: Rc<RefCell<String>>,
    approver_email: String,
    clock: FakeClock,
}

impl Http for FakeBrokerHttp {
    fn request(
        &self,
        method: &str,
        url: &str,
        body: Body,
        _timeout: Duration,
    ) -> std::io::Result<HttpResponse> {
        let answer = |status: u16, body: Value| HttpResponse {
            status,
            body: body.as_object().cloned().unwrap_or_else(Map::new),
            headers: HashMap::new(),
        };
        assert_eq!(method, "POST");
        if url == format!("{BROKER_ADDRESS}/start") {
            if let Body::Json(request) = body {
                *self.started_nonce.borrow_mut() = request["nonce"].as_str().unwrap().to_string();
            }
            return Ok(answer(
                200,
                json!({
                    "protocol": 1,
                    "transaction": "transaction-1",
                    "matching_code": "BCDF-GHJK",
                    "approval_url": "https://boards.example.com/cli/approve?t=transaction-1",
                    "interval": 1,
                    "expires_at": self.clock.now() + 600.0,
                }),
            ));
        }
        if url == format!("{BROKER_ADDRESS}/poll") {
            return Ok(answer(
                200,
                json!({"code": "code-1", "redirect_uri": "https://boards.example.com/cli/callback"}),
            ));
        }
        let now = self.clock.now();
        let encode = |value: &Value| URL_SAFE_NO_PAD.encode(value.to_string());
        let claims = json!({
            "iss": ISSUER, "aud": CLIENT_ID, "sub": "person-1", "token_use": "id",
            "exp": now + 3600.0, "email": self.approver_email,
            "nonce": self.started_nonce.borrow().clone(),
        });
        let id_token = format!(
            "{}.{}.fixture-signature",
            encode(&json!({"alg": "RS256"})),
            encode(&claims)
        );
        Ok(answer(
            200,
            json!({
                "id_token": id_token,
                "access_token": make_access_token(now, "person-1", ISSUER),
                "refresh_token": "refresh-secret-remote",
                "expires_in": 3600,
            }),
        ))
    }
}

pub struct CloudScenario {
    behavior: DeploymentBehavior,
    store: FakeStore,
    provider: FakeProvider,
    clock: FakeClock,
    state_directory: tempfile::TempDir,
    printed_lines: Rc<RefCell<Vec<String>>>,
    failure_message: Option<String>,
    approver_email: Rc<RefCell<String>>,
    revocation_blocked: Rc<Cell<bool>>,
}

impl fmt::Debug for CloudScenario {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("CloudScenario")
    }
}

impl CloudScenario {
    fn new() -> Self {
        let clock = FakeClock::new(1000.0);
        Self {
            behavior: DeploymentBehavior::default(),
            store: FakeStore::default(),
            provider: FakeProvider::new(clock.clone()),
            clock,
            state_directory: tempfile::tempdir().expect("state directory"),
            printed_lines: Rc::new(RefCell::new(Vec::new())),
            failure_message: None,
            approver_email: Rc::new(RefCell::new("person@example.test".to_string())),
            revocation_blocked: Rc::new(Cell::new(false)),
        }
    }

    fn environment(&self) -> CloudEnvironment {
        let store = self.store.clone();
        let provider = self.provider.clone();
        let clock = self.clock.clone();
        let state_path = self.state_directory.path().to_path_buf();
        let remote_clock = self.clock.clone();
        let printed_lines = self.printed_lines.clone();
        let approver_email = self.approver_email.clone();
        CloudEnvironment {
            transport: Box::new(FakeDeploymentTransport {
                behavior: self.behavior.clone(),
            }),
            open_session: Box::new(move |target, login_command| {
                let session_clock = clock.clone();
                Ok(Session::with_parts(
                    target.clone(),
                    Box::new(store.clone()),
                    Box::new(provider.clone()),
                )
                .clock(move || session_clock.now())
                .receive(|_, _, _, _| Ok("code-1".to_string()))
                .state_dir(state_path.clone())
                .login_command(login_command)
                .api_token(ApiToken::Access, true))
            }),
            remote_options: Box::new(move || {
                let lines = printed_lines.clone();
                let sleeping_clock = remote_clock.clone();
                let reading_clock = remote_clock.clone();
                RemoteOptions {
                    http: Box::new(FakeBrokerHttp {
                        started_nonce: Rc::new(RefCell::new(String::new())),
                        approver_email: approver_email.borrow().clone(),
                        clock: remote_clock.clone(),
                    }),
                    out: Box::new(move |line| lines.borrow_mut().push(line.to_string())),
                    sleep: Box::new(move |seconds| sleeping_clock.advance(seconds)),
                    clock: Box::new(move || reading_clock.now()),
                    host: Some("test-machine".to_string()),
                    ..RemoteOptions::default()
                }
            }),
        }
    }

    fn run(&mut self, command: impl FnOnce(&CloudEnvironment) -> Result<String, KanbusError>) {
        self.printed_lines.borrow_mut().clear();
        self.failure_message = None;
        self.provider
            .revocation_failure
            .set(self.revocation_blocked.get());
        let environment = self.environment();
        match command(&environment) {
            Ok(text) => self.printed_lines.borrow_mut().push(text),
            Err(error) => self.failure_message = Some(error.to_string()),
        }
    }

    fn printed_text(&self) -> String {
        self.printed_lines.borrow().join("\n")
    }

    fn request_matching(&self, description: &str) -> RecordedRequest {
        let (method, path) = description.split_once(' ').expect("method and path");
        self.behavior
            .requests
            .borrow()
            .iter()
            .rev()
            .find(|request| request.method == method && request.path == path)
            .cloned()
            .unwrap_or_else(|| panic!("the deployment received no {description}"))
    }
}

fn scenario(world: &mut KanbusWorld) -> &mut CloudScenario {
    world.cloud_scenario.as_mut().expect("a cloud scenario")
}

fn publish_sign_in_values(scenario: &CloudScenario, address: &str, api_endpoint: Option<&str>) {
    scenario.behavior.published_documents.borrow_mut().insert(
        address.to_string(),
        json!({
            "protocol": 1,
            "api_endpoint": api_endpoint.unwrap_or(address),
            "issuer": ISSUER,
            "client_id": CLIENT_ID,
            "oauth_domain": "https://auth.example.com",
            "token_endpoint": "https://auth.example.com/oauth2/token",
            "callback_uri": "http://127.0.0.1:5182/oauth/callback",
            "broker_endpoint": BROKER_ADDRESS,
            "remote_callback_uri": format!("{address}/cli/callback"),
            "tenant_mode": "multi",
            "default_tenant": null,
        }),
    );
}

#[given(expr = "a cloud deployment at {string} that publishes its sign-in values")]
fn given_deployment_publishing_sign_in_values(world: &mut KanbusWorld, address: String) {
    let cloud = world.cloud_scenario.get_or_insert_with(CloudScenario::new);
    publish_sign_in_values(cloud, &address, None);
}

#[given(expr = "a cloud deployment at {string} that publishes no sign-in values")]
fn given_deployment_publishing_nothing(world: &mut KanbusWorld, _address: String) {
    world.cloud_scenario.get_or_insert_with(CloudScenario::new);
}

#[given(expr = "a cloud deployment at {string} that publishes sign-in values for the API {string}")]
fn given_deployment_naming_another_api(
    world: &mut KanbusWorld,
    address: String,
    api_endpoint: String,
) {
    let cloud = world.cloud_scenario.get_or_insert_with(CloudScenario::new);
    publish_sign_in_values(cloud, &address, Some(&api_endpoint));
}

#[given(expr = "the member is signed in to the deployment")]
fn given_member_signed_in(world: &mut KanbusWorld) {
    scenario(world).run(|environment| {
        sign_in_to_cloud_deployment(environment, DEFAULT_DEPLOYMENT_ADDRESS, false, None)
    });
    assert_eq!(scenario(world).failure_message, None);
}

#[given(expr = "the identity provider cannot revoke tokens")]
fn given_provider_cannot_revoke(world: &mut KanbusWorld) {
    scenario(world).revocation_blocked.set(true);
}

#[given(expr = "the board {string} has the member {string} with handle {string} and role {string}")]
fn given_board_member(
    world: &mut KanbusWorld,
    _board: String,
    email: String,
    handle: String,
    role: String,
) {
    scenario(world)
        .behavior
        .members
        .borrow_mut()
        .push(json!({"subject": null, "email": email, "handle": handle, "role": role}));
}

#[given(
    expr = "the deployment refuses every board request with status {int} {string} and message {string}"
)]
fn given_deployment_refuses(world: &mut KanbusWorld, status: u16, code: String, message: String) {
    *scenario(world).behavior.refusal.borrow_mut() = Some((status, code, message));
}

#[when(expr = "the member signs in and approves in the browser")]
fn when_member_signs_in_locally(world: &mut KanbusWorld) {
    scenario(world).run(|environment| {
        sign_in_to_cloud_deployment(environment, DEFAULT_DEPLOYMENT_ADDRESS, false, None)
    });
}

#[when(expr = "the member signs in to {string}")]
fn when_member_signs_in_to(world: &mut KanbusWorld, address: String) {
    scenario(world)
        .run(|environment| sign_in_to_cloud_deployment(environment, &address, false, None));
}

#[when(expr = "the member signs in locally expecting {string}")]
fn when_member_signs_in_locally_expecting(world: &mut KanbusWorld, email: String) {
    scenario(world).run(|environment| {
        sign_in_to_cloud_deployment(environment, DEFAULT_DEPLOYMENT_ADDRESS, false, Some(&email))
    });
}

#[when(expr = "the member signs in remotely expecting {string} and that person approves")]
fn when_member_signs_in_remotely(world: &mut KanbusWorld, email: String) {
    scenario(world).run(|environment| {
        sign_in_to_cloud_deployment(environment, DEFAULT_DEPLOYMENT_ADDRESS, true, Some(&email))
    });
}

#[when(expr = "the member signs in remotely expecting {string} and {string} approves")]
fn when_member_signs_in_remotely_with_other_approver(
    world: &mut KanbusWorld,
    expected_email: String,
    approver_email: String,
) {
    *scenario(world).approver_email.borrow_mut() = approver_email;
    scenario(world).run(|environment| {
        sign_in_to_cloud_deployment(
            environment,
            DEFAULT_DEPLOYMENT_ADDRESS,
            true,
            Some(&expected_email),
        )
    });
}

#[when(expr = "the member asks who they are")]
fn when_member_asks_who_they_are(world: &mut KanbusWorld) {
    scenario(world)
        .run(|environment| describe_signed_in_identity(environment, DEFAULT_DEPLOYMENT_ADDRESS));
}

#[when(expr = "the member signs out")]
fn when_member_signs_out(world: &mut KanbusWorld) {
    scenario(world)
        .run(|environment| sign_out_of_cloud_deployment(environment, DEFAULT_DEPLOYMENT_ADDRESS));
}

#[when(expr = "the member creates the board {string} with key {string}")]
fn when_member_creates_board(world: &mut KanbusWorld, board: String, key: String) {
    scenario(world).run(|environment| {
        create_cloud_board(environment, DEFAULT_DEPLOYMENT_ADDRESS, &board, &key)
    });
}

#[when(expr = "the member lists the members of {string}")]
fn when_member_lists_members(world: &mut KanbusWorld, board: String) {
    scenario(world).run(|environment| {
        list_cloud_board_members(environment, DEFAULT_DEPLOYMENT_ADDRESS, &board)
    });
}

#[when(expr = "the member adds {string} to {string} as {string} with handle {string}")]
fn when_member_adds_member(
    world: &mut KanbusWorld,
    member: String,
    board: String,
    role: String,
    handle: String,
) {
    scenario(world).run(|environment| {
        add_cloud_board_member(
            environment,
            DEFAULT_DEPLOYMENT_ADDRESS,
            &board,
            &member,
            &role,
            Some(&handle),
        )
    });
}

#[when(expr = "the member removes {string} from {string}")]
fn when_member_removes_member(world: &mut KanbusWorld, member: String, board: String) {
    scenario(world).run(|environment| {
        remove_cloud_board_member(environment, DEFAULT_DEPLOYMENT_ADDRESS, &board, &member)
    });
}

#[then(expr = "the cloud output should be {string}")]
fn then_output_should_be(world: &mut KanbusWorld, expected: String) {
    let cloud = scenario(world);
    assert_eq!(cloud.failure_message, None);
    assert_eq!(cloud.printed_text().trim(), expected);
}

#[then(expr = "the cloud output should contain {string}")]
fn then_output_should_contain(world: &mut KanbusWorld, expected: String) {
    let cloud = scenario(world);
    assert_eq!(cloud.failure_message, None);
    assert!(
        cloud.printed_text().contains(&expected),
        "output was: {}",
        cloud.printed_text()
    );
}

#[then(expr = "the cloud command should fail with {string}")]
fn then_command_should_fail(world: &mut KanbusWorld, expected: String) {
    assert_eq!(
        scenario(world).failure_message.as_deref(),
        Some(expected.as_str())
    );
}

#[then(expr = "no token should appear in any cloud output")]
fn then_no_token_in_output(world: &mut KanbusWorld) {
    let text = scenario(world).printed_text();
    for fragment in FORBIDDEN_TOKEN_FRAGMENTS {
        assert!(!text.contains(fragment), "output leaked {fragment}");
    }
}

#[then(expr = "the member should be signed in")]
fn then_member_signed_in(world: &mut KanbusWorld) {
    assert!(session_is_stored(scenario(world)));
}

#[then(expr = "the member should not be signed in")]
fn then_member_not_signed_in(world: &mut KanbusWorld) {
    assert!(!session_is_stored(scenario(world)));
}

fn session_is_stored(cloud: &CloudScenario) -> bool {
    let (_, _, key) = parse_deployment_address(DEFAULT_DEPLOYMENT_ADDRESS).unwrap();
    cloud.store.data.borrow().contains_key(&key)
}

#[then(expr = "the session for {string} should use namespace {string} and key {string}")]
fn then_session_identity(
    _world: &mut KanbusWorld,
    address: String,
    namespace: String,
    key: String,
) {
    let (_, _, actual_key) = parse_deployment_address(&address).unwrap();
    assert_eq!(actual_key, key);
    assert_eq!(CLOUD_PRODUCT_NAMESPACE, namespace);
}

#[then(expr = "the deployment should have received {string} with a bearer access token")]
fn then_request_carried_bearer_token(world: &mut KanbusWorld, description: String) {
    let request = scenario(world).request_matching(&description);
    let authorization = request
        .headers
        .get("Authorization")
        .expect("an Authorization header");
    let token = authorization
        .strip_prefix("Bearer ")
        .expect("a Bearer scheme");
    assert!(!token.is_empty());
}

#[then(expr = "that request should carry an operation id")]
fn then_request_carried_operation_id(world: &mut KanbusWorld) {
    let request = scenario(world).request_matching("PUT /acme/crm/api/config");
    let operation_id = request
        .headers
        .get("x-operation-id")
        .expect("an operation id");
    uuid::Uuid::parse_str(operation_id).expect("a UUID operation id");
}

#[then(expr = "that request should configure the project key {string}")]
fn then_request_configured_project_key(world: &mut KanbusWorld, key: String) {
    let request = scenario(world).request_matching("PUT /acme/crm/api/config");
    let configuration_text = request.body.unwrap()["configuration"]
        .as_str()
        .unwrap()
        .to_string();
    let configuration: serde_yaml::Value = serde_yaml::from_str(&configuration_text).unwrap();
    assert_eq!(configuration["project_key"].as_str(), Some(key.as_str()));
}

#[then(expr = "that request body should have role {string} and handle {string}")]
fn then_request_body_has_role_and_handle(world: &mut KanbusWorld, role: String, handle: String) {
    let request = scenario(world).request_matching("PUT /acme/crm/api/members/ann@example.test");
    assert_eq!(request.body, Some(json!({"role": role, "handle": handle})));
}
