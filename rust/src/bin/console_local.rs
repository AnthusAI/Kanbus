//! Local HTTP server for the console backend.

use std::collections::HashMap;
use std::convert::Infallible;
use std::io::{self, IsTerminal, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::Path as StdPath;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::time::Duration;

use axum::body::Body;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, FromRequestParts, Path as AxumPath, Query, RawPathParams, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::middleware::{from_fn, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::{get, post};
use axum::Json;
use axum::Router;
use futures_util::stream;
use futures_util::stream::BoxStream;
use futures_util::Stream;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tower_http::cors::{Any, CorsLayer};

use kanbus::agent_assignment::{change_issue_assignment, AssignmentChoice};
use kanbus::console_backend::{find_issue_matches, ConsoleSnapshot, FileStore};
use kanbus::console_snapshot_feed::SnapshotFeedRegistry;
use kanbus::console_standup::{generate_standup_report, StandupGenerateRequest};
use kanbus::console_ui_state::{load_state, save_state, state_path, ConsoleUiState};
use kanbus::console_wiki::{
    create_page, delete_page, get_page, list_pages, rename_page, render_page, update_page,
    WikiCreateRequest, WikiRenameRequest, WikiRenderRequestPayload, WikiServiceError,
    WikiUpdateRequest,
};
use kanbus::error::KanbusError;
use kanbus::event_history::{load_issue_events, EventRecord};
use kanbus::file_io::{detect_repairable_project_issues, repair_project_structure};
use kanbus::gossip::{run_gossip_bridge, GossipEnvelope};
use kanbus::issue_comment::add_comment;
use kanbus::issue_update::update_issue;
use kanbus::models::IssueData;
use kanbus::notification_events::{NotificationEvent, UiControlAction};
use kanbus::router::{issue_awaiting_agent_reply, read_shared_router_events};
use kanbus::users::get_current_user;

#[cfg(feature = "embed-assets")]
use rust_embed::RustEmbed;

#[cfg(feature = "embed-assets")]
#[derive(RustEmbed)]
#[folder = "embedded_assets/console"]
struct EmbeddedAssets;

#[derive(Clone)]
struct AppState {
    base_root: PathBuf,
    assets_root: PathBuf,
    multi_tenant: bool,
    assets_root_explicit: bool,
    telemetry_tx: broadcast::Sender<String>,
    telemetry_log: Option<Arc<StdMutex<std::fs::File>>>,
    /// The local single-tenant bridge never publishes into tenant sessions.
    notification_tx: broadcast::Sender<NotificationEvent>,
    snapshot_feeds: SnapshotFeedRegistry,
    tenant_notifications: Arc<tokio::sync::Mutex<HashMap<(String, String), NotificationSession>>>,
    /// Cache of the last URL route pushed to clients, for CLI query commands.
    ui_state: Arc<tokio::sync::RwLock<ConsoleUiState>>,
}

#[derive(Clone)]
struct NotificationSession {
    root: PathBuf,
    persistence_boundary: Option<PathBuf>,
    notification_tx: broadcast::Sender<NotificationEvent>,
    ui_state: Arc<tokio::sync::RwLock<ConsoleUiState>>,
}

fn single_notification_session(state: &AppState) -> NotificationSession {
    NotificationSession {
        root: state.base_root.clone(),
        persistence_boundary: None,
        notification_tx: state.notification_tx.clone(),
        ui_state: state.ui_state.clone(),
    }
}

fn validate_tenant_state_path(
    root: &Path,
    boundary: &Path,
    trusted_base_root: &Path,
) -> Result<(), KanbusError> {
    let invalid_path = || {
        KanbusError::IssueOperation(
            "console state path must remain inside selected tenant root".into(),
        )
    };
    let trusted_base_root = trusted_base_root
        .canonicalize()
        .map_err(|error| KanbusError::Io(error.to_string()))?;
    if !root.starts_with(&trusted_base_root) {
        return Err(invalid_path());
    }
    let path = state_path(root)?;
    if !path.starts_with(&trusted_base_root) || !path.starts_with(boundary) {
        return Err(invalid_path());
    }
    let relative = path
        .strip_prefix(&trusted_base_root)
        .map_err(|_| invalid_path())?;
    let mut current = trusted_base_root.clone();
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(invalid_path());
        };
        let mut selected = None;
        for entry in
            std::fs::read_dir(&current).map_err(|error| KanbusError::Io(error.to_string()))?
        {
            let entry = entry.map_err(|error| KanbusError::Io(error.to_string()))?;
            if entry.file_name() == name {
                selected = Some(entry);
                break;
            }
        }
        let Some(entry) = selected else {
            return Ok(());
        };
        current = entry
            .path()
            .canonicalize()
            .map_err(|error| KanbusError::Io(error.to_string()))?;
        if !current.starts_with(&trusted_base_root)
            || (!current.starts_with(boundary) && !boundary.starts_with(&current))
        {
            return Err(invalid_path());
        }
    }
    Ok(())
}

/// Resolve notification state only from validated route parameters. Local
/// authorization remains the loopback write guard; this is not a user ACL.
async fn notification_session(
    state: &AppState,
    TenantSelection(selection): TenantSelection,
) -> Result<NotificationSession, ConsoleApiError> {
    if !state.multi_tenant {
        return Ok(single_notification_session(state));
    }
    let tenant = selection.ok_or_else(|| {
        ConsoleApiError::new(
            StatusCode::BAD_REQUEST,
            "multi-tenant mode requires /:account/:project",
        )
    })?;
    let mut sessions = state.tenant_notifications.lock().await;
    if let Some(session) = sessions.get(&tenant) {
        return Ok(session.clone());
    }
    let base = state.base_root.clone();
    let (account, project) = tenant.clone();
    let (root, ui_state) = run_blocking(move || {
        let root = FileStore::locate_existing_tenant_root(&base, &account, &project)
            .filter(|root| root.join(".kanbus.yml").is_file())
            .ok_or_else(|| {
                ConsoleApiError::new(StatusCode::NOT_FOUND, "tenant project not found")
            })?;
        let canonical_root = root
            .canonicalize()
            .map_err(|error| ConsoleApiError::new(StatusCode::FORBIDDEN, error.to_string()))?;
        let expected_root = base
            .canonicalize()
            .map_err(|error| ConsoleApiError::new(StatusCode::FORBIDDEN, error.to_string()))?
            .join(account)
            .join(project);
        if canonical_root != expected_root {
            return Err(ConsoleApiError::new(
                StatusCode::FORBIDDEN,
                "tenant root must not alias another directory",
            ));
        }
        validate_tenant_state_path(&canonical_root, &canonical_root, &base)
            .map_err(|error| ConsoleApiError::new(StatusCode::FORBIDDEN, error.to_string()))?;
        let ui_state = load_state(&canonical_root)?;
        Ok((canonical_root, ui_state))
    })
    .await?;
    let (notification_tx, _) = broadcast::channel(256);
    let session = NotificationSession {
        persistence_boundary: Some(root.clone()),
        root,
        notification_tx,
        ui_state: Arc::new(tokio::sync::RwLock::new(ui_state)),
    };
    sessions.insert(tenant, session.clone());
    Ok(session)
}

#[derive(Debug, Deserialize)]
struct IssueEventsQuery {
    limit: Option<usize>,
    before: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WikiPathQuery {
    path: String,
}

#[derive(Debug, Serialize)]
struct IssueEventsResponse {
    issue_id: String,
    events: Vec<EventRecord>,
    next_before: Option<String>,
}

#[tokio::main]
async fn main() {
    std::env::set_var("KANBUS_DAEMON", "0");
    let trace = |msg: &str| {
        let _ = std::io::stderr().flush();
        eprintln!("[kbsc] {}", msg);
        let _ = std::io::stderr().flush();
        if let Some(trace_path) = std::env::var_os("KBSC_TRACE_FILE") {
            let _ = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(trace_path)
                .and_then(|mut f| {
                    use std::io::Write;
                    writeln!(f, "{}", msg).and_then(|_| f.sync_all())
                });
        }
    };
    kanbus::gossip::enable_console_realtime_publishing();
    trace("entry");
    let repo_root = resolve_repo_root();
    trace(&format!("repo_root: {}", repo_root.display()));
    let root_override = std::env::var("CONSOLE_ROOT").ok().map(PathBuf::from);
    let data_root = std::env::var("CONSOLE_DATA_ROOT")
        .ok()
        .map(PathBuf::from)
        .or_else(|| root_override.clone())
        .unwrap_or_else(|| repo_root.clone());
    kanbus::config_loader::load_repository_environment(&data_root);
    trace("checking project structure");
    maybe_prompt_project_repair(&data_root);
    trace("loading config");
    let (bind_ip, bind_host) = match resolve_bind_host(std::env::var("CONSOLE_HOST").ok()) {
        Ok(resolved) => resolved,
        Err(message) => {
            eprintln!("Error: {message}");
            let _ = std::io::stderr().flush();
            std::process::exit(1);
        }
    };

    let config_port = match FileStore::new(&data_root).load_config() {
        Ok(cfg) => {
            if let Some(port) = cfg.console_port {
                eprintln!("Loaded console_port from config: {}", port);
                Some(port)
            } else {
                eprintln!("No console_port specified in config, using default");
                None
            }
        }
        Err(e) => {
            eprintln!("Error: Failed to load project config: {}", e);
            let _ = std::io::stderr().flush();
            std::process::exit(1);
        }
    };

    let desired_port = std::env::var("CONSOLE_PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .or(config_port)
        .unwrap_or(5174);

    let assets_root_explicit = std::env::var("CONSOLE_ASSETS_ROOT").is_ok();
    let assets_root = std::env::var("CONSOLE_ASSETS_ROOT")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            root_override
                .clone()
                .map(|root| root.join("apps/console/dist"))
        })
        .or_else(|| {
            let kanbus_dist = repo_root.join("apps/console/dist");
            if kanbus_dist.exists() {
                Some(kanbus_dist)
            } else {
                None
            }
        })
        .unwrap_or_else(|| repo_root.join("apps/console/dist"));

    let multi_tenant = std::env::var("CONSOLE_TENANT_MODE")
        .map(|value| value == "multi")
        .unwrap_or(false);

    let (telemetry_tx, _) = broadcast::channel(256);
    let (notification_tx, _) = broadcast::channel::<NotificationEvent>(256);
    let telemetry_log = open_telemetry_log(&repo_root);

    trace("loading UI state");
    let state_file_path = state_path(&data_root).unwrap_or_else(|_| {
        data_root
            .join(".kanbus")
            .join(".cache")
            .join("console_state.json")
    });
    let initial_ui_state = load_state(&data_root).unwrap_or_default();
    eprintln!("Console UI state loaded from {}", state_file_path.display());

    let state = AppState {
        base_root: data_root.clone(),
        assets_root: assets_root.clone(),
        multi_tenant,
        assets_root_explicit,
        telemetry_tx,
        telemetry_log,
        notification_tx,
        snapshot_feeds: SnapshotFeedRegistry::new(),
        tenant_notifications: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        ui_state: Arc::new(tokio::sync::RwLock::new(initial_ui_state)),
    };
    let _assets_root = state.assets_root.clone();

    let app = Router::new()
        .merge(store_api_routes())
        .nest("/:account/:project", store_api_routes())
        .merge(tenant_api_routes())
        .nest("/:account/:project", tenant_api_routes())
        .route("/assets/*path", get(get_public_asset))
        .route("/api/render/d2", post(post_render_d2))
        .route("/", get(get_index_root))
        .route("/initiatives/", get(get_index_root))
        .route("/epics/", get(get_index_root))
        .route("/issues/", get(get_index_root))
        .route("/issues/:parent/all", get(get_index_root))
        .route("/issues/:id", get(get_index_root))
        .route("/issues/:parent/:id", get(get_index_root))
        .route("/index.html", get(get_index_root))
        .route("/favicon.ico", get(get_favicon))
        .route("/:account/:project/", get(get_index))
        .route("/:account/:project/initiatives/", get(get_index))
        .route("/:account/:project/epics/", get(get_index))
        .route("/:account/:project/issues/", get(get_index))
        .route("/:account/:project/issues/:parent/all", get(get_index))
        .route("/:account/:project/issues/:id", get(get_index))
        .route("/:account/:project/issues/:parent/:id", get(get_index))
        .route("/:account/:project/*path", get(get_asset))
        .fallback(get(get_asset_root));

    start_gossip_bridge(state.clone());

    let app = apply_request_guards(app.with_state(state));
    let app = match development_origin() {
        Some(origin) => app.layer(
            CorsLayer::new()
                .allow_origin(origin)
                .allow_methods(Any)
                .allow_headers(Any),
        ),
        None => app,
    };
    eprintln!(
        "[kbsc] startup repo_root={} data_root={} requested_port={} host={}",
        repo_root.display(),
        data_root.display(),
        desired_port,
        bind_host
    );
    eprintln!("[kbsc] binding port...");
    let _ = std::io::stderr().flush();
    let (listener, port) = acquire_listener(bind_ip, desired_port).await;
    eprintln!(
        "[kbsc] bound_port={} (requested_port={})",
        port, desired_port
    );

    #[cfg(feature = "embed-assets")]
    println!("Console backend listening on http://{bind_host}:{port} (embedded assets)");
    #[cfg(not(feature = "embed-assets"))]
    {
        if !assets_root.exists() {
            eprintln!("\nNote: Console UI assets not found at {:?}", assets_root);
            eprintln!("The API will work, but the web UI won't load.");
            eprintln!("\nTo use the web UI:");
            eprintln!("Install the official release with embedded assets: cargo install kanbus --bin kbsc\n");
        }
        println!(
            "Console backend listening on http://{bind_host}:{port} (filesystem assets at {:?})",
            assets_root
        );
    }

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server failure");
}

fn store_api_routes() -> Router<AppState> {
    Router::new()
        .route("/api/config", get(get_config))
        .route("/api/issues", get(get_issues))
        .route("/api/now", get(get_now))
        .route("/api/standup", post(post_standup))
        .route("/api/issues/:id", get(get_issue))
        .route("/api/issues/:id/comments", post(post_issue_comment))
        .route("/api/issues/:id/status", post(post_issue_status))
        .route("/api/issues/:id/assignment", post(post_issue_assignment))
        .route("/api/issues/:id/events", get(get_issue_events))
        .route("/api/events", get(get_events))
        .route(
            "/api/wiki/page",
            get(get_wiki_page)
                .post(post_wiki_page)
                .put(put_wiki_page)
                .delete(delete_wiki_page),
        )
        .route("/api/wiki/pages", get(get_wiki_pages))
        .route("/api/wiki/rename", post(post_wiki_rename))
        .route("/api/wiki/render", post(post_wiki_render))
}

/// Routes served identically at the root and under `/:account/:project`.
///
/// Handlers take a `TenantSelection` and keep working at the root in
/// multi-tenant mode for public bootstrap and telemetry routes. Notification
/// routes require a tenant session in multi-tenant mode.
fn tenant_api_routes() -> Router<AppState> {
    Router::new()
        .route("/api/ui-state", get(get_ui_state))
        .route("/api/events/realtime", get(get_realtime_events))
        .route("/api/realtime/bootstrap", get(get_realtime_bootstrap))
        .route("/api/auth/bootstrap", get(get_auth_bootstrap))
        .route("/api/notifications", post(post_notification))
        .route("/api/telemetry/console", post(post_console_telemetry))
        .route(
            "/api/telemetry/console/events",
            get(get_console_telemetry_events),
        )
}

fn maybe_prompt_project_repair(root: &Path) {
    let plan = match detect_repairable_project_issues(root, true) {
        Ok(Some(plan)) => plan,
        Ok(None) => return,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };

    if let Err(error) = repair_project_structure(&plan) {
        eprintln!("Warning: could not repair project structure: {error}");
    }
}

const DEFAULT_BIND_HOST: &str = "0.0.0.0";
const LOOPBACK_BIND_HOST: &str = "127.0.0.1";

/// Resolve the interface `kbsc` binds from the `CONSOLE_HOST` value.
///
/// An unset or empty value binds every interface (`0.0.0.0`) so the console is
/// reachable from other devices on the local network. `localhost` means the
/// loopback address `127.0.0.1`. Any other value must be an IP address.
///
/// # Arguments
/// * `value` - The raw `CONSOLE_HOST` value, if set
///
/// # Returns
/// The parsed address and the host text used in startup messages.
///
/// # Errors
/// Returns a message naming the value when it is not an IP address or `localhost`.
fn resolve_bind_host(value: Option<String>) -> Result<(IpAddr, String), String> {
    let raw = value.unwrap_or_default();
    let candidate = raw.trim();
    if candidate.is_empty() {
        return Ok((
            DEFAULT_BIND_HOST.parse().expect("valid default ip"),
            DEFAULT_BIND_HOST.to_string(),
        ));
    }
    if candidate.eq_ignore_ascii_case("localhost") {
        return Ok((
            LOOPBACK_BIND_HOST.parse().expect("valid loopback ip"),
            LOOPBACK_BIND_HOST.to_string(),
        ));
    }
    match candidate.parse::<IpAddr>() {
        Ok(ip) => Ok((ip, candidate.to_string())),
        Err(_) => Err(format!(
            "CONSOLE_HOST '{candidate}' is not a valid IP address or 'localhost'"
        )),
    }
}

async fn acquire_listener(bind_ip: IpAddr, desired_port: u16) -> (tokio::net::TcpListener, u16) {
    let initial_addr = SocketAddr::from((bind_ip, desired_port));
    match tokio::net::TcpListener::bind(initial_addr).await {
        Ok(listener) => (listener, desired_port),
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            let action = match determine_port_conflict_action(
                desired_port,
                terminal_is_interactive(),
                prompt_for_fallback_port,
            ) {
                Ok(action) => action,
                Err(message) => exit_with_port_error(desired_port, &message),
            };
            match action {
                PortConflictAction::RetryWithFallback(fallback_port) => {
                    let fallback_addr = SocketAddr::from((bind_ip, fallback_port));
                    match tokio::net::TcpListener::bind(fallback_addr).await {
                        Ok(listener) => (listener, fallback_port),
                        Err(fallback_error) => exit_with_port_error(
                            desired_port,
                            &format!(
                                "Port {desired_port} is in use and fallback port {fallback_port} failed: {fallback_error}"
                            ),
                        ),
                    }
                }
                PortConflictAction::Exit { message } => {
                    exit_with_port_error(desired_port, &message)
                }
            }
        }
        Err(error) => exit_with_port_error(desired_port, &format!("Failed to bind: {error}")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PortConflictAction {
    RetryWithFallback(u16),
    Exit { message: String },
}

fn terminal_is_interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

fn prompt_for_fallback_port(desired_port: u16, fallback_port: u16) -> bool {
    eprint!(
        "Console port {desired_port} is already in use. Try port {fallback_port} instead? [y/N] "
    );
    std::io::stderr().flush().ok();
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).ok();
    matches!(input.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

fn determine_port_conflict_action<F>(
    desired_port: u16,
    interactive: bool,
    prompt_accepts_fallback: F,
) -> Result<PortConflictAction, String>
where
    F: FnOnce(u16, u16) -> bool,
{
    let fallback_port = desired_port
        .checked_add(1)
        .ok_or_else(|| "No valid fallback port is available.".to_string())?;

    if !interactive {
        return Ok(PortConflictAction::Exit {
            message: format!(
                "Port {desired_port} is in use. Non-interactive mode will not auto-select another port. \
                 Re-run with CONSOLE_PORT={fallback_port} or free the requested port."
            ),
        });
    }

    if prompt_accepts_fallback(desired_port, fallback_port) {
        Ok(PortConflictAction::RetryWithFallback(fallback_port))
    } else {
        Ok(PortConflictAction::Exit {
            message: format!("Port {desired_port} is in use. Start aborted by user."),
        })
    }
}

fn exit_with_port_error(port: u16, message: &str) -> ! {
    eprintln!("{message} (requested port: {port})");
    std::process::exit(1);
}

#[derive(Debug)]
struct ConsoleApiError {
    status: StatusCode,
    message: String,
}

impl ConsoleApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl From<KanbusError> for ConsoleApiError {
    fn from(error: KanbusError) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
    }
}

impl IntoResponse for ConsoleApiError {
    fn into_response(self) -> Response {
        error_response(self.message, self.status)
    }
}

async fn run_blocking<T, F>(task: F) -> Result<T, ConsoleApiError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, ConsoleApiError> + Send + 'static,
{
    tokio::task::spawn_blocking(task).await.map_err(|error| {
        ConsoleApiError::new(StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
    })?
}

async fn build_snapshot_off_runtime(store: FileStore) -> Result<ConsoleSnapshot, ConsoleApiError> {
    run_blocking(move || Ok(store.build_snapshot()?)).await
}

fn resolve_single_issue<'snapshot>(
    snapshot: &'snapshot ConsoleSnapshot,
    identifier: &str,
) -> Result<&'snapshot IssueData, ConsoleApiError> {
    let matches = find_issue_matches(&snapshot.issues, identifier, &snapshot.config.project_key);
    match matches.as_slice() {
        [] => Err(ConsoleApiError::new(
            StatusCode::NOT_FOUND,
            "issue not found",
        )),
        [issue] => Ok(issue),
        _ => Err(ConsoleApiError::new(
            StatusCode::BAD_REQUEST,
            "issue id is ambiguous",
        )),
    }
}

async fn named_path_parameters(parts: &mut Parts, state: &AppState) -> HashMap<String, String> {
    AxumPath::<HashMap<String, String>>::from_request_parts(parts, state)
        .await
        .map(|AxumPath(parameters)| parameters)
        .unwrap_or_default()
}

/// The tenant a request addresses: `Some((account, project))` on
/// `/:account/:project` routes and `None` on root routes.
struct TenantSelection(Option<(String, String)>);

#[axum::async_trait]
impl FromRequestParts<AppState> for TenantSelection {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let mut parameters = named_path_parameters(parts, state).await;
        match (parameters.remove("account"), parameters.remove("project")) {
            (Some(account), Some(project)) => {
                if !FileStore::is_valid_tenant_segment(&account)
                    || !FileStore::is_valid_tenant_segment(&project)
                {
                    return Err(error_response(
                        "invalid tenant path segment",
                        StatusCode::BAD_REQUEST,
                    ));
                }
                Ok(Self(Some((account, project))))
            }
            _ => Ok(Self(None)),
        }
    }
}

async fn resolve_store(
    state: &AppState,
    TenantSelection(selection): TenantSelection,
) -> Result<FileStore, ConsoleApiError> {
    match selection {
        Some((account, project)) => {
            let state = state.clone();
            run_blocking(move || Ok(store_for(&state, &account, &project))).await
        }
        None => store_for_root(state).ok_or_else(|| {
            ConsoleApiError::new(
                StatusCode::BAD_REQUEST,
                "multi-tenant mode requires /:account/:project",
            )
        }),
    }
}

struct IssueIdentifierPath(String);

#[axum::async_trait]
impl FromRequestParts<AppState> for IssueIdentifierPath {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        named_path_parameters(parts, state)
            .await
            .remove("id")
            .map(Self)
            .ok_or_else(|| error_response("missing issue id", StatusCode::BAD_REQUEST))
    }
}

async fn get_config(
    State(state): State<AppState>,
    selection: TenantSelection,
) -> Result<Response, ConsoleApiError> {
    let store = resolve_store(&state, selection).await?;
    let snapshot = build_snapshot_off_runtime(store).await?;
    Ok(Json(snapshot.config).into_response())
}

async fn get_issues(
    State(state): State<AppState>,
    selection: TenantSelection,
) -> Result<Response, ConsoleApiError> {
    let store = resolve_store(&state, selection).await?;
    let snapshot = build_snapshot_off_runtime(store).await?;
    Ok(Json(snapshot.issues).into_response())
}

async fn get_now(State(state): State<AppState>, selection: TenantSelection) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => now_snapshot_response(store).await,
        Err(error) => error.into_response(),
    }
}

async fn now_snapshot_response(store: FileStore) -> Response {
    let result = tokio::task::spawn_blocking(move || {
        store.ensure_right_now_summaries()?;
        store.build_snapshot()
    })
    .await;
    match result {
        Ok(Ok(snapshot)) => Json(snapshot.issues).into_response(),
        Ok(Err(error)) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
        Err(error) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn post_standup(
    State(state): State<AppState>,
    selection: TenantSelection,
    Json(payload): Json<StandupGenerateRequest>,
) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => standup_response(store, payload).await,
        Err(error) => error.into_response(),
    }
}

async fn standup_response(store: FileStore, payload: StandupGenerateRequest) -> Response {
    let result =
        tokio::task::spawn_blocking(move || generate_standup_report(&store, &payload)).await;
    match result {
        Ok(Ok(response)) => Json(response).into_response(),
        Ok(Err(error)) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
        Err(error) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_issue(
    State(state): State<AppState>,
    selection: TenantSelection,
    IssueIdentifierPath(id): IssueIdentifierPath,
) -> Result<Json<IssueData>, ConsoleApiError> {
    let store = resolve_store(&state, selection).await?;
    let snapshot = build_snapshot_off_runtime(store).await?;
    let issue = resolve_single_issue(&snapshot, &id)?;
    Ok(Json(issue.clone()))
}

const CONSOLE_REQUEST_HEADER: &str = "x-kanbus-console";
const TELEMETRY_BEACON_PATH_SUFFIX: &str = "/api/telemetry/console";

fn development_origin() -> Option<axum::http::HeaderValue> {
    std::env::var("CONSOLE_DEV_ORIGIN")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse().ok())
}

fn origin_matches_host_or_development_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(axum::http::header::ORIGIN) else {
        return true;
    };
    let Ok(origin) = origin.to_str() else {
        return false;
    };
    if let Some(development_origin) = development_origin() {
        if development_origin.to_str().ok() == Some(origin) {
            return true;
        }
    }
    let origin_authority = origin
        .split_once("://")
        .map(|(_, authority)| authority)
        .unwrap_or(origin);
    headers
        .get(axum::http::header::HOST)
        .and_then(|host| host.to_str().ok())
        .map(|host| host == origin_authority)
        .unwrap_or(false)
}

fn apply_request_guards(app: Router) -> Router {
    app.route_layer(from_fn(reject_invalid_tenant_segments))
        .layer(from_fn(guard_mutating_requests))
}

async fn guard_mutating_requests(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    if matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    ) {
        return next.run(request).await;
    }
    if let Some(refused) = require_loopback(addr) {
        return refused;
    }
    if !origin_matches_host_or_development_origin(request.headers()) {
        return error_response("cross-origin writes are not allowed", StatusCode::FORBIDDEN);
    }
    let is_beacon_route = request.uri().path().ends_with(TELEMETRY_BEACON_PATH_SUFFIX);
    if !is_beacon_route && !request.headers().contains_key(CONSOLE_REQUEST_HEADER) {
        return error_response(
            "missing X-Kanbus-Console request header",
            StatusCode::FORBIDDEN,
        );
    }
    next.run(request).await
}

async fn reject_invalid_tenant_segments(
    params: RawPathParams,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    for (name, value) in &params {
        if (name == "account" || name == "project") && !FileStore::is_valid_tenant_segment(value) {
            return error_response("invalid tenant path segment", StatusCode::BAD_REQUEST);
        }
    }
    next.run(request).await
}

/// Writes (comments, status changes, assignments) are refused from anything
/// but a loopback peer address. By default `kbsc` listens on every interface
/// (`CONSOLE_HOST` unset means `0.0.0.0`), so other devices on the network can
/// read the board; there is no per-user authentication, so a remote write
/// would be anonymous and unauthorized. A loopback caller is treated as the
/// operator's own shell.
fn require_loopback(addr: SocketAddr) -> Option<Response> {
    if addr.ip().is_loopback() {
        return None;
    }
    Some(error_response(
        "writes are only allowed from localhost",
        StatusCode::FORBIDDEN,
    ))
}

#[derive(Debug, Deserialize)]
struct IssueCommentRequest {
    text: String,
}

#[derive(Debug, Serialize)]
struct IssueCommentResponse {
    issue: IssueData,
    resumed: bool,
}

#[derive(Debug, Deserialize)]
struct IssueStatusRequest {
    status: String,
}

#[derive(Debug, Serialize)]
struct IssueStatusResponse {
    issue: IssueData,
}

/// Either a routing assignment to set or an explicit request to clear it.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum IssueAssignmentRequest {
    Set { kind: String, name: String },
    Clear { clear: bool },
}

#[derive(Debug, Serialize)]
struct IssueAssignmentResponse {
    issue: IssueData,
}

/// The router treats a status of "open" as the ready-to-run queue. Requeuing
/// here after a human reply must land on that same status so the router's
/// resume logic (`pending_reply_plan`) picks the saved session back up,
/// rather than "in_progress", which never re-enters scheduling.
const ROUTER_READY_STATUS: &str = "open";

/// Move a package back to the router's ready queue after a human reply.
///
/// A blocked package's workflow does not allow "blocked" -> "open" directly
/// (see `.kanbus.yml`'s default workflow); it must pass through
/// "in_progress" first, the same two-hop path an operator uses by hand.
/// A package that was awaiting reply from some other status (already
/// "in_progress") reaches "open" directly.
fn requeue_to_ready(root: &Path, identifier: &str) -> Result<(), KanbusError> {
    match set_status(root, identifier, ROUTER_READY_STATUS) {
        Ok(()) => Ok(()),
        Err(KanbusError::InvalidTransition(_)) => {
            set_status(root, identifier, "in_progress")?;
            set_status(root, identifier, ROUTER_READY_STATUS)
        }
        Err(error) => Err(error),
    }
}

fn set_status(root: &Path, identifier: &str, status: &str) -> Result<(), KanbusError> {
    update_issue(
        root,
        identifier,
        None,
        None,
        Some(status),
        None,
        None,
        false,
        true,
        &[],
        &[],
        None,
        None,
        None,
        None,
    )?;
    Ok(())
}

async fn issue_comment_response(store: FileStore, id: String, text: String) -> Response {
    let text = text.trim().to_string();
    if text.is_empty() {
        return error_response("comment text is required", StatusCode::BAD_REQUEST);
    }
    let result =
        tokio::task::spawn_blocking(move || -> Result<IssueCommentResponse, KanbusError> {
            let snapshot = store.build_snapshot()?;
            let matches = find_issue_matches(&snapshot.issues, &id, &snapshot.config.project_key);
            if matches.is_empty() {
                return Err(KanbusError::IssueOperation("issue not found".to_string()));
            }
            if matches.len() > 1 {
                return Err(KanbusError::IssueOperation(
                    "issue id is ambiguous".to_string(),
                ));
            }
            let identifier = matches[0].identifier.clone();
            let project_dir = crate_project_dir(store.root())?;
            let was_awaiting_reply = issue_awaiting_agent_reply(&project_dir, &identifier);
            let author = get_current_user();
            add_comment(store.root(), &identifier, &author, &text, None)?;
            if was_awaiting_reply {
                requeue_to_ready(store.root(), &identifier)?;
            }
            let refreshed = store.build_snapshot()?;
            let issue = refreshed
                .issues
                .into_iter()
                .find(|item| item.identifier == identifier)
                .ok_or_else(|| {
                    KanbusError::IssueOperation("issue not found after write".to_string())
                })?;
            Ok(IssueCommentResponse {
                issue,
                resumed: was_awaiting_reply,
            })
        })
        .await;
    match result {
        Ok(Ok(response)) => Json(response).into_response(),
        Ok(Err(error)) => error_response(error.to_string(), StatusCode::BAD_REQUEST),
        Err(error) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn issue_status_response(store: FileStore, id: String, status: String) -> Response {
    let status = status.trim().to_string();
    if status.is_empty() {
        return error_response("status is required", StatusCode::BAD_REQUEST);
    }
    let result =
        tokio::task::spawn_blocking(move || -> Result<IssueStatusResponse, KanbusError> {
            let snapshot = store.build_snapshot()?;
            let matches = find_issue_matches(&snapshot.issues, &id, &snapshot.config.project_key);
            if matches.is_empty() {
                return Err(KanbusError::IssueOperation("issue not found".to_string()));
            }
            if matches.len() > 1 {
                return Err(KanbusError::IssueOperation(
                    "issue id is ambiguous".to_string(),
                ));
            }
            let identifier = matches[0].identifier.clone();
            set_status(store.root(), &identifier, &status)?;
            let refreshed = store.build_snapshot()?;
            let issue = refreshed
                .issues
                .into_iter()
                .find(|item| item.identifier == identifier)
                .ok_or_else(|| {
                    KanbusError::IssueOperation("issue not found after write".to_string())
                })?;
            Ok(IssueStatusResponse { issue })
        })
        .await;
    match result {
        Ok(Ok(response)) => Json(response).into_response(),
        Ok(Err(error)) => error_response(error.to_string(), StatusCode::BAD_REQUEST),
        Err(error) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn issue_assignment_response(
    store: FileStore,
    id: String,
    request: IssueAssignmentRequest,
) -> Response {
    if matches!(request, IssueAssignmentRequest::Clear { clear: false }) {
        return error_response("clear must be true", StatusCode::BAD_REQUEST);
    }
    let result =
        tokio::task::spawn_blocking(move || -> Result<IssueAssignmentResponse, KanbusError> {
            let snapshot = store.build_snapshot()?;
            let matches = find_issue_matches(&snapshot.issues, &id, &snapshot.config.project_key);
            if matches.is_empty() {
                return Err(KanbusError::IssueOperation("issue not found".to_string()));
            }
            if matches.len() > 1 {
                return Err(KanbusError::IssueOperation(
                    "issue id is ambiguous".to_string(),
                ));
            }
            let identifier = matches[0].identifier.clone();
            let choice = match &request {
                IssueAssignmentRequest::Set { kind, name } => Some(AssignmentChoice {
                    kind: kind.as_str(),
                    name: name.as_str(),
                }),
                IssueAssignmentRequest::Clear { .. } => None,
            };
            change_issue_assignment(store.root(), &identifier, choice)?;
            let refreshed = store.build_snapshot()?;
            let issue = refreshed
                .issues
                .into_iter()
                .find(|item| item.identifier == identifier)
                .ok_or_else(|| {
                    KanbusError::IssueOperation("issue not found after write".to_string())
                })?;
            Ok(IssueAssignmentResponse { issue })
        })
        .await;
    match result {
        Ok(Ok(response)) => Json(response).into_response(),
        Ok(Err(error)) => error_response(error.to_string(), StatusCode::BAD_REQUEST),
        Err(error) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
    }
}

fn crate_project_dir(root: &Path) -> Result<PathBuf, KanbusError> {
    kanbus::file_io::load_project_directory(root)
}

async fn post_issue_comment(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<AppState>,
    selection: TenantSelection,
    IssueIdentifierPath(id): IssueIdentifierPath,
    Json(payload): Json<IssueCommentRequest>,
) -> Response {
    if let Some(refused) = require_loopback(addr) {
        return refused;
    }
    let store = match resolve_store(&state, selection).await {
        Ok(store) => store,
        Err(error) => return error.into_response(),
    };
    issue_comment_response(store, id, payload.text).await
}

async fn post_issue_status(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<AppState>,
    selection: TenantSelection,
    IssueIdentifierPath(id): IssueIdentifierPath,
    Json(payload): Json<IssueStatusRequest>,
) -> Response {
    if let Some(refused) = require_loopback(addr) {
        return refused;
    }
    let store = match resolve_store(&state, selection).await {
        Ok(store) => store,
        Err(error) => return error.into_response(),
    };
    issue_status_response(store, id, payload.status).await
}

async fn post_issue_assignment(
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(state): State<AppState>,
    selection: TenantSelection,
    IssueIdentifierPath(id): IssueIdentifierPath,
    Json(payload): Json<IssueAssignmentRequest>,
) -> Response {
    if let Some(refused) = require_loopback(addr) {
        return refused;
    }
    let store = match resolve_store(&state, selection).await {
        Ok(store) => store,
        Err(error) => return error.into_response(),
    };
    issue_assignment_response(store, id, payload).await
}

async fn get_issue_events(
    State(state): State<AppState>,
    selection: TenantSelection,
    IssueIdentifierPath(id): IssueIdentifierPath,
    Query(query): Query<IssueEventsQuery>,
) -> Result<Json<IssueEventsResponse>, ConsoleApiError> {
    let store = resolve_store(&state, selection).await?;
    run_blocking(move || {
        let snapshot = store.build_snapshot()?;
        let issue_id = resolve_single_issue(&snapshot, &id)?.identifier.clone();
        let project_dir = store.root().join(&snapshot.config.project_directory);
        let limit = query.limit.unwrap_or(50).clamp(1, 200);
        let (events, next_before) = load_console_issue_events(
            store.root(),
            &project_dir,
            &issue_id,
            query.before.as_deref(),
            limit,
        )?;
        Ok(IssueEventsResponse {
            issue_id,
            events,
            next_before,
        })
    })
    .await
    .map(Json)
}

/// Load canonical issue events and, on the newest page, durable agent turns
/// from the shared router-state branch.  Router-state is an availability
/// enhancement: a transient Git fetch failure must not hide canonical issue
/// history, which remains locally readable and is the console's fallback.
fn load_console_issue_events(
    root: &Path,
    project_dir: &Path,
    issue_id: &str,
    before: Option<&str>,
    limit: usize,
) -> Result<(Vec<EventRecord>, Option<String>), KanbusError> {
    let (mut events, next_before) = load_issue_events(project_dir, issue_id, before, limit)?;
    if before.is_some() {
        return Ok((events, next_before));
    }

    if let Ok(router_events) = read_shared_router_events(root) {
        merge_router_conversation_events(&mut events, router_events, issue_id, limit);
    }
    Ok((events, next_before))
}

fn merge_router_conversation_events(
    events: &mut Vec<EventRecord>,
    router_events: Vec<EventRecord>,
    issue_id: &str,
    limit: usize,
) {
    events.extend(router_events.into_iter().filter(|event| {
        event.issue_id == format!("router:{issue_id}")
            && matches!(
                event.event_type,
                kanbus::event_history::EventType::RouterConversation
            )
    }));
    events.sort_by(|left, right| {
        right
            .occurred_at
            .cmp(&left.occurred_at)
            .then_with(|| right.event_id.cmp(&left.event_id))
    });
    events.truncate(limit);
}

fn snapshot_event_stream(
    feeds: SnapshotFeedRegistry,
    store: FileStore,
) -> Sse<BoxStream<'static, Result<Event, Infallible>>> {
    let stream = stream::once(async move { feeds.subscribe(store).await })
        .flat_map(|subscription| {
            let initial = stream::once(async move {
                Ok::<Event, Infallible>(Event::default().data(subscription.current.json.clone()))
            });
            let changes =
                BroadcastStream::new(subscription.changes).filter_map(|received| async move {
                    received
                        .ok()
                        .map(|payload| Ok(Event::default().data(payload.json.clone())))
                });
            initial.chain(changes)
        })
        .boxed();
    Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text(": keep-alive"),
    )
}

async fn get_events(
    State(state): State<AppState>,
    selection: TenantSelection,
) -> Result<Sse<BoxStream<'static, Result<Event, Infallible>>>, ConsoleApiError> {
    let store = resolve_store(&state, selection).await?;
    Ok(snapshot_event_stream(state.snapshot_feeds.clone(), store))
}

async fn post_console_telemetry(
    State(state): State<AppState>,
    TenantSelection(selection): TenantSelection,
    body: Bytes,
) -> StatusCode {
    let message = build_telemetry_payload(parse_json_body(&body), selection);
    let _ = state.telemetry_tx.send(message);
    let _ = tokio::task::spawn_blocking(move || write_telemetry_log(&state, &body)).await;
    StatusCode::NO_CONTENT
}

async fn get_console_telemetry_events(
    State(state): State<AppState>,
    _selection: TenantSelection,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let receiver = state.telemetry_tx.subscribe();
    let stream = BroadcastStream::new(receiver).filter_map(|payload| async move {
        match payload {
            Ok(data) => Some(Ok(Event::default().data(data))),
            Err(_) => None,
        }
    });
    Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text(": keep-alive"),
    )
}

fn build_telemetry_payload(payload: JsonValue, tenant: Option<(String, String)>) -> String {
    let mut map = serde_json::Map::new();
    map.insert(
        "received_at".to_string(),
        JsonValue::String(chrono::Utc::now().to_rfc3339()),
    );
    if let Some((account, project)) = tenant {
        map.insert("account".to_string(), JsonValue::String(account));
        map.insert("project".to_string(), JsonValue::String(project));
    }
    if let JsonValue::Object(object) = payload {
        for (key, value) in object {
            map.insert(key, value);
        }
    } else {
        map.insert("payload".to_string(), payload);
    }
    JsonValue::Object(map).to_string()
}

async fn post_notification(
    State(state): State<AppState>,
    selection: TenantSelection,
    Json(event): Json<NotificationEvent>,
) -> Result<StatusCode, ConsoleApiError> {
    let trusted_base_root = state.base_root.clone();
    let session = notification_session(&state, selection).await?;
    update_ui_state_from_event(&session, &event, &trusted_base_root).await;
    let _ = session.notification_tx.send(event);
    Ok(StatusCode::OK)
}

async fn get_ui_state(
    State(state): State<AppState>,
    selection: TenantSelection,
) -> Result<axum::Json<ConsoleUiState>, ConsoleApiError> {
    let session = notification_session(&state, selection).await?;
    let ui_state = session.ui_state.read().await;
    Ok(axum::Json(ui_state.clone()))
}

/// Update the cached UI state when a relevant notification is received,
/// then persist to disk.
async fn update_ui_state_from_event(
    state: &NotificationSession,
    event: &NotificationEvent,
    trusted_base_root: &Path,
) {
    let mut changed = false;
    let mut ui_state = state.ui_state.write().await;
    match event {
        NotificationEvent::IssueFocused {
            issue_id,
            comment_id,
            ..
        } => {
            ui_state.focused_issue_id = Some(issue_id.clone());
            ui_state.focused_comment_id = comment_id.clone();
            changed = true;
        }
        NotificationEvent::UiControl { action } => match action {
            UiControlAction::ClearFocus => {
                ui_state.focused_issue_id = None;
                ui_state.focused_comment_id = None;
                changed = true;
            }
            UiControlAction::SetViewMode { mode } => {
                ui_state.view_mode = Some(mode.clone());
                changed = true;
            }
            UiControlAction::SetSearch { query } => {
                ui_state.search_query = if query.is_empty() {
                    None
                } else {
                    Some(query.clone())
                };
                changed = true;
            }
            _ => {}
        },
        _ => {}
    }
    if changed {
        let root = state.root.clone();
        let snapshot = ui_state.clone();
        let boundary = state.persistence_boundary.clone();
        let trusted_base_root = trusted_base_root.to_path_buf();
        match tokio::task::spawn_blocking(move || {
            if let Some(boundary) = boundary {
                validate_tenant_state_path(&root, &boundary, &trusted_base_root)?;
            }
            save_state(&root, &snapshot)
        })
        .await
        {
            Ok(Ok(())) => {}
            result => eprintln!("Warning: failed to persist console UI state: {result:?}"),
        }
    }
}

async fn get_realtime_events(
    State(state): State<AppState>,
    selection: TenantSelection,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ConsoleApiError> {
    let state = notification_session(&state, selection).await?;
    let receiver = state.notification_tx.subscribe();
    let replay_events: Vec<Result<Event, Infallible>> = {
        let ui_state = state.ui_state.read().await;
        let mut events = Vec::new();
        if let Some(ref issue_id) = ui_state.focused_issue_id {
            let notification = NotificationEvent::IssueFocused {
                issue_id: issue_id.clone(),
                user: None,
                comment_id: ui_state.focused_comment_id.clone(),
            };
            if let Ok(data) = serde_json::to_string(&notification) {
                events.push(Ok(Event::default().data(data)));
            }
        } else if ui_state.view_mode.is_some() || ui_state.search_query.is_some() {
            if let Some(ref mode) = ui_state.view_mode {
                let notification = NotificationEvent::UiControl {
                    action: UiControlAction::SetViewMode { mode: mode.clone() },
                };
                if let Ok(data) = serde_json::to_string(&notification) {
                    events.push(Ok(Event::default().data(data)));
                }
            }
            if let Some(ref query) = ui_state.search_query {
                let notification = NotificationEvent::UiControl {
                    action: UiControlAction::SetSearch {
                        query: query.clone(),
                    },
                };
                if let Ok(data) = serde_json::to_string(&notification) {
                    events.push(Ok(Event::default().data(data)));
                }
            }
        }
        events
    };

    let replay_stream = stream::iter(replay_events);
    let live_stream = BroadcastStream::new(receiver).filter_map(|event| async move {
        match event {
            Ok(notification) => match serde_json::to_string(&notification) {
                Ok(data) => Some(Ok(Event::default().data(data))),
                Err(_) => None,
            },
            Err(_) => None,
        }
    });
    let combined: BoxStream<Result<Event, Infallible>> = Box::pin(replay_stream.chain(live_stream));
    Ok(Sse::new(combined).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text(": keep-alive"),
    ))
}

#[derive(Debug, Serialize)]
struct AuthBootstrapResponse {
    mode: &'static str,
    cognito_domain_url: Option<String>,
    cognito_client_id: Option<String>,
    cognito_redirect_uri: Option<String>,
    cognito_logout_uri: Option<String>,
    cognito_issuer: Option<String>,
    identity_pool_id: Option<String>,
    tenant_account_claim_key: String,
    tenant_project_claim_key: String,
    account: Option<String>,
    project: Option<String>,
}

/// The local console intentionally uses its built-in SSE feed rather than an
/// MQTT broker.  Keeping this response shape identical to the cloud bootstrap
/// lets the shared web client select that transport without first logging a
/// spurious 404 and entering its error fallback.
#[derive(Debug, Serialize)]
struct RealtimeBootstrapResponse {
    mode: &'static str,
    region: &'static str,
    iot_endpoint: &'static str,
    topic: String,
    account: String,
    project: String,
}

async fn get_realtime_bootstrap(
    TenantSelection(selection): TenantSelection,
) -> Json<RealtimeBootstrapResponse> {
    let (account, project) = selection.unzip();
    Json(build_local_realtime_bootstrap(account, project))
}

fn build_local_realtime_bootstrap(
    account: Option<String>,
    project: Option<String>,
) -> RealtimeBootstrapResponse {
    let account = account.unwrap_or_else(|| "local".to_string());
    let project = project.unwrap_or_else(|| "local".to_string());
    RealtimeBootstrapResponse {
        mode: "sse",
        region: "local",
        iot_endpoint: "localhost",
        topic: format!("projects/{account}/{project}/events"),
        account,
        project,
    }
}

async fn get_auth_bootstrap(
    TenantSelection(selection): TenantSelection,
) -> Json<AuthBootstrapResponse> {
    let (account, project) = selection.unzip();
    Json(build_local_auth_bootstrap(account, project))
}

fn build_local_auth_bootstrap(
    account: Option<String>,
    project: Option<String>,
) -> AuthBootstrapResponse {
    AuthBootstrapResponse {
        mode: "none",
        cognito_domain_url: None,
        cognito_client_id: None,
        cognito_redirect_uri: None,
        cognito_logout_uri: None,
        cognito_issuer: None,
        identity_pool_id: None,
        tenant_account_claim_key: "custom:account".to_string(),
        tenant_project_claim_key: "custom:project".to_string(),
        account,
        project,
    }
}

/// Gossip envelopes lack a trusted account/project context, so the global
/// bridge is restricted to the single-tenant console.
fn start_gossip_bridge(state: AppState) {
    if state.multi_tenant {
        return;
    }
    let root = state.base_root.clone();
    match kanbus::gossip::missing_project_id_startup_warning(&root) {
        Ok(Some(warning)) => eprintln!("warning: {warning}"),
        Ok(None) => {}
        Err(error) => {
            eprintln!("Error: Failed to load project config: {error}");
            let _ = std::io::stderr().flush();
            std::process::exit(1);
        }
    }
    let notification_tx = state.notification_tx.clone();
    std::thread::spawn(move || {
        let callback = Arc::new(move |envelope: GossipEnvelope| {
            if envelope.event_type == "issue.mutated" {
                if let Some(issue) = envelope.issue {
                    let issue_id = issue.identifier.clone();
                    let event = NotificationEvent::IssueUpdated {
                        issue_id,
                        fields_changed: Vec::new(),
                        issue_data: issue,
                    };
                    let _ = notification_tx.send(event);
                }
                return;
            }
            if envelope.event_type == "issue.deleted" {
                if let Some(issue_id) = envelope.issue_id {
                    let event = NotificationEvent::IssueDeleted { issue_id };
                    let _ = notification_tx.send(event);
                }
            }
        });

        while let Err(error) = run_gossip_bridge(&root, callback.clone()) {
            eprintln!("warning: realtime bridge stopped: {}", error);
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
}

async fn wiki_response<Payload, Work>(
    store: FileStore,
    success_status: StatusCode,
    work: Work,
) -> Response
where
    Payload: Serialize + Send + 'static,
    Work: FnOnce(&FileStore) -> Result<Payload, WikiServiceError> + Send + 'static,
{
    match tokio::task::spawn_blocking(move || work(&store)).await {
        Ok(Ok(payload)) => (success_status, Json(payload)).into_response(),
        Ok(Err(error)) => wiki_error_to_response(error),
        Err(error) => error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR),
    }
}

async fn get_wiki_pages(State(state): State<AppState>, selection: TenantSelection) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => wiki_response(store, StatusCode::OK, list_pages).await,
        Err(error) => error.into_response(),
    }
}

async fn get_wiki_page(
    State(state): State<AppState>,
    selection: TenantSelection,
    Query(query): Query<WikiPathQuery>,
) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => {
            wiki_response(store, StatusCode::OK, move |store| {
                get_page(store, &query.path)
            })
            .await
        }
        Err(error) => error.into_response(),
    }
}

async fn post_wiki_page(
    State(state): State<AppState>,
    selection: TenantSelection,
    Json(payload): Json<WikiCreateRequest>,
) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => {
            wiki_response(store, StatusCode::CREATED, move |store| {
                create_page(store, &payload)
            })
            .await
        }
        Err(error) => error.into_response(),
    }
}

async fn put_wiki_page(
    State(state): State<AppState>,
    selection: TenantSelection,
    Json(payload): Json<WikiUpdateRequest>,
) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => {
            wiki_response(store, StatusCode::OK, move |store| {
                update_page(store, &payload)
            })
            .await
        }
        Err(error) => error.into_response(),
    }
}

async fn delete_wiki_page(
    State(state): State<AppState>,
    selection: TenantSelection,
    Query(query): Query<WikiPathQuery>,
) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => {
            wiki_response(store, StatusCode::OK, move |store| {
                delete_page(store, &query.path)
            })
            .await
        }
        Err(error) => error.into_response(),
    }
}

async fn post_wiki_rename(
    State(state): State<AppState>,
    selection: TenantSelection,
    Json(payload): Json<WikiRenameRequest>,
) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => {
            wiki_response(store, StatusCode::OK, move |store| {
                rename_page(store, &payload)
            })
            .await
        }
        Err(error) => error.into_response(),
    }
}

async fn post_wiki_render(
    State(state): State<AppState>,
    selection: TenantSelection,
    Json(payload): Json<WikiRenderRequestPayload>,
) -> Response {
    match resolve_store(&state, selection).await {
        Ok(store) => {
            wiki_response(store, StatusCode::OK, move |store| {
                render_page(store, &payload)
            })
            .await
        }
        Err(error) => error.into_response(),
    }
}

async fn post_render_d2(body: Bytes) -> Response {
    tokio::task::spawn_blocking(move || render_d2_diagram_blocking(body))
        .await
        .unwrap_or_else(|error| {
            error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
        })
}

/// The D2 renderer resolves imports (`@path`) and local icon or image paths by
/// reading files from the host that runs the console, and this endpoint is
/// reachable by anyone who can reach the console. A diagram source may
/// therefore only reference remote icons, never local files.
fn reject_d2_source_that_reads_local_files(source: &str) -> Result<(), &'static str> {
    if source.contains('@') {
        return Err("D2 imports are not allowed");
    }
    for line in source.lines() {
        let trimmed_line = line.trim();
        let lowercase_line = trimmed_line.to_ascii_lowercase();
        for keyword in ["icon", "image"] {
            let keyword_prefix = format!("{keyword}:");
            let Some(position) = lowercase_line.find(&keyword_prefix) else {
                continue;
            };
            let value = trimmed_line[position + keyword_prefix.len()..]
                .trim()
                .trim_matches(|character| character == '"' || character == '\'');
            let value_lowercase = value.to_ascii_lowercase();
            let is_remote_reference =
                value_lowercase.starts_with("https://") || value_lowercase.starts_with("http://");
            if !is_remote_reference {
                return Err("D2 icons must be http or https URLs");
            }
        }
    }
    Ok(())
}

const MAXIMUM_REQUEST_BODY_BYTES: usize = 1_048_576;

#[derive(Debug, Deserialize)]
struct DiagramRenderRequest {
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    theme: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum TelemetryBody {
    Fields(serde_json::Map<String, JsonValue>),
    Other(JsonValue),
}

fn render_d2_diagram_blocking(body: Bytes) -> Response {
    let d2_available = Command::new("which")
        .arg("d2")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false);

    if !d2_available {
        return error_response(
            "D2 CLI not installed. Install from https://d2lang.com",
            StatusCode::SERVICE_UNAVAILABLE,
        );
    }

    if body.len() > MAXIMUM_REQUEST_BODY_BYTES {
        return error_response("Request body too large", StatusCode::PAYLOAD_TOO_LARGE);
    }

    let request: DiagramRenderRequest = match Json::<DiagramRenderRequest>::from_bytes(&body) {
        Ok(Json(request)) => request,
        Err(_) => return error_response("Invalid JSON", StatusCode::BAD_REQUEST),
    };

    let source = match request.source.as_deref() {
        Some(source) => source,
        None => return error_response("Missing 'source' field", StatusCode::BAD_REQUEST),
    };

    if let Err(rejection_reason) = reject_d2_source_that_reads_local_files(source) {
        return error_response(rejection_reason, StatusCode::BAD_REQUEST);
    }

    let theme = request.theme.as_deref().unwrap_or("light");

    eprintln!("D2 render request: theme={}", theme);

    let theme_overrides = if theme == "dark" {
        "vars: {
  d2-config: {
    dark-theme-overrides: {
      N1: \"#ffffff\"
      N2: \"#cccccc\"
      N3: \"#999999\"
      N4: \"#666666\"
      N5: \"#555555\"
      N6: \"#333333\"
      N7: \"#1a1a1a\"
      B1: \"#ffffff\"
      B2: \"#dddddd\"
      B3: \"#bbbbbb\"
      B4: \"#888888\"
      B5: \"#666666\"
      B6: \"#444444\"
      AA2: \"#cccccc\"
      AA4: \"#999999\"
      AA5: \"#777777\"
      AB4: \"#999999\"
      AB5: \"#777777\"
    }
  }
}

"
    } else {
        ""
    };

    let full_source = format!("{}{}", theme_overrides, source);

    let temp_dir = std::env::temp_dir();
    let unique_id = format!(
        "{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    );
    let input_path = temp_dir.join(format!("kanbus_d2_{}.d2", unique_id));
    let output_path = temp_dir.join(format!("kanbus_d2_{}.svg", unique_id));

    if let Err(e) = std::fs::write(&input_path, &full_source) {
        return error_response(
            format!("Failed to write temp file: {}", e),
            StatusCode::INTERNAL_SERVER_ERROR,
        );
    }

    let mut cmd = Command::new("d2");

    if theme == "dark" {
        cmd.arg("--dark-theme").arg("0");
    } else {
        cmd.arg("--theme").arg("1");
    }

    cmd.arg(input_path.to_str().unwrap_or(""));
    cmd.arg(output_path.to_str().unwrap_or(""));
    let output = cmd.output();

    let _ = std::fs::remove_file(&input_path);

    match output {
        Ok(result) if result.status.success() => match std::fs::read_to_string(&output_path) {
            Ok(svg) => {
                let _ = std::fs::remove_file(&output_path);
                let response_json = serde_json::json!({ "svg": svg });
                Json(response_json).into_response()
            }
            Err(e) => {
                let _ = std::fs::remove_file(&output_path);
                error_response(
                    format!("Failed to read SVG output: {}", e),
                    StatusCode::INTERNAL_SERVER_ERROR,
                )
            }
        },
        Ok(result) => {
            let _ = std::fs::remove_file(&output_path);
            let stderr = String::from_utf8_lossy(&result.stderr);
            error_response(
                format!("D2 rendering failed: {}", stderr),
                StatusCode::BAD_REQUEST,
            )
        }
        Err(e) => {
            let _ = std::fs::remove_file(&output_path);
            error_response(
                format!("Failed to execute d2: {}", e),
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        }
    }
}

const UNKNOWN_TENANT_DIRECTORY_NAME: &str = ".kanbus-unknown-tenant";

fn store_for(state: &AppState, account: &str, project: &str) -> FileStore {
    let root = if state.multi_tenant {
        FileStore::locate_existing_tenant_root(&state.base_root, account, project)
            .unwrap_or_else(|| state.base_root.join(UNKNOWN_TENANT_DIRECTORY_NAME))
    } else {
        state.base_root.clone()
    };
    FileStore::new(root)
}

fn store_for_root(state: &AppState) -> Option<FileStore> {
    if state.multi_tenant {
        return None;
    }
    Some(FileStore::new(state.base_root.clone()))
}

fn error_response(message: impl Into<String>, status: StatusCode) -> Response {
    let payload = serde_json::json!({ "error": message.into() });
    (status, Json(payload)).into_response()
}

fn wiki_error_to_response(error: WikiServiceError) -> Response {
    match error {
        WikiServiceError::InvalidPath(message) => {
            error_response(message, StatusCode::UNPROCESSABLE_ENTITY)
        }
        WikiServiceError::NotFound(message) => error_response(message, StatusCode::NOT_FOUND),
        WikiServiceError::Conflict(message) => error_response(message, StatusCode::CONFLICT),
        WikiServiceError::Render(message) => error_response(message, StatusCode::BAD_REQUEST),
        WikiServiceError::Io(message) => error_response(message, StatusCode::INTERNAL_SERVER_ERROR),
    }
}

fn open_telemetry_log(_repo_root: &StdPath) -> Option<Arc<StdMutex<std::fs::File>>> {
    let log_path = match std::env::var("CONSOLE_LOG_PATH") {
        Ok(path) => PathBuf::from(path),
        Err(_) => return None,
    };
    if let Some(parent) = log_path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            eprintln!("[console] failed to create log dir: {error}");
            return None;
        }
    }
    match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        Ok(file) => {
            let wrapped = Arc::new(StdMutex::new(file));
            if let Err(error) = write_log_line(
                &wrapped,
                &format!(
                    "{{\"type\":\"startup\",\"at\":\"{}\",\"logPath\":\"{}\"}}",
                    chrono::Utc::now().to_rfc3339(),
                    log_path.display()
                ),
            ) {
                eprintln!("[console] failed to write startup log: {error}");
            }
            Some(wrapped)
        }
        Err(error) => {
            eprintln!("[console] failed to open log file: {error}");
            None
        }
    }
}

fn write_telemetry_log(state: &AppState, body: &Bytes) {
    let Some(handle) = &state.telemetry_log else {
        return;
    };
    let line = String::from_utf8_lossy(body);
    let sanitized = line.trim();
    let payload = if sanitized.is_empty() {
        format!(
            "{{\"type\":\"telemetry\",\"at\":\"{}\",\"payload\":null}}",
            chrono::Utc::now().to_rfc3339()
        )
    } else {
        format!(
            "{{\"type\":\"telemetry\",\"at\":\"{}\",\"payload\":{}}}",
            chrono::Utc::now().to_rfc3339(),
            sanitized
        )
    };
    if let Err(error) = write_log_line(handle, &payload) {
        eprintln!("[console] failed to write telemetry log: {error}");
    }
}

fn write_log_line(handle: &Arc<StdMutex<std::fs::File>>, line: &str) -> io::Result<()> {
    let mut guard = handle
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    writeln!(guard, "{line}")?;
    guard.flush()
}

fn parse_json_body(body: &Bytes) -> JsonValue {
    if body.is_empty() {
        return JsonValue::Null;
    }
    if body.len() > MAXIMUM_REQUEST_BODY_BYTES {
        return JsonValue::String("telemetry body exceeded size limit".to_string());
    }
    match Json::<TelemetryBody>::from_bytes(body) {
        Ok(Json(TelemetryBody::Fields(fields))) => JsonValue::Object(fields),
        Ok(Json(TelemetryBody::Other(other))) => other,
        Err(_) => JsonValue::String(String::from_utf8_lossy(body).to_string()),
    }
}

fn resolve_repo_root() -> PathBuf {
    let current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

    let mut path = current.as_path();
    loop {
        if path.join(".kanbus.yml").exists() {
            return path.to_path_buf();
        }
        match path.parent() {
            Some(parent) => path = parent,
            None => break,
        }
    }

    eprintln!("Error: Could not find .kanbus.yml in current directory or any parent directory.");
    eprintln!("Current directory: {}", current.display());
    eprintln!("\nTo initialize a Kanbus project, run: kanbus init");
    let _ = std::io::stderr().flush();
    std::process::exit(1);
}

async fn get_index(
    State(state): State<AppState>,
    AxumPath((_account, _project)): AxumPath<(String, String)>,
) -> Response {
    serve_asset_off_runtime(state, "index.html".to_string()).await
}

async fn get_index_root(State(state): State<AppState>) -> Response {
    serve_asset_off_runtime(state, "index.html".to_string()).await
}

async fn get_asset(
    State(state): State<AppState>,
    AxumPath((_account, _project, path)): AxumPath<(String, String, String)>,
) -> Response {
    serve_asset_off_runtime(state, path).await
}

async fn get_asset_root(
    State(state): State<AppState>,
    uri: axum::extract::OriginalUri,
) -> Response {
    let path = uri.0.path().trim_start_matches('/');
    if path.is_empty() {
        return serve_asset_off_runtime(state, "index.html".to_string()).await;
    }
    serve_asset_off_runtime(state, path.to_string()).await
}

async fn get_public_asset(
    State(state): State<AppState>,
    AxumPath(path): AxumPath<String>,
) -> Response {
    serve_asset_off_runtime(state, format!("assets/{path}")).await
}

async fn get_favicon(State(state): State<AppState>) -> Response {
    // serve favicon if present; fall back to 204 to avoid 500s
    let favicon_paths = ["favicon.ico", "assets/favicon.ico"];
    for path in favicon_paths {
        let response = serve_asset_off_runtime(state.clone(), path.to_string()).await;
        if response.status().is_success() {
            return response;
        }
    }
    Response::builder()
        .status(StatusCode::NO_CONTENT)
        .body(Body::empty())
        .unwrap_or_else(|_| error_response("favicon unavailable", StatusCode::NO_CONTENT))
}

async fn serve_asset_off_runtime(state: AppState, asset_path: String) -> Response {
    tokio::task::spawn_blocking(move || serve_asset(&state, &asset_path))
        .await
        .unwrap_or_else(|error| {
            error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR)
        })
}

fn serve_asset(state: &AppState, asset_path: &str) -> Response {
    // If CONSOLE_ASSETS_ROOT was explicitly set, use filesystem only
    if state.assets_root_explicit {
        return serve_asset_from_filesystem(state, asset_path);
    }

    #[cfg(feature = "embed-assets")]
    {
        if let Some(embedded_file) = EmbeddedAssets::get(asset_path) {
            let content_type = mime_guess::from_path(asset_path)
                .first_or_octet_stream()
                .to_string();
            return Response::builder()
                .status(StatusCode::OK)
                .header(CONTENT_TYPE, content_type)
                .body(Body::from(embedded_file.data.into_owned()))
                .unwrap_or_else(|_| {
                    error_response(
                        "embedded asset response failed",
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                });
        }
    }

    // With embedded assets compiled in, never fall back to the filesystem: a
    // miss is either a stale asset name (404) or a client-side route (SPA index).
    #[cfg(feature = "embed-assets")]
    {
        let looks_like_file = asset_path.starts_with("assets/")
            || asset_path
                .rsplit('/')
                .next()
                .is_some_and(|name| name.contains('.'));
        if !looks_like_file && asset_path != "index.html" {
            return serve_asset(state, "index.html");
        }
        error_response("asset not found", StatusCode::NOT_FOUND)
    }

    // Fallback to filesystem (builds without embedded assets)
    #[cfg(not(feature = "embed-assets"))]
    serve_asset_from_filesystem(state, asset_path)
}

fn serve_asset_from_filesystem(state: &AppState, asset_path: &str) -> Response {
    let asset_root = match state.assets_root.canonicalize() {
        Ok(root) => root,
        Err(error) => {
            let help_message = if !state.assets_root_explicit {
                format!(
                    "Console assets directory not found at {:?}. \
                    \n\nThis binary was built without embedded assets. To fix this:\
                    \n1. Build the UI: cd apps/console && npm install && npm run build\
                    \n2. Set CONSOLE_ASSETS_ROOT to the dist directory\
                    \n3. Or install the console binary with embedded assets:\
                    \n   cargo install kanbus --bin kbsc --features embed-assets\
                    \n\nOriginal error: {}",
                    state.assets_root, error
                )
            } else {
                format!(
                    "Console assets directory not found at {:?} (set via CONSOLE_ASSETS_ROOT). \
                    Original error: {}",
                    state.assets_root, error
                )
            };
            return error_response(help_message, StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    let requested = asset_root.join(asset_path);
    let canonical = match requested.canonicalize() {
        Ok(path) => path,
        Err(_) => {
            return error_response("asset not found", StatusCode::NOT_FOUND);
        }
    };
    if !canonical.starts_with(&asset_root) || canonical.is_dir() {
        return error_response("asset not found", StatusCode::NOT_FOUND);
    }
    let bytes = match std::fs::read(&canonical) {
        Ok(bytes) => bytes,
        Err(error) => {
            return error_response(error.to_string(), StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    let content_type = mime_guess::from_path(StdPath::new(asset_path))
        .first_or_octet_stream()
        .to_string();
    Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, content_type)
        .body(Body::from(bytes))
        .unwrap_or_else(|_| {
            error_response("asset response failed", StatusCode::INTERNAL_SERVER_ERROR)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::env;
    use std::sync::Mutex;
    use std::sync::OnceLock;
    use std::sync::{Arc, Mutex as StdMutex};
    use tokio::sync::{broadcast, RwLock};

    fn env_guard() -> std::sync::MutexGuard<'static, ()> {
        static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        ENV_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .expect("env lock")
    }

    async fn guarded_status(
        method: Method,
        uri: &str,
        extra_headers: &[(&str, &str)],
        peer: SocketAddr,
    ) -> StatusCode {
        use tower::ServiceExt;
        let app = apply_request_guards(
            Router::new()
                .route(
                    "/:account/:project/api/thing",
                    post(|| async { "ok" }).get(|| async { "ok" }),
                )
                .route(
                    "/:account/:project/api/telemetry/console",
                    post(|| async { "ok" }),
                ),
        );
        let mut builder = axum::http::Request::builder().method(method).uri(uri);
        for (name, value) in extra_headers {
            builder = builder.header(*name, *value);
        }
        let mut request = builder.body(Body::empty()).expect("request");
        request.extensions_mut().insert(ConnectInfo(peer));
        app.oneshot(request).await.expect("response").status()
    }

    async fn store_api_status(state: AppState, uri: &str) -> StatusCode {
        store_api_status_for_method(state, Method::GET, uri, "").await
    }

    async fn store_api_status_for_method(
        state: AppState,
        method: Method,
        uri: &str,
        json_body: &'static str,
    ) -> StatusCode {
        use tower::ServiceExt;
        let app = apply_request_guards(
            Router::new()
                .merge(store_api_routes())
                .nest("/:account/:project", store_api_routes())
                .with_state(state),
        );
        let mut request = axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .header(CONSOLE_REQUEST_HEADER, "1")
            .body(Body::from(json_body))
            .expect("request");
        request
            .extensions_mut()
            .insert(ConnectInfo(loopback_addr()));
        app.oneshot(request).await.expect("response").status()
    }

    #[tokio::test]
    async fn guards_refuse_cross_origin_and_headerless_writes() {
        let local: SocketAddr = "127.0.0.1:1".parse().unwrap();
        let uri = "/acct/proj/api/thing";
        let same_origin = [
            ("host", "127.0.0.1:5174"),
            ("origin", "http://127.0.0.1:5174"),
            ("x-kanbus-console", "1"),
        ];
        assert_eq!(
            guarded_status(Method::POST, uri, &same_origin, local).await,
            StatusCode::OK
        );

        let cross_origin = [
            ("host", "127.0.0.1:5174"),
            ("origin", "http://evil.example"),
            ("x-kanbus-console", "1"),
        ];
        assert_eq!(
            guarded_status(Method::POST, uri, &cross_origin, local).await,
            StatusCode::FORBIDDEN
        );

        let missing_header = [
            ("host", "127.0.0.1:5174"),
            ("origin", "http://127.0.0.1:5174"),
        ];
        assert_eq!(
            guarded_status(Method::POST, uri, &missing_header, local).await,
            StatusCode::FORBIDDEN
        );

        let remote: SocketAddr = "10.0.0.5:1".parse().unwrap();
        assert_eq!(
            guarded_status(Method::POST, uri, &same_origin, remote).await,
            StatusCode::FORBIDDEN
        );

        assert_eq!(
            guarded_status(Method::GET, uri, &[], remote).await,
            StatusCode::OK
        );

        let beacon = [
            ("host", "127.0.0.1:5174"),
            ("origin", "http://127.0.0.1:5174"),
        ];
        assert_eq!(
            guarded_status(
                Method::POST,
                "/acct/proj/api/telemetry/console",
                &beacon,
                local
            )
            .await,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn guards_reject_traversal_in_tenant_segments() {
        let local: SocketAddr = "127.0.0.1:1".parse().unwrap();
        assert_eq!(
            guarded_status(Method::GET, "/..%2Fetc/proj/api/thing", &[], local).await,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            guarded_status(Method::GET, "/acct/%2E%2E/api/thing", &[], local).await,
            StatusCode::BAD_REQUEST
        );
    }

    fn test_state(base_root: PathBuf, assets_root: PathBuf, multi_tenant: bool) -> AppState {
        let (telemetry_tx, _) = broadcast::channel(8);
        let (notification_tx, _) = broadcast::channel(8);
        AppState {
            base_root,
            assets_root,
            multi_tenant,
            assets_root_explicit: true,
            telemetry_tx,
            telemetry_log: None::<Arc<StdMutex<std::fs::File>>>,
            notification_tx,
            snapshot_feeds: SnapshotFeedRegistry::new(),
            tenant_notifications: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            ui_state: Arc::new(RwLock::new(ConsoleUiState::default())),
        }
    }

    fn setup_project_root(root: &Path) {
        std::fs::create_dir_all(root.join("project").join("issues"))
            .expect("create project/issues");
        write_project_config(root);
    }

    fn write_project_config(root: &Path) {
        let config = kanbus::config::default_project_configuration();
        let yaml = serde_yaml::to_string(&config).expect("serialize config");
        std::fs::write(root.join(".kanbus.yml"), yaml).expect("write .kanbus.yml");
    }

    fn write_issue(root: &Path, identifier: &str) {
        let issue = kanbus::models::IssueData {
            identifier: identifier.to_string(),
            title: format!("Issue {identifier}"),
            description: "desc".to_string(),
            issue_type: "task".to_string(),
            status: "open".to_string(),
            priority: 2,
            assignee: None,
            creator: Some("tester".to_string()),
            parent: None,
            labels: Vec::new(),
            dependencies: Vec::new(),
            comments: Vec::new(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            closed_at: None,
            agent: None,
            right_now_summary: None,
            right_now_updated_at: None,
            custom: std::collections::BTreeMap::new(),
        };
        let issue_path = root
            .join("project")
            .join("issues")
            .join(format!("{identifier}.json"));
        let payload = serde_json::to_string_pretty(&issue).expect("serialize issue");
        std::fs::write(issue_path, payload).expect("write issue");
    }

    fn write_awaiting_reply_event(root: &Path, issue_id: &str, session_id: &str) {
        let project_dir = kanbus::file_io::load_project_directory(root).expect("project dir");
        let events_dir = project_dir.join("events");
        std::fs::create_dir_all(&events_dir).expect("create events dir");
        let event = EventRecord::new(
            format!("router:{issue_id}"),
            kanbus::event_history::EventType::RouterConversation,
            "router",
            serde_json::json!({
                "action": "awaiting_reply",
                "lifecycle": "blocked",
                "session_id": session_id,
            }),
            "2026-09-19T20:00:00.000Z".to_string(),
        );
        let filename = kanbus::event_history::event_filename(&event.occurred_at, &event.event_id);
        let payload = serde_json::to_string_pretty(&event).expect("serialize event");
        std::fs::write(events_dir.join(filename), payload).expect("write event");
    }

    fn loopback_addr() -> SocketAddr {
        "127.0.0.1:52341".parse().expect("loopback addr")
    }

    fn remote_addr() -> SocketAddr {
        // TEST-NET-3 (RFC 5737): guaranteed never to be loopback.
        "203.0.113.5:52341".parse().expect("remote addr")
    }

    #[test]
    fn require_loopback_allows_127_0_0_1_and_refuses_other_addresses() {
        assert!(require_loopback(loopback_addr()).is_none());
        assert!(require_loopback("[::1]:1".parse().unwrap()).is_none());
        let refused = require_loopback(remote_addr()).expect("remote address refused");
        assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn post_issue_comment_root_refuses_a_non_loopback_caller() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-remote");
        let state = test_state(root.clone(), root.clone(), false);

        let response = post_issue_comment(
            ConnectInfo(remote_addr()),
            State(state.clone()),
            TenantSelection(None),
            IssueIdentifierPath("kbs-remote".to_string()),
            Json(IssueCommentRequest {
                text: "should be refused".to_string(),
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        let issue_path = root.join("project").join("issues").join("kbs-remote.json");
        let stored = std::fs::read_to_string(issue_path).expect("read issue");
        assert!(
            !stored.contains("should be refused"),
            "a refused write must not touch disk: {stored}"
        );
    }

    #[tokio::test]
    async fn post_issue_comment_root_accepts_a_loopback_caller_and_writes_the_comment() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-local");
        let state = test_state(root.clone(), root, false);

        let response = post_issue_comment(
            ConnectInfo(loopback_addr()),
            State(state.clone()),
            TenantSelection(None),
            IssueIdentifierPath("kbs-local".to_string()),
            Json(IssueCommentRequest {
                text: "hello from localhost".to_string(),
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn post_issue_assignment_root_refuses_a_non_loopback_caller() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-assign");
        let state = test_state(root.clone(), root.clone(), false);

        let response = post_issue_assignment(
            ConnectInfo(remote_addr()),
            State(state.clone()),
            TenantSelection(None),
            IssueIdentifierPath("kbs-assign".to_string()),
            Json(IssueAssignmentRequest::Set {
                kind: "class".to_string(),
                name: "implementation".to_string(),
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
        let stored =
            std::fs::read_to_string(root.join("project").join("issues").join("kbs-assign.json"))
                .expect("read issue");
        assert!(!stored.contains("agent-class"), "{stored}");
    }

    #[tokio::test]
    async fn post_issue_assignment_root_rejects_a_project_without_a_router() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-assign");
        let state = test_state(root.clone(), root, false);

        let response = post_issue_assignment(
            ConnectInfo(loopback_addr()),
            State(state.clone()),
            TenantSelection(None),
            IssueIdentifierPath("kbs-assign".to_string()),
            Json(IssueAssignmentRequest::Set {
                kind: "class".to_string(),
                name: "implementation".to_string(),
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn post_issue_assignment_root_requires_clear_to_be_true() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-assign");
        let state = test_state(root.clone(), root, false);

        let response = post_issue_assignment(
            ConnectInfo(loopback_addr()),
            State(state.clone()),
            TenantSelection(None),
            IssueIdentifierPath("kbs-assign".to_string()),
            Json(IssueAssignmentRequest::Clear { clear: false }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn assignment_requests_deserialize_to_set_or_clear() {
        let set: IssueAssignmentRequest =
            serde_json::from_str(r#"{"kind":"class","name":"implementation"}"#).expect("set");
        assert!(matches!(set, IssueAssignmentRequest::Set { .. }));
        let clear: IssueAssignmentRequest =
            serde_json::from_str(r#"{"clear":true}"#).expect("clear");
        assert!(matches!(
            clear,
            IssueAssignmentRequest::Clear { clear: true }
        ));
        assert!(serde_json::from_str::<IssueAssignmentRequest>("{}").is_err());
    }

    #[tokio::test]
    async fn post_issue_status_root_rejects_an_invalid_status() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-status");
        let state = test_state(root.clone(), root, false);

        let response = post_issue_status(
            ConnectInfo(loopback_addr()),
            State(state.clone()),
            TenantSelection(None),
            IssueIdentifierPath("kbs-status".to_string()),
            Json(IssueStatusRequest {
                status: "not-a-status".to_string(),
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn a_reply_to_a_blocked_package_requeues_it_to_open_not_in_progress() {
        // The router schedules work only from "open", so a reply must requeue there.
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        // `issue_awaiting_agent_reply` reads router events through the
        // router's shared-event plumbing, which resolves a git repository
        // root; a bare temp dir would make that lookup fail silently.
        std::process::Command::new("git")
            .arg("init")
            .arg("-q")
            .current_dir(&root)
            .status()
            .expect("git init");
        setup_project_root(&root);
        write_issue(&root, "kbs-blocked");
        {
            let issue_path = root.join("project").join("issues").join("kbs-blocked.json");
            let mut issue: kanbus::models::IssueData =
                serde_json::from_str(&std::fs::read_to_string(&issue_path).unwrap()).unwrap();
            issue.status = "blocked".to_string();
            std::fs::write(&issue_path, serde_json::to_string_pretty(&issue).unwrap()).unwrap();
        }
        write_awaiting_reply_event(&root, "kbs-blocked", "session-A");
        let state = test_state(root.clone(), root.clone(), false);

        let response = post_issue_comment(
            ConnectInfo(loopback_addr()),
            State(state.clone()),
            TenantSelection(None),
            IssueIdentifierPath("kbs-blocked".to_string()),
            Json(IssueCommentRequest {
                text: "please continue".to_string(),
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);

        let issue_path = root.join("project").join("issues").join("kbs-blocked.json");
        let issue: kanbus::models::IssueData =
            serde_json::from_str(&std::fs::read_to_string(issue_path).unwrap()).unwrap();
        assert_eq!(issue.status, "open");
    }

    #[test]
    fn router_conversation_events_merge_only_for_the_requested_issue() {
        let mut events = vec![EventRecord::new(
            "kbs-target",
            kanbus::event_history::EventType::CommentAdded,
            "human",
            serde_json::json!({}),
            "2026-09-19T00:00:00.000Z".to_string(),
        )];
        let target = EventRecord::new(
            "router:kbs-target",
            kanbus::event_history::EventType::RouterConversation,
            "router",
            serde_json::json!({"lifecycle":"review"}),
            "2026-09-19T00:02:00.000Z".to_string(),
        );
        let unrelated = EventRecord::new(
            "router:kbs-other",
            kanbus::event_history::EventType::RouterConversation,
            "router",
            serde_json::json!({"lifecycle":"review"}),
            "2026-09-19T00:03:00.000Z".to_string(),
        );
        let not_a_conversation = EventRecord::new(
            "router:kbs-target",
            kanbus::event_history::EventType::RouterResult,
            "router",
            serde_json::json!({}),
            "2026-09-19T00:04:00.000Z".to_string(),
        );

        merge_router_conversation_events(
            &mut events,
            vec![unrelated, not_a_conversation, target.clone()],
            "kbs-target",
            50,
        );

        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event_id, target.event_id);
        assert_eq!(events[1].issue_id, "kbs-target");
    }

    fn install_fake_d2(temp_root: &Path, script_body: &str) -> PathBuf {
        let bin_dir = temp_root.join("bin");
        std::fs::create_dir_all(&bin_dir).expect("create bin dir");
        let script_path = bin_dir.join("d2");
        std::fs::write(&script_path, script_body).expect("write fake d2");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = std::fs::metadata(&script_path)
                .expect("metadata")
                .permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&script_path, perms).expect("chmod");
        }
        bin_dir
    }

    fn prepend_path(path: &Path) -> Option<String> {
        let prior = std::env::var("PATH").ok();
        let value = match prior.as_deref() {
            Some(existing) if !existing.is_empty() => {
                format!("{}:{}", path.display(), existing)
            }
            _ => path.display().to_string(),
        };
        unsafe {
            std::env::set_var("PATH", &value);
        }
        prior
    }

    #[test]
    fn resolve_bind_host_defaults_to_all_interfaces_when_unset_or_empty() {
        for value in [None, Some(String::new()), Some("   ".to_string())] {
            let (ip, host) = resolve_bind_host(value).expect("default host");
            assert_eq!(ip.to_string(), "0.0.0.0");
            assert_eq!(host, "0.0.0.0");
        }
    }

    #[test]
    fn resolve_bind_host_maps_localhost_and_accepts_explicit_addresses() {
        let (ip, host) = resolve_bind_host(Some("LocalHost".to_string())).expect("localhost");
        assert_eq!(ip.to_string(), "127.0.0.1");
        assert_eq!(host, "127.0.0.1");

        let (ip, host) = resolve_bind_host(Some("192.168.1.20".to_string())).expect("lan ip");
        assert_eq!(ip.to_string(), "192.168.1.20");
        assert_eq!(host, "192.168.1.20");

        let (ip, _) = resolve_bind_host(Some("::1".to_string())).expect("ipv6 loopback");
        assert!(ip.is_loopback());
    }

    #[test]
    fn resolve_bind_host_rejects_invalid_values_without_falling_back() {
        let error = resolve_bind_host(Some("not-an-ip".to_string())).expect_err("invalid host");
        assert_eq!(
            error,
            "CONSOLE_HOST 'not-an-ip' is not a valid IP address or 'localhost'"
        );
    }

    #[test]
    fn determine_port_conflict_action_interactive_accepts_retry() {
        let action = determine_port_conflict_action(4242, true, |_, _| true).expect("action");
        assert_eq!(action, PortConflictAction::RetryWithFallback(4243));
    }

    #[test]
    fn determine_port_conflict_action_interactive_declines_retry() {
        let action = determine_port_conflict_action(4242, true, |_, _| false).expect("action");
        assert!(matches!(
            action,
            PortConflictAction::Exit { message } if message.contains("aborted by user")
        ));
    }

    #[test]
    fn determine_port_conflict_action_non_interactive_exits_without_prompt() {
        let prompt_called = Cell::new(false);
        let action = determine_port_conflict_action(4242, false, |_, _| {
            prompt_called.set(true);
            true
        })
        .expect("action");
        assert!(!prompt_called.get());
        assert!(matches!(
            action,
            PortConflictAction::Exit { message } if message.contains("Non-interactive mode")
        ));
    }

    #[test]
    fn determine_port_conflict_action_errors_when_no_fallback_port() {
        let error =
            determine_port_conflict_action(u16::MAX, true, |_, _| true).expect_err("overflow");
        assert!(error.contains("No valid fallback port"));
    }

    #[test]
    fn telemetry_payload_includes_tenant_and_original_fields() {
        let payload = serde_json::json!({
            "level": "warn",
            "message": "hello"
        });

        let rendered =
            build_telemetry_payload(payload, Some(("acct".to_string(), "proj".to_string())));
        let parsed: serde_json::Value = serde_json::from_str(&rendered).expect("json");

        assert_eq!(parsed["account"], "acct");
        assert_eq!(parsed["project"], "proj");
        assert_eq!(parsed["level"], "warn");
        assert_eq!(parsed["message"], "hello");
        assert!(parsed.get("received_at").is_some());
    }

    #[test]
    fn d2_source_with_imports_is_rejected() {
        assert!(reject_d2_source_that_reads_local_files("...@/etc/passwd").is_err());
        assert!(reject_d2_source_that_reads_local_files("x: @secrets").is_err());
    }

    #[test]
    fn d2_source_with_local_icon_is_rejected() {
        assert!(reject_d2_source_that_reads_local_files("a.icon: /etc/hostname").is_err());
        assert!(reject_d2_source_that_reads_local_files("a: {\n  icon: ./secret.svg\n}").is_err());
    }

    #[test]
    fn d2_source_with_remote_icon_and_plain_edges_is_accepted() {
        assert!(reject_d2_source_that_reads_local_files("a -> b: hello").is_ok());
        assert!(
            reject_d2_source_that_reads_local_files("a.icon: https://icons.example/x.svg").is_ok()
        );
    }

    #[test]
    fn parse_json_body_falls_back_to_raw_string_payload() {
        let parsed = parse_json_body(&Bytes::from("not-json"));
        assert_eq!(parsed, serde_json::Value::String("not-json".to_string()));
    }

    #[test]
    fn parse_json_body_parses_valid_json() {
        let parsed = parse_json_body(&Bytes::from(r#"{"ok":true}"#));
        assert_eq!(parsed["ok"], serde_json::Value::Bool(true));
    }

    #[test]
    fn parse_json_body_returns_null_for_empty_payload() {
        let parsed = parse_json_body(&Bytes::new());
        assert_eq!(parsed, serde_json::Value::Null);
    }

    #[test]
    fn telemetry_payload_wraps_non_object_values() {
        let rendered = build_telemetry_payload(JsonValue::String("raw".to_string()), None);
        let parsed: serde_json::Value = serde_json::from_str(&rendered).expect("json");
        assert_eq!(parsed["payload"], "raw");
        assert!(parsed.get("received_at").is_some());
    }

    #[test]
    fn store_for_root_returns_none_for_multi_tenant_mode() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);
        assert!(store_for_root(&state).is_none());
    }

    #[test]
    fn store_for_root_uses_base_root_in_single_tenant_mode() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), false);
        let store = store_for_root(&state).expect("store");
        assert_eq!(store.root(), temp.path());
    }

    #[test]
    fn local_auth_bootstrap_preserves_optional_tenant_fields() {
        let scoped = build_local_auth_bootstrap(Some("acct".to_string()), Some("proj".to_string()));
        assert_eq!(scoped.mode, "none");
        assert_eq!(scoped.account.as_deref(), Some("acct"));
        assert_eq!(scoped.project.as_deref(), Some("proj"));
        assert_eq!(scoped.tenant_account_claim_key, "custom:account");
        assert_eq!(scoped.tenant_project_claim_key, "custom:project");
    }

    #[test]
    fn local_realtime_bootstrap_selects_sse_with_tenant_scoped_topic() {
        let root = build_local_realtime_bootstrap(None, None);
        assert_eq!(root.mode, "sse");
        assert_eq!(root.region, "local");
        assert_eq!(root.iot_endpoint, "localhost");
        assert_eq!(root.topic, "projects/local/local/events");
        assert_eq!(root.account, "local");
        assert_eq!(root.project, "local");

        let scoped =
            build_local_realtime_bootstrap(Some("acct".to_string()), Some("proj".to_string()));
        assert_eq!(scoped.topic, "projects/acct/proj/events");
        assert_eq!(scoped.account, "acct");
        assert_eq!(scoped.project, "proj");
    }

    #[test]
    fn open_telemetry_log_requires_env_and_writes_startup_line() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let log_path = temp.path().join("logs").join("console.log");

        unsafe {
            env::remove_var("CONSOLE_LOG_PATH");
        }
        assert!(open_telemetry_log(temp.path()).is_none());

        unsafe {
            env::set_var("CONSOLE_LOG_PATH", &log_path);
        }
        let handle = open_telemetry_log(temp.path()).expect("telemetry log handle");
        drop(handle);
        let contents = std::fs::read_to_string(&log_path).expect("read log");
        assert!(contents.contains("\"type\":\"startup\""));

        unsafe {
            env::remove_var("CONSOLE_LOG_PATH");
        }
    }

    #[test]
    fn write_telemetry_log_records_null_and_json_payloads() {
        let temp = tempfile::tempdir().expect("tempdir");
        let log_path = temp.path().join("telemetry.log");
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .expect("open log");

        let mut state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), false);
        state.telemetry_log = Some(Arc::new(StdMutex::new(file)));

        write_telemetry_log(&state, &Bytes::from("   "));
        write_telemetry_log(&state, &Bytes::from(r#"{"level":"info"}"#));

        let contents = std::fs::read_to_string(&log_path).expect("read log");
        assert!(contents.contains("\"payload\":null"));
        assert!(contents.contains("\"payload\":{\"level\":\"info\"}"));
    }

    #[test]
    fn store_for_uses_tenant_root_in_multi_tenant_mode() {
        let temp = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(temp.path().join("acct").join("proj")).expect("mkdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);
        let store = store_for(&state, "acct", "proj");
        assert_eq!(
            store.root(),
            FileStore::resolve_tenant_root(temp.path(), "acct", "proj")
        );
    }

    #[test]
    fn store_for_uses_unknown_tenant_sentinel_when_directory_is_missing() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);
        let store = store_for(&state, "acct", "proj");
        assert_eq!(
            store.root(),
            temp.path().join(UNKNOWN_TENANT_DIRECTORY_NAME)
        );
    }

    #[test]
    fn store_for_uses_base_root_in_single_tenant_mode() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), false);
        let store = store_for(&state, "ignored", "ignored");
        assert_eq!(store.root(), temp.path());
    }

    #[test]
    fn serve_asset_from_filesystem_blocks_path_traversal() {
        let temp = tempfile::tempdir().expect("tempdir");
        let assets = temp.path().join("assets");
        std::fs::create_dir_all(&assets).expect("mkdir");
        std::fs::write(temp.path().join("secret.txt"), "top-secret").expect("write secret");
        let state = test_state(temp.path().to_path_buf(), assets, false);

        let response = serve_asset_from_filesystem(&state, "../secret.txt");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn serve_asset_from_filesystem_serves_existing_file() {
        let temp = tempfile::tempdir().expect("tempdir");
        let assets = temp.path().join("assets");
        std::fs::create_dir_all(&assets).expect("mkdir");
        std::fs::write(assets.join("app.js"), "console.log('ok');").expect("write asset");
        let state = test_state(temp.path().to_path_buf(), assets, false);

        let response = serve_asset_from_filesystem(&state, "app.js");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("text/javascript")
        );
    }

    #[test]
    fn serve_asset_from_filesystem_returns_not_found_for_directory_target() {
        let temp = tempfile::tempdir().expect("tempdir");
        let assets = temp.path().join("assets");
        std::fs::create_dir_all(assets.join("nested")).expect("mkdir");
        let state = test_state(temp.path().to_path_buf(), assets, false);

        let response = serve_asset_from_filesystem(&state, "nested");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn serve_asset_from_filesystem_returns_server_error_when_assets_root_missing() {
        let temp = tempfile::tempdir().expect("tempdir");
        let missing_assets = temp.path().join("missing-assets");
        let state = test_state(temp.path().to_path_buf(), missing_assets, false);

        let response = serve_asset_from_filesystem(&state, "index.html");
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn serve_asset_respects_explicit_filesystem_root() {
        let temp = tempfile::tempdir().expect("tempdir");
        let assets = temp.path().join("assets");
        std::fs::create_dir_all(&assets).expect("mkdir");
        std::fs::write(assets.join("index.html"), "<html></html>").expect("write");
        let state = test_state(temp.path().to_path_buf(), assets, false);

        let response = serve_asset(&state, "index.html");
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[test]
    fn serve_asset_prefers_embedded_when_no_explicit_root() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (telemetry_tx, _) = broadcast::channel(8);
        let (notification_tx, _) = broadcast::channel(8);
        let state = AppState {
            base_root: temp.path().to_path_buf(),
            assets_root: temp.path().join("missing-assets"),
            multi_tenant: false,
            assets_root_explicit: false,
            telemetry_tx,
            telemetry_log: None,
            notification_tx,
            snapshot_feeds: SnapshotFeedRegistry::new(),
            tenant_notifications: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            ui_state: Arc::new(tokio::sync::RwLock::new(ConsoleUiState::default())),
        };

        let response = serve_asset(&state, "index.html");
        assert_eq!(response.status(), StatusCode::OK);
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok());
        assert_eq!(content_type, Some("text/html"));
    }

    #[test]
    fn serve_asset_falls_back_to_filesystem_when_embedded_missing() {
        let temp = tempfile::tempdir().expect("tempdir");
        let assets = temp.path().join("assets");
        std::fs::create_dir_all(&assets).expect("mkdir assets");
        let (telemetry_tx, _) = broadcast::channel(8);
        let (notification_tx, _) = broadcast::channel(8);
        let state = AppState {
            base_root: temp.path().to_path_buf(),
            assets_root: assets.clone(),
            multi_tenant: false,
            assets_root_explicit: false,
            telemetry_tx,
            telemetry_log: None,
            notification_tx,
            snapshot_feeds: SnapshotFeedRegistry::new(),
            tenant_notifications: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            ui_state: Arc::new(tokio::sync::RwLock::new(ConsoleUiState::default())),
        };

        let response = serve_asset(&state, "missing-asset.js");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[cfg(feature = "embed-assets")]
    #[test]
    fn serve_asset_embedded_miss_never_reports_missing_assets_directory() {
        let temp = tempfile::tempdir().expect("tempdir");
        let (telemetry_tx, _) = broadcast::channel(8);
        let (notification_tx, _) = broadcast::channel(8);
        let state = AppState {
            base_root: temp.path().to_path_buf(),
            assets_root: temp.path().join("missing-assets"),
            multi_tenant: false,
            assets_root_explicit: false,
            telemetry_tx,
            telemetry_log: None,
            notification_tx,
            snapshot_feeds: SnapshotFeedRegistry::new(),
            tenant_notifications: Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            ui_state: Arc::new(tokio::sync::RwLock::new(ConsoleUiState::default())),
        };

        let stale = serve_asset(&state, "assets/index-OLDHASH.js");
        assert_eq!(stale.status(), StatusCode::NOT_FOUND);
        let route = serve_asset(&state, "initiatives");
        assert_eq!(route.status(), StatusCode::OK);
    }

    #[test]
    fn wiki_error_to_response_maps_status_codes() {
        let invalid = wiki_error_to_response(WikiServiceError::InvalidPath("bad".to_string()));
        let conflict = wiki_error_to_response(WikiServiceError::Conflict("exists".to_string()));
        let not_found = wiki_error_to_response(WikiServiceError::NotFound("missing".to_string()));
        let render = wiki_error_to_response(WikiServiceError::Render("render".to_string()));
        let io = wiki_error_to_response(WikiServiceError::Io("disk".to_string()));

        assert_eq!(invalid.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(conflict.status(), StatusCode::CONFLICT);
        assert_eq!(not_found.status(), StatusCode::NOT_FOUND);
        assert_eq!(render.status(), StatusCode::BAD_REQUEST);
        assert_eq!(io.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn maybe_prompt_project_repair_creates_missing_project_directories() {
        let temp = tempfile::tempdir().expect("tempdir");
        write_project_config(temp.path());
        maybe_prompt_project_repair(temp.path());

        assert!(temp.path().join("project").is_dir());
        assert!(temp.path().join("project/issues").is_dir());
        assert!(temp.path().join("project/events").is_dir());
    }

    #[tokio::test]
    async fn update_ui_state_persists_focus_and_clear_events() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        let state = test_state(root.clone(), root.clone(), false);
        let focus = NotificationEvent::IssueFocused {
            issue_id: "kanbus-123".to_string(),
            user: None,
            comment_id: Some("cmt-1".to_string()),
        };

        update_ui_state_from_event(
            &single_notification_session(&state),
            &focus,
            &state.base_root,
        )
        .await;
        let persisted = load_state(&root).expect("load state");
        assert_eq!(persisted.focused_issue_id.as_deref(), Some("kanbus-123"));
        assert_eq!(persisted.focused_comment_id.as_deref(), Some("cmt-1"));

        let clear = NotificationEvent::UiControl {
            action: UiControlAction::ClearFocus,
        };
        update_ui_state_from_event(
            &single_notification_session(&state),
            &clear,
            &state.base_root,
        )
        .await;
        let cleared = load_state(&root).expect("load cleared state");
        assert!(cleared.focused_issue_id.is_none());
        assert!(cleared.focused_comment_id.is_none());
    }

    #[tokio::test]
    async fn update_ui_state_persists_view_mode_and_search() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        let state = test_state(root.clone(), root.clone(), false);

        let view_mode = NotificationEvent::UiControl {
            action: UiControlAction::SetViewMode {
                mode: "issues".to_string(),
            },
        };
        update_ui_state_from_event(
            &single_notification_session(&state),
            &view_mode,
            &state.base_root,
        )
        .await;

        let search = NotificationEvent::UiControl {
            action: UiControlAction::SetSearch {
                query: "auth".to_string(),
            },
        };
        update_ui_state_from_event(
            &single_notification_session(&state),
            &search,
            &state.base_root,
        )
        .await;
        let persisted = load_state(&root).expect("load state");
        assert_eq!(persisted.view_mode.as_deref(), Some("issues"));
        assert_eq!(persisted.search_query.as_deref(), Some("auth"));

        let clear_search = NotificationEvent::UiControl {
            action: UiControlAction::SetSearch {
                query: String::new(),
            },
        };
        update_ui_state_from_event(
            &single_notification_session(&state),
            &clear_search,
            &state.base_root,
        )
        .await;
        let cleared = load_state(&root).expect("load cleared state");
        assert!(cleared.search_query.is_none());
    }

    #[tokio::test]
    async fn update_ui_state_ignores_non_persisted_controls() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        let state = test_state(root.clone(), root.clone(), false);
        let path = state_path(&root).expect("state path");
        assert!(!path.exists());

        let no_op = NotificationEvent::UiControl {
            action: UiControlAction::MaximizeDetail,
        };
        update_ui_state_from_event(
            &single_notification_session(&state),
            &no_op,
            &state.base_root,
        )
        .await;
        assert!(!path.exists());

        let issue_updated = NotificationEvent::IssueUpdated {
            issue_id: "kanbus-1".to_string(),
            fields_changed: vec!["status".to_string()],
            issue_data: kanbus::models::IssueData {
                identifier: "kanbus-1".to_string(),
                title: "Issue".to_string(),
                description: String::new(),
                issue_type: "task".to_string(),
                status: "open".to_string(),
                priority: 2,
                assignee: None,
                creator: None,
                parent: None,
                labels: Vec::new(),
                dependencies: Vec::new(),
                comments: Vec::new(),
                created_at: chrono::Utc::now(),
                updated_at: chrono::Utc::now(),
                closed_at: None,
                agent: None,
                right_now_summary: None,
                right_now_updated_at: None,
                custom: std::collections::BTreeMap::new(),
            },
        };
        update_ui_state_from_event(
            &single_notification_session(&state),
            &issue_updated,
            &state.base_root,
        )
        .await;
        assert!(!path.exists());
    }

    #[tokio::test]
    async fn root_notification_stream_requires_tenant_in_multi_mode() {
        use tower::ServiceExt;
        let temp = tempfile::tempdir().unwrap();
        let state = test_state(temp.path().into(), temp.path().into(), true);
        let app = tenant_api_routes().with_state(state);
        let response = app
            .oneshot(
                axum::http::Request::builder()
                    .uri("/api/events/realtime")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn root_api_endpoints_require_tenant_in_multi_tenant_mode() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);

        for uri in [
            "/api/config",
            "/api/issues",
            "/api/issues/kbs-1",
            "/api/issues/kbs-1/events?limit=10",
            "/api/events",
        ] {
            assert_eq!(
                store_api_status(state.clone(), uri).await,
                StatusCode::BAD_REQUEST,
                "{uri}"
            );
        }
    }

    #[tokio::test]
    async fn root_wiki_endpoints_require_tenant_in_multi_tenant_mode() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);

        let requests = [
            (Method::GET, "/api/wiki/pages", ""),
            (Method::GET, "/api/wiki/page?path=page.md", ""),
            (
                Method::POST,
                "/api/wiki/page",
                r#"{"path":"page.md","content":"content"}"#,
            ),
            (
                Method::PUT,
                "/api/wiki/page",
                r#"{"path":"page.md","content":"updated"}"#,
            ),
            (Method::DELETE, "/api/wiki/page?path=page.md", ""),
            (
                Method::POST,
                "/api/wiki/rename",
                r#"{"from_path":"old.md","to_path":"new.md"}"#,
            ),
            (
                Method::POST,
                "/api/wiki/render",
                r#"{"path":"page.md","content":"content"}"#,
            ),
        ];
        for (method, uri, body) in requests {
            assert_eq!(
                store_api_status_for_method(state.clone(), method.clone(), uri, body).await,
                StatusCode::BAD_REQUEST,
                "{method} {uri}"
            );
        }
    }

    #[tokio::test]
    async fn tenant_wiki_listing_resolves_the_tenant_store() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);

        assert_ne!(
            store_api_status(state, "/acct/proj/api/wiki/pages").await,
            StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn notification_and_telemetry_endpoints_return_expected_status_codes() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), false);

        let event = NotificationEvent::UiControl {
            action: UiControlAction::ReloadPage,
        };
        assert_eq!(
            post_notification(
                State(state.clone()),
                TenantSelection(None),
                Json(event.clone())
            )
            .await
            .unwrap(),
            StatusCode::OK
        );
        assert_eq!(
            post_notification(
                State(state.clone()),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Json(event),
            )
            .await
            .unwrap(),
            StatusCode::OK
        );

        assert_eq!(
            post_console_telemetry(
                State(state.clone()),
                TenantSelection(None),
                Bytes::from("{}")
            )
            .await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            post_console_telemetry(
                State(state),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Bytes::from("{}"),
            )
            .await,
            StatusCode::NO_CONTENT
        );
    }

    #[tokio::test]
    async fn ui_state_and_sse_endpoints_return_event_stream_content_type() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), false);
        {
            let mut ui_state = state.ui_state.write().await;
            ui_state.focused_issue_id = Some("kbs-88".to_string());
            ui_state.focused_comment_id = Some("comment-2".to_string());
        }

        let ui_state = get_ui_state(State(state.clone()), TenantSelection(None))
            .await
            .unwrap()
            .0;
        assert_eq!(ui_state.focused_issue_id.as_deref(), Some("kbs-88"));
        assert_eq!(ui_state.focused_comment_id.as_deref(), Some("comment-2"));

        let realtime = get_realtime_events(State(state.clone()), TenantSelection(None))
            .await
            .into_response();
        assert_eq!(realtime.status(), StatusCode::OK);
        assert_eq!(
            realtime
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("text/event-stream")
        );

        let telemetry = get_console_telemetry_events(State(state), TenantSelection(None))
            .await
            .into_response();
        assert_eq!(telemetry.status(), StatusCode::OK);
        assert_eq!(
            telemetry
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("text/event-stream")
        );
    }

    #[tokio::test]
    async fn events_stream_is_served_as_server_sent_events_for_a_single_tenant_store() {
        use tower::ServiceExt;
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-1");
        let state = test_state(root.clone(), root, false);
        let app = Router::new().merge(store_api_routes()).with_state(state);
        let request = axum::http::Request::builder()
            .uri("/api/events")
            .body(Body::empty())
            .expect("request");
        let response = app.oneshot(request).await.expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("text/event-stream")
        );
    }

    #[tokio::test]
    async fn tenant_scoped_api_endpoints_return_expected_statuses() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        write_issue(&root, "kbs-1");
        let state = test_state(root.clone(), root, false);

        for (uri, expected) in [
            ("/acct/proj/api/config", StatusCode::OK),
            ("/acct/proj/api/issues", StatusCode::OK),
            ("/acct/proj/api/issues/kbs-1", StatusCode::OK),
            ("/acct/proj/api/issues/kbs-999", StatusCode::NOT_FOUND),
            (
                "/acct/proj/api/issues/kbs-999/events?limit=10",
                StatusCode::NOT_FOUND,
            ),
            ("/api/config", StatusCode::OK),
            ("/api/issues", StatusCode::OK),
            ("/api/issues/kbs-1", StatusCode::OK),
            ("/api/issues/kbs-1/events?limit=20", StatusCode::OK),
            (
                "/acct/proj/api/issues/kbs-1/events?limit=20",
                StatusCode::OK,
            ),
        ] {
            assert_eq!(
                store_api_status(state.clone(), uri).await,
                expected,
                "{uri}"
            );
        }
    }

    #[tokio::test]
    async fn asset_route_wrappers_resolve_expected_paths() {
        let temp = tempfile::tempdir().expect("tempdir");
        let assets_root = temp.path().join("assets");
        std::fs::create_dir_all(assets_root.join("assets")).expect("mkdir assets");
        std::fs::write(assets_root.join("index.html"), "<html>ok</html>").expect("index");
        std::fs::write(assets_root.join("app.js"), "console.log('root');").expect("app");
        std::fs::write(
            assets_root.join("assets").join("client.js"),
            "console.log('public');",
        )
        .expect("public");
        let state = test_state(temp.path().to_path_buf(), assets_root, false);

        assert_eq!(
            get_index_root(State(state.clone())).await.status(),
            StatusCode::OK
        );
        assert_eq!(
            get_index(
                State(state.clone()),
                AxumPath(("acct".to_string(), "proj".to_string()))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            get_asset(
                State(state.clone()),
                AxumPath(("acct".to_string(), "proj".to_string(), "app.js".to_string()))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            get_public_asset(State(state.clone()), AxumPath("client.js".to_string()))
                .await
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            get_asset_root(
                State(state.clone()),
                axum::extract::OriginalUri(axum::http::Uri::from_static("/"))
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            get_asset_root(
                State(state),
                axum::extract::OriginalUri(axum::http::Uri::from_static("/missing.js"))
            )
            .await
            .status(),
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn favicon_returns_no_content_when_missing_and_ok_when_present() {
        let temp = tempfile::tempdir().expect("tempdir");
        let assets_root = temp.path().join("assets");
        std::fs::create_dir_all(&assets_root).expect("mkdir assets");
        let state = test_state(temp.path().to_path_buf(), assets_root.clone(), false);

        assert_eq!(
            get_favicon(State(state.clone())).await.status(),
            StatusCode::NO_CONTENT
        );

        std::fs::write(assets_root.join("favicon.ico"), vec![0_u8, 1_u8]).expect("favicon");
        assert_eq!(get_favicon(State(state)).await.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn tenant_scoped_wiki_endpoints_support_full_round_trip() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        let state = test_state(root.clone(), root, false);

        assert_eq!(
            post_wiki_page(
                State(state.clone()),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Json(WikiCreateRequest {
                    path: "page.md".to_string(),
                    content: Some("hello".to_string()),
                    overwrite: Some(false),
                }),
            )
            .await
            .status(),
            StatusCode::CREATED
        );
        assert_eq!(
            get_wiki_pages(
                State(state.clone()),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            get_wiki_page(
                State(state.clone()),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Query(WikiPathQuery {
                    path: "page.md".to_string(),
                }),
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            put_wiki_page(
                State(state.clone()),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Json(WikiUpdateRequest {
                    path: "page.md".to_string(),
                    content: "updated".to_string(),
                }),
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            post_wiki_rename(
                State(state.clone()),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Json(WikiRenameRequest {
                    from_path: "page.md".to_string(),
                    to_path: "renamed.md".to_string(),
                    overwrite: Some(false),
                }),
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            post_wiki_render(
                State(state.clone()),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Json(WikiRenderRequestPayload {
                    path: "renamed.md".to_string(),
                    content: None,
                }),
            )
            .await
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            delete_wiki_page(
                State(state),
                TenantSelection(Some(("acct".to_string(), "proj".to_string()))),
                Query(WikiPathQuery {
                    path: "renamed.md".to_string(),
                }),
            )
            .await
            .status(),
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn post_render_d2_returns_service_unavailable_when_binary_is_missing() {
        let _guard = env_guard();
        let prior_path = std::env::var("PATH").ok();
        unsafe {
            std::env::set_var("PATH", "");
        }
        let status = post_render_d2(Bytes::from(r#"{"source":"a -> b"}"#))
            .await
            .status();
        if let Some(path) = prior_path {
            unsafe {
                std::env::set_var("PATH", path);
            }
        } else {
            unsafe {
                std::env::remove_var("PATH");
            }
        }
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn post_render_d2_returns_bad_request_for_invalid_json_and_missing_source() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let bin_dir = install_fake_d2(
            temp.path(),
            "#!/bin/sh\n# fake d2\noutput=\"${@: -1}\"\nprintf '<svg></svg>' > \"$output\"\n",
        );
        let prior_path = prepend_path(&bin_dir);

        let invalid = post_render_d2(Bytes::from("not-json"));
        assert_eq!(invalid.await.status(), StatusCode::BAD_REQUEST);

        let missing_source = post_render_d2(Bytes::from(r#"{"theme":"dark"}"#));
        assert_eq!(missing_source.await.status(), StatusCode::BAD_REQUEST);

        if let Some(path) = prior_path {
            unsafe {
                std::env::set_var("PATH", path);
            }
        } else {
            unsafe {
                std::env::remove_var("PATH");
            }
        }
    }

    #[tokio::test]
    async fn post_render_d2_returns_svg_payload_when_fake_binary_succeeds() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let bin_dir = install_fake_d2(
            temp.path(),
            "#!/bin/sh\nset -e\nif [ \"$1\" = \"--dark-theme\" ]; then\n  output=\"$4\"\nelse\n  output=\"$3\"\nfi\nprintf '<svg data-theme=\"ok\"></svg>' > \"$output\"\n",
        );
        let prior_path = prepend_path(&bin_dir);

        let response = post_render_d2(Bytes::from(r#"{"source":"a -> b","theme":"dark"}"#)).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body bytes");
        let parsed: serde_json::Value = serde_json::from_slice(&body).expect("json body");
        assert_eq!(parsed["svg"], "<svg data-theme=\"ok\"></svg>");

        if let Some(path) = prior_path {
            unsafe {
                std::env::set_var("PATH", path);
            }
        } else {
            unsafe {
                std::env::remove_var("PATH");
            }
        }
    }

    #[tokio::test]
    async fn post_render_d2_returns_bad_request_when_renderer_fails() {
        let _guard = env_guard();
        let temp = tempfile::tempdir().expect("tempdir");
        let bin_dir = install_fake_d2(temp.path(), "#!/bin/sh\necho 'syntax error' 1>&2\nexit 2\n");
        let prior_path = prepend_path(&bin_dir);

        let response = post_render_d2(Bytes::from(r#"{"source":"a -> b"}"#)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body bytes");
        let parsed: serde_json::Value = serde_json::from_slice(&body).expect("json body");
        assert!(parsed["error"]
            .as_str()
            .unwrap_or_default()
            .contains("D2 rendering failed"));

        if let Some(path) = prior_path {
            unsafe {
                std::env::set_var("PATH", path);
            }
        } else {
            unsafe {
                std::env::remove_var("PATH");
            }
        }
    }

    async fn tenant_api_response(
        state: AppState,
        method: Method,
        uri: &str,
        json_body: &'static str,
    ) -> (StatusCode, Vec<u8>) {
        use tower::ServiceExt;
        let app = Router::new()
            .merge(tenant_api_routes())
            .nest("/:account/:project", tenant_api_routes())
            .with_state(state);
        let mut request = axum::http::Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(json_body))
            .expect("request");
        request
            .extensions_mut()
            .insert(ConnectInfo(loopback_addr()));
        let response = app.oneshot(request).await.expect("response");
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, body.to_vec())
    }

    #[tokio::test]
    async fn realtime_bootstrap_serves_root_and_tenant_routes_with_tenant_scope() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);

        let (root_status, root_body) =
            tenant_api_response(state.clone(), Method::GET, "/api/realtime/bootstrap", "").await;
        assert_eq!(root_status, StatusCode::OK);
        let root_json: JsonValue = serde_json::from_slice(&root_body).expect("json");
        assert_eq!(root_json["account"], "local");
        assert_eq!(root_json["project"], "local");

        let (tenant_status, tenant_body) = tenant_api_response(
            state.clone(),
            Method::GET,
            "/acct/proj/api/realtime/bootstrap",
            "",
        )
        .await;
        assert_eq!(tenant_status, StatusCode::OK);
        let tenant_json: JsonValue = serde_json::from_slice(&tenant_body).expect("json");
        assert_eq!(tenant_json["account"], "acct");
        assert_eq!(tenant_json["project"], "proj");

        let (invalid_status, _) = tenant_api_response(
            state,
            Method::GET,
            "/bad%20segment/proj/api/realtime/bootstrap",
            "",
        )
        .await;
        assert_eq!(invalid_status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn console_telemetry_post_serves_root_and_tenant_routes_with_tenant_scope() {
        let temp = tempfile::tempdir().expect("tempdir");
        let state = test_state(temp.path().to_path_buf(), temp.path().to_path_buf(), true);
        let mut receiver = state.telemetry_tx.subscribe();

        let (root_status, _) =
            tenant_api_response(state.clone(), Method::POST, "/api/telemetry/console", "{}").await;
        assert_eq!(root_status, StatusCode::NO_CONTENT);
        let root_message: JsonValue =
            serde_json::from_str(&receiver.recv().await.expect("message")).expect("json");
        assert!(root_message.get("account").is_none());

        let (tenant_status, _) = tenant_api_response(
            state.clone(),
            Method::POST,
            "/acct/proj/api/telemetry/console",
            "{}",
        )
        .await;
        assert_eq!(tenant_status, StatusCode::NO_CONTENT);
        let tenant_message: JsonValue =
            serde_json::from_str(&receiver.recv().await.expect("message")).expect("json");
        assert_eq!(tenant_message["account"], "acct");
        assert_eq!(tenant_message["project"], "proj");

        let (invalid_status, _) = tenant_api_response(
            state,
            Method::POST,
            "/bad%20segment/proj/api/telemetry/console",
            "{}",
        )
        .await;
        assert_eq!(invalid_status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn auth_bootstrap_endpoints_expose_expected_account_project_scope() {
        let root = get_auth_bootstrap(TenantSelection(None)).await.0;
        assert!(root.account.is_none());
        assert!(root.project.is_none());
        assert_eq!(root.mode, "none");

        let scoped = get_auth_bootstrap(TenantSelection(Some((
            "acct".to_string(),
            "proj".to_string(),
        ))))
        .await
        .0;
        assert_eq!(scoped.account.as_deref(), Some("acct"));
        assert_eq!(scoped.project.as_deref(), Some("proj"));
        assert_eq!(scoped.mode, "none");
    }

    #[tokio::test]
    async fn issue_events_return_not_found_for_a_missing_issue_on_root_and_tenant_routes() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        setup_project_root(&root);
        let single_tenant = test_state(root.clone(), root.clone(), false);
        assert_eq!(
            store_api_status(single_tenant, "/api/issues/missing/events").await,
            StatusCode::NOT_FOUND
        );

        let tenant_dir = FileStore::resolve_tenant_root(&root, "acct", "proj");
        setup_project_root(&tenant_dir);
        let multi_tenant = test_state(root.clone(), root, true);
        assert_eq!(
            store_api_status(multi_tenant, "/acct/proj/api/issues/missing/events").await,
            StatusCode::NOT_FOUND
        );
    }

    #[tokio::test]
    async fn events_stream_is_served_for_a_tenant_store_in_multi_tenant_mode() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        let tenant_dir = FileStore::resolve_tenant_root(&root, "acct", "proj");
        setup_project_root(&tenant_dir);
        write_issue(&tenant_dir, "kbs-1");
        let state = test_state(root.clone(), root, true);
        assert_eq!(
            store_api_status(state, "/acct/proj/api/events").await,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn post_render_d2_returns_bad_request_for_invalid_json() {
        let _guard = env_guard();
        let response = post_render_d2(Bytes::from(r#"{"source":"#)).await;
        let status = response.status();
        assert!(status == StatusCode::BAD_REQUEST || status == StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn snapshot_routes_return_server_error_when_the_project_cannot_be_loaded() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().canonicalize().expect("canonical root");
        let state = test_state(root.clone(), root, false);
        for uri in ["/api/issues", "/api/config"] {
            assert_eq!(
                store_api_status(state.clone(), uri).await,
                StatusCode::INTERNAL_SERVER_ERROR,
                "{uri}"
            );
        }
    }
}
