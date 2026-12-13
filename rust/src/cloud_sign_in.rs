//! Sign-in to a Kanbus cloud deployment, and board administration over its HTTPS API.
//!
//! A deployment publishes its public sign-in values at a well-known address. The command line
//! builds a `cli-login` target from them and keeps the resulting session only in the operating
//! system's secure store, under one namespace and one key per deployment, so the Rust and Python
//! command lines share a single signed-in session. No token is ever printed, logged, written to a
//! repository or passed through the environment.

use std::collections::BTreeMap;
use std::time::Duration;

use cli_login::remote::RemoteOptions;
use cli_login::session::{ApiToken, Session};
use cli_login::target::Target;
use serde_json::{json, Value};
use url::Url;

use crate::error::KanbusError;

/// Secure-store namespace shared by every Kanbus command line.
pub const CLOUD_PRODUCT_NAMESPACE: &str = "kanbus";

/// Address, relative to a deployment, of its public sign-in values.
pub const DISCOVERY_DOCUMENT_PATH: &str = "/.well-known/kanbus-cloud.json";

const LOGIN_COMMAND_PREFIX: &str = "kbs login";
const REQUEST_TIMEOUT_SECONDS: u64 = 30;

/// An HTTP answer reduced to what the cloud commands need.
#[derive(Debug, Clone, PartialEq)]
pub struct CloudApiResponse {
    /// HTTP status code.
    pub status: u16,
    /// Parsed JSON body, or null when the body was empty or not JSON.
    pub body: Value,
}

/// Sends one HTTPS request to a deployment.
pub trait CloudApiTransport {
    /// Send the request and return the answer. A network failure is an error; an HTTP error
    /// status is a normal answer.
    fn send(
        &self,
        method: &str,
        url: &str,
        headers: &BTreeMap<String, String>,
        body: Option<&Value>,
    ) -> Result<CloudApiResponse, KanbusError>;
}

/// The real network, through `reqwest`. Redirects are refused so a bearer token goes nowhere
/// else.
pub struct ReqwestCloudApiTransport;

impl CloudApiTransport for ReqwestCloudApiTransport {
    fn send(
        &self,
        method: &str,
        url: &str,
        headers: &BTreeMap<String, String>,
        body: Option<&Value>,
    ) -> Result<CloudApiResponse, KanbusError> {
        let client = reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
            .build()
            .map_err(|error| KanbusError::IssueOperation(error.to_string()))?;
        let method = reqwest::Method::from_bytes(method.as_bytes())
            .map_err(|error| KanbusError::IssueOperation(error.to_string()))?;
        let mut request = client.request(method, url);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request.send().map_err(|_| {
            KanbusError::IssueOperation(format!(
                "The deployment at {url} could not be reached; check the address and your network."
            ))
        })?;
        let status = response.status().as_u16();
        let text = response.text().unwrap_or_default();
        let body = serde_json::from_str(&text).unwrap_or(Value::Null);
        Ok(CloudApiResponse { status, body })
    }
}

/// Opens the secure-store session for a deployment's target; the second argument is the command
/// a person runs to sign in again.
pub type CloudSessionOpener = Box<dyn Fn(&Target, &str) -> Result<Session, KanbusError>>;

/// Builds the options for one remote (browserless) sign-in.
pub type RemoteOptionsFactory = Box<dyn Fn() -> RemoteOptions>;

/// Everything a cloud command touches outside the process, replaceable for specs.
pub struct CloudEnvironment {
    /// HTTPS transport used for discovery and for every API call.
    pub transport: Box<dyn CloudApiTransport>,
    /// Opens the session for a deployment.
    pub open_session: CloudSessionOpener,
    /// Makes the remote sign-in options.
    pub remote_options: RemoteOptionsFactory,
}

impl CloudEnvironment {
    /// The real network and the operating system's secure store.
    pub fn system() -> Self {
        Self {
            transport: Box::new(ReqwestCloudApiTransport),
            open_session: Box::new(|target, login_command| {
                let session = Session::new(target.clone()).map_err(login_library_error)?;
                Ok(session
                    .login_command(login_command)
                    .api_token(ApiToken::Access, true))
            }),
            remote_options: Box::new(RemoteOptions::default),
        }
    }
}

/// A deployment whose sign-in values were discovered and validated.
#[derive(Debug, Clone)]
pub struct CloudDeployment {
    /// Origin of the deployment, for example `https://boards.example.com`.
    pub deployment_url: String,
    /// Host (and port when not the default) shown to people.
    pub host_label: String,
    /// The sign-in target built from the published values.
    pub target: Target,
    /// The command that signs in to this deployment.
    pub login_command: String,
}

fn login_library_error(error: cli_login::Error) -> KanbusError {
    KanbusError::IssueOperation(error.to_string())
}

fn operation_failure(message: impl Into<String>) -> KanbusError {
    KanbusError::IssueOperation(message.into())
}

/// Reduce what a person typed to a deployment origin, its display label and its session key.
///
/// :returns: the origin, the label and the secure-store key.
pub fn parse_deployment_address(text: &str) -> Result<(String, String, String), KanbusError> {
    let refusal = || {
        operation_failure("A deployment must be an https URL such as https://boards.example.com.")
    };
    let parsed = Url::parse(text.trim()).map_err(|_| refusal())?;
    let host = parsed.host_str().ok_or_else(refusal)?.to_string();
    let host_is_a_name = host
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '.' || character == '-');
    if parsed.scheme() != "https"
        || !host_is_a_name
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || !(parsed.path().is_empty() || parsed.path() == "/")
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(refusal());
    }
    let (origin, label, key) = match parsed.port() {
        Some(port) => (
            format!("https://{host}:{port}"),
            format!("{host}:{port}"),
            format!("cloud-{host}_{port}"),
        ),
        None => (
            format!("https://{host}"),
            host.clone(),
            format!("cloud-{host}"),
        ),
    };
    Ok((origin, label, key))
}

fn required_text(document: &Value, field: &str) -> Result<String, KanbusError> {
    document
        .get(field)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .ok_or_else(|| {
            operation_failure(format!(
                "The sign-in values are missing {field}; refusing to sign in."
            ))
        })
}

/// Fetch and validate a deployment's published sign-in values.
pub fn discover_cloud_deployment(
    environment: &CloudEnvironment,
    deployment_address: &str,
) -> Result<CloudDeployment, KanbusError> {
    let (deployment_url, host_label, session_key) = parse_deployment_address(deployment_address)?;
    let response = environment.transport.send(
        "GET",
        &format!("{deployment_url}{DISCOVERY_DOCUMENT_PATH}"),
        &BTreeMap::new(),
        None,
    )?;
    if response.status != 200 {
        return Err(operation_failure(format!(
            "The deployment at {deployment_url} publishes no sign-in values (it answered {}).",
            response.status
        )));
    }
    let document = response.body;
    if document.get("protocol") != Some(&json!(1)) {
        return Err(operation_failure(format!(
            "The sign-in values at {deployment_url} use an unsupported protocol; upgrade kbs."
        )));
    }
    let api_endpoint = required_text(&document, "api_endpoint")?;
    if api_endpoint.trim_end_matches('/') != deployment_url {
        return Err(operation_failure(format!(
            "The sign-in values at {deployment_url} name a different API, {api_endpoint}; refusing to sign in."
        )));
    }
    let target = Target::new(
        &required_text(&document, "issuer")?,
        &required_text(&document, "client_id")?,
        &required_text(&document, "oauth_domain")?,
        &required_text(&document, "token_endpoint")?,
        &deployment_url,
        &session_key,
        CLOUD_PRODUCT_NAMESPACE,
        &required_text(&document, "callback_uri")?,
        Some(&required_text(&document, "broker_endpoint")?),
        Some(&required_text(&document, "remote_callback_uri")?),
    )
    .map_err(login_library_error)?;
    let login_command = format!("{LOGIN_COMMAND_PREFIX} {deployment_url}");
    Ok(CloudDeployment {
        deployment_url,
        host_label,
        target,
        login_command,
    })
}

fn open_deployment_session(
    environment: &CloudEnvironment,
    deployment: &CloudDeployment,
) -> Result<Session, KanbusError> {
    (environment.open_session)(&deployment.target, &deployment.login_command)
}

/// Sign in to a deployment, in a browser on this machine or, with `remote`, through the
/// deployment's approval page. Returns the line to print.
pub fn sign_in_to_cloud_deployment(
    environment: &CloudEnvironment,
    deployment_address: &str,
    remote: bool,
    expected_email: Option<&str>,
) -> Result<String, KanbusError> {
    if expected_email.is_some() && !remote {
        return Err(operation_failure(
            "--expect-email only applies to a remote sign-in.",
        ));
    }
    let deployment = discover_cloud_deployment(environment, deployment_address)?;
    let mut session = open_deployment_session(environment, &deployment)?;
    let identity = if remote {
        let mut options = (environment.remote_options)();
        options.expected_email = expected_email.map(str::to_string);
        options.login_command = Some(deployment.login_command.clone());
        session.login_remote(&mut options)
    } else {
        session.login()
    }
    .map_err(login_library_error)?;
    Ok(format!(
        "Signed in to {} as {}.",
        deployment.host_label, identity.label
    ))
}

/// Remove the stored session and revoke its refresh token. Returns the line to print.
pub fn sign_out_of_cloud_deployment(
    environment: &CloudEnvironment,
    deployment_address: &str,
) -> Result<String, KanbusError> {
    let deployment = discover_cloud_deployment(environment, deployment_address)?;
    let mut session = open_deployment_session(environment, &deployment)?;
    let outcome = session.logout().map_err(login_library_error)?;
    let host = &deployment.host_label;
    Ok(match outcome.remote_revocation {
        "not_needed" => format!("Not signed in to {host}."),
        "confirmed" => format!("Signed out of {host}. The refresh token was revoked."),
        _ => format!(
            "Signed out of {host}. The refresh token could not be revoked and stays valid until it expires."
        ),
    })
}

fn describe_refusal(response: &CloudApiResponse) -> String {
    let code = response.body.get("error").and_then(Value::as_str);
    let message = response.body.get("message").and_then(Value::as_str);
    match (code, message) {
        (Some(code), Some(message)) => format!(
            "The deployment refused the request ({} {code}): {message}",
            response.status
        ),
        _ => format!("The deployment answered {}.", response.status),
    }
}

fn send_authenticated_request(
    environment: &CloudEnvironment,
    deployment: &CloudDeployment,
    session: &mut Session,
    method: &str,
    path: &str,
    extra_headers: &[(&str, String)],
    body: Option<&Value>,
) -> Result<Value, KanbusError> {
    let mut headers = session
        .headers(&deployment.target.api_endpoint)
        .map_err(login_library_error)?;
    for (name, value) in extra_headers {
        headers.insert((*name).to_string(), value.clone());
    }
    let url = format!("{}{path}", deployment.deployment_url);
    let response = environment.transport.send(method, &url, &headers, body)?;
    if response.status >= 400 {
        return Err(operation_failure(describe_refusal(&response)));
    }
    Ok(response.body)
}

fn authenticated_session(
    environment: &CloudEnvironment,
    deployment_address: &str,
) -> Result<(CloudDeployment, Session), KanbusError> {
    let deployment = discover_cloud_deployment(environment, deployment_address)?;
    let session = open_deployment_session(environment, &deployment)?;
    Ok((deployment, session))
}

/// Ask the deployment who the signed-in member is. Returns the lines to print.
pub fn describe_signed_in_identity(
    environment: &CloudEnvironment,
    deployment_address: &str,
) -> Result<String, KanbusError> {
    let (deployment, mut session) = authenticated_session(environment, deployment_address)?;
    let answer = send_authenticated_request(
        environment,
        &deployment,
        &mut session,
        "GET",
        "/api/me",
        &[],
        None,
    )?;
    let text_field = |field: &str, absent: &str| {
        answer
            .get(field)
            .and_then(Value::as_str)
            .unwrap_or(absent)
            .to_string()
    };
    Ok(format!(
        "Deployment: {}\nSubject: {}\nEmail: {}\nHandle: {}",
        deployment.deployment_url,
        text_field("subject", "unknown"),
        text_field("email", "unverified"),
        text_field("actor", "unknown"),
    ))
}

/// Split `<tenant>/<project>` into its two names.
pub fn parse_board_address(text: &str) -> Result<(String, String), KanbusError> {
    let parts: Vec<&str> = text.trim().split('/').collect();
    match parts.as_slice() {
        [tenant, project] if !tenant.is_empty() && !project.is_empty() => {
            Ok(((*tenant).to_string(), (*project).to_string()))
        }
        _ => Err(operation_failure(
            "A board is named <tenant>/<project>, for example acme/crm.",
        )),
    }
}

fn encode_path_segment(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        let character = byte as char;
        if character.is_ascii_alphanumeric() || "-._~@".contains(character) {
            encoded.push(character);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn board_route(board_address: &str, suffix: &str) -> Result<(String, String, String), KanbusError> {
    let (tenant, project) = parse_board_address(board_address)?;
    let route = format!(
        "/{}/{}/api/{suffix}",
        encode_path_segment(&tenant),
        encode_path_segment(&project)
    );
    Ok((tenant, project, route))
}

/// Create a board in a tenant. Returns the line to print.
pub fn create_cloud_board(
    environment: &CloudEnvironment,
    deployment_address: &str,
    board_address: &str,
    project_key: &str,
) -> Result<String, KanbusError> {
    let (tenant, project, route) = board_route(board_address, "config")?;
    let mut configuration = crate::config::default_project_configuration();
    configuration.project_key = project_key.to_string();
    let configuration_text = serde_yaml::to_string(&configuration)
        .map_err(|error| operation_failure(error.to_string()))?;
    let (deployment, mut session) = authenticated_session(environment, deployment_address)?;
    send_authenticated_request(
        environment,
        &deployment,
        &mut session,
        "PUT",
        &route,
        &[("x-operation-id", uuid::Uuid::new_v4().to_string())],
        Some(&json!({"configuration": configuration_text})),
    )?;
    Ok(format!(
        "Created board {tenant}/{project} with key {project_key}."
    ))
}

/// List a board's members. Returns the lines to print.
pub fn list_cloud_board_members(
    environment: &CloudEnvironment,
    deployment_address: &str,
    board_address: &str,
) -> Result<String, KanbusError> {
    let (_, _, route) = board_route(board_address, "members")?;
    let (deployment, mut session) = authenticated_session(environment, deployment_address)?;
    let answer = send_authenticated_request(
        environment,
        &deployment,
        &mut session,
        "GET",
        &route,
        &[],
        None,
    )?;
    let members = answer
        .get("members")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if members.is_empty() {
        return Ok("This board has no members.".to_string());
    }
    let lines: Vec<String> = members
        .iter()
        .map(|member| {
            let text = |field: &str| member.get(field).and_then(Value::as_str);
            let identity = text("email")
                .or_else(|| text("subject"))
                .unwrap_or("unknown");
            format!(
                "{} ({}) {identity}",
                text("handle").unwrap_or("unknown"),
                text("role").unwrap_or("unknown")
            )
        })
        .collect();
    Ok(lines.join("\n"))
}

/// Add a member to a board, or change their role. Returns the line to print.
pub fn add_cloud_board_member(
    environment: &CloudEnvironment,
    deployment_address: &str,
    board_address: &str,
    member_identity: &str,
    role: &str,
    handle: Option<&str>,
) -> Result<String, KanbusError> {
    let (tenant, project, route) = board_route(
        board_address,
        &format!("members/{}", encode_path_segment(member_identity)),
    )?;
    let mut body = json!({"role": role});
    if let Some(handle) = handle {
        body["handle"] = json!(handle);
    }
    let (deployment, mut session) = authenticated_session(environment, deployment_address)?;
    send_authenticated_request(
        environment,
        &deployment,
        &mut session,
        "PUT",
        &route,
        &[],
        Some(&body),
    )?;
    Ok(format!(
        "Added {member_identity} to {tenant}/{project} as {role}."
    ))
}

/// Remove a member from a board. Returns the line to print.
pub fn remove_cloud_board_member(
    environment: &CloudEnvironment,
    deployment_address: &str,
    board_address: &str,
    member_identity: &str,
) -> Result<String, KanbusError> {
    let (tenant, project, route) = board_route(
        board_address,
        &format!("members/{}", encode_path_segment(member_identity)),
    )?;
    let (deployment, mut session) = authenticated_session(environment, deployment_address)?;
    send_authenticated_request(
        environment,
        &deployment,
        &mut session,
        "DELETE",
        &route,
        &[],
        None,
    )?;
    Ok(format!(
        "Removed {member_identity} from {tenant}/{project}."
    ))
}
