//! Moving a whole board through the API: create-only import, paged export, and resumable
//! rebuilds of the derived state (catalog cards and relations records) so that no client or
//! agent ever needs storage credentials. Every route here needs the provisioning capability
//! for the addressed board.
//!
//! Each rebuild answers `{processed, complete, next_cursor}`; the caller repeats the request
//! with the returned cursor until `complete` is true, because one request is bounded by the
//! function timeout. Rebuilds are idempotent and safe while writers run.

use super::*;
use base64::engine::general_purpose::STANDARD;
use virtuus_store::{content_hash, validate_fields, Card, Catalog};

const RELATIONS_STATE_PATH: &str = "relations-state.json";
const IMPORT_MAX_OBJECTS: usize = 200;
const IMPORT_MAX_BYTES: usize = 1_400_000;
const EXPORT_MAX_BYTES: usize = 1_400_000;
const EXPORT_PAGE_LIMIT: usize = 100;
const REBUILD_PAGE: usize = 100;
const LISTED_CONFLICTS: usize = 10;
const CARD_FIELD_PATHS: [&str; 9] = [
    "type",
    "status",
    "id",
    "identifier",
    "assignee",
    "priority",
    "parent",
    "updated_at",
    "title",
];

fn require_provisioning(request: &ApiRequest) -> Result<(), ApiError> {
    if request.principal.provision {
        Ok(())
    } else {
        Err(forbidden())
    }
}

fn cursor_from(body: &Value) -> Result<Option<String>, ApiError> {
    match body.get("cursor") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(cursor)) => Ok(Some(cursor.clone())),
        Some(_) => Err(invalid("cursor must be a string.")),
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelationsState {
    version: u32,
}

#[derive(Serialize, Deserialize)]
struct CatalogCursor {
    phase: String,
    after: Option<String>,
}

fn event_path_matches(path: &str, value: &Value) -> bool {
    let field = |name: &str| value.get(name).and_then(Value::as_str);
    match (field("occurred_at"), field("event_id")) {
        (Some(occurred_at), Some(event_id)) => path.ends_with(&format!(
            "/events/{}",
            event_filename(occurred_at, event_id)
        )),
        _ => false,
    }
}

struct PendingImport {
    path: String,
    bytes: Vec<u8>,
    content_type: &'static str,
}

impl ScopedApi {
    async fn board_configuration_or_imported(
        &self,
        objects: &[(String, Vec<u8>)],
    ) -> Result<ProjectConfiguration, ApiError> {
        if let Some((_, bytes)) = objects.iter().find(|(path, _)| path == ".kanbus.yml") {
            return parse_board_configuration(bytes)
                .map_err(|message| ApiError::new(422, "invalid_configuration", message));
        }
        self.configuration().await.map_err(|error| {
            if error.status == 404 || error.status == 503 {
                ApiError::new(
                    409,
                    "configuration_required",
                    "Import .kanbus.yml before the issues and events of a board.",
                )
            } else {
                error
            }
        })
    }

    pub(crate) async fn import_objects(&self, request: &ApiRequest) -> Result<Value, ApiError> {
        require_provisioning(request)?;
        let entries = request
            .body
            .get("objects")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("objects must be an array."))?;
        if entries.is_empty() || entries.len() > IMPORT_MAX_OBJECTS {
            return Err(invalid(
                "Send between 1 and 200 objects per import request.",
            ));
        }
        let dry_run = request.body.get("dry_run") == Some(&json!(true));
        let mut decoded: Vec<(String, Vec<u8>)> = Vec::new();
        let mut total = 0usize;
        for entry in entries {
            let text = |name: &str| {
                entry
                    .get(name)
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid(format!("Each object needs {name}.")))
            };
            let path = text("path")?;
            safe_relative_path(path)?;
            let bytes = STANDARD
                .decode(text("content")?)
                .map_err(|_| invalid("content must be base64."))?;
            if bytes.len() > MAX_CANONICAL_OBJECT_BYTES {
                return Err(ReadBudget::default().exceeded("object_bytes"));
            }
            if content_hash(&bytes) != text("sha256")? {
                return Err(ApiError::new(
                    422,
                    "hash_mismatch",
                    format!("The content of {path} does not match its sha256."),
                ));
            }
            total += bytes.len();
            if total > IMPORT_MAX_BYTES {
                return Err(ReadBudget::default().exceeded("import_bytes"));
            }
            decoded.push((path.to_string(), bytes));
        }
        let configuration = self.board_configuration_or_imported(&decoded).await?;
        let issues_prefix = format!("{}/issues/", configuration.project_directory);
        let events_prefix = format!("{}/events/", configuration.project_directory);
        let mut pending = Vec::new();
        for (path, bytes) in decoded {
            let content_type = if path == ".kanbus.yml" {
                parse_board_configuration(&bytes)
                    .map_err(|message| ApiError::new(422, "invalid_configuration", message))?;
                "application/yaml"
            } else if path.starts_with(&issues_prefix) && path.ends_with(".json") {
                let issue: IssueData = serde_json::from_slice(&bytes).map_err(|error| {
                    ApiError::new(422, "invalid_issue", format!("{path}: {error}"))
                })?;
                validate_issue_identifier(&issue.identifier)?;
                if path != format!("{issues_prefix}{}.json", issue.identifier) {
                    return Err(ApiError::new(
                        422,
                        "invalid_issue",
                        format!("{path} does not match the identity inside it."),
                    ));
                }
                "application/json"
            } else if path.starts_with(&events_prefix) && path.ends_with(".json") {
                let value: Value = serde_json::from_slice(&bytes).map_err(|error| {
                    ApiError::new(422, "invalid_event", format!("{path}: {error}"))
                })?;
                if value.get("issue_id").and_then(Value::as_str).is_none()
                    || !event_path_matches(&path, &value)
                {
                    return Err(ApiError::new(
                        422,
                        "invalid_event",
                        format!("{path} does not match the identity inside it."),
                    ));
                }
                "application/json"
            } else {
                return Err(ApiError::new(
                    422,
                    "path_not_importable",
                    format!("{path} is not .kanbus.yml, an issue or an event of this board."),
                ));
            };
            pending.push(PendingImport {
                path,
                bytes,
                content_type,
            });
        }
        let mut conflicts = Vec::new();
        let mut to_create = Vec::new();
        let mut unchanged = 0;
        for item in pending {
            let existing = self
                .object_store
                .get_bounded(&self.scope, &item.path, MAX_CANONICAL_OBJECT_BYTES)
                .await
                .map_err(storage_error)?;
            match existing {
                Some(existing) if existing.bytes == item.bytes => unchanged += 1,
                Some(_) => conflicts.push(item.path),
                None => to_create.push(item),
            }
        }
        if !conflicts.is_empty() {
            let listed: Vec<&str> = conflicts
                .iter()
                .take(LISTED_CONFLICTS)
                .map(String::as_str)
                .collect();
            return Err(ApiError::new(
                409,
                "import_conflict",
                format!(
                    "{} object(s) already exist with different content; nothing was imported: {}",
                    conflicts.len(),
                    listed.join(", ")
                ),
            ));
        }
        let created = to_create.len();
        if !dry_run {
            for item in to_create {
                match self
                    .object_store
                    .put(
                        &self.scope,
                        &item.path,
                        &item.bytes,
                        item.content_type,
                        WriteCondition::Absent,
                        None,
                    )
                    .await
                {
                    Ok(_) => {}
                    Err(StoreError::Conflict) => {
                        let current = self
                            .object_store
                            .get_bounded(&self.scope, &item.path, MAX_CANONICAL_OBJECT_BYTES)
                            .await
                            .map_err(storage_error)?;
                        if current.is_none_or(|current| current.bytes != item.bytes) {
                            return Err(ApiError::new(
                                409,
                                "import_conflict",
                                format!(
                                    "{} was created concurrently with other content.",
                                    item.path
                                ),
                            ));
                        }
                    }
                    Err(error) => return Err(storage_error(error)),
                }
            }
        }
        Ok(json!({"dry_run":dry_run,"created":created,"unchanged":unchanged}))
    }

    pub(crate) async fn export_objects(&self, request: &ApiRequest) -> Result<Value, ApiError> {
        require_provisioning(request)?;
        if request
            .query
            .keys()
            .any(|key| key != "cursor" && key != "limit")
        {
            return Err(invalid("Unknown query parameter."));
        }
        let limit = request
            .query
            .get("limit")
            .map(|value| value.parse::<usize>())
            .transpose()
            .map_err(|_| invalid("Invalid limit."))?
            .unwrap_or(EXPORT_PAGE_LIMIT);
        if !(1..=EXPORT_PAGE_LIMIT).contains(&limit) {
            return Err(invalid("Limit must be between 1 and 100."));
        }
        let page = self
            .store
            .list(
                &self.scope,
                "",
                request.query.get("cursor").map(String::as_str),
                limit,
            )
            .await
            .map_err(storage_error)?;
        let mut objects = Vec::new();
        let mut total = 0usize;
        let mut last_path = request.query.get("cursor").cloned();
        let mut stopped_early = false;
        for path in page.paths {
            let Some(object) = self
                .store
                .get_bounded(&self.scope, &path, MAX_CANONICAL_OBJECT_BYTES)
                .await
                .map_err(storage_error)?
            else {
                last_path = Some(path);
                continue;
            };
            if !objects.is_empty() && total + object.bytes.len() > EXPORT_MAX_BYTES {
                stopped_early = true;
                break;
            }
            total += object.bytes.len();
            objects.push(json!({
                "path": path,
                "sha256": content_hash(&object.bytes),
                "content": STANDARD.encode(&object.bytes),
            }));
            last_path = Some(path);
        }
        let next_cursor = if stopped_early {
            last_path
        } else {
            page.next_cursor
        };
        Ok(json!({"objects":objects,"next_cursor":next_cursor}))
    }

    async fn catalog_handle(&self) -> Result<Arc<dyn Catalog>, ApiError> {
        self.catalog
            .clone()
            .ok_or_else(|| ApiError::new(404, "not_found", "Route not found."))
    }

    pub(crate) async fn rebuild_catalog(
        &self,
        configuration: &ProjectConfiguration,
        request: &ApiRequest,
    ) -> Result<Value, ApiError> {
        require_provisioning(request)?;
        let catalog = self.catalog_handle().await?;
        let prefix = format!("{}/issues/", configuration.project_directory);
        let state = match cursor_from(&request.body)? {
            None => CatalogCursor {
                phase: "issues".into(),
                after: None,
            },
            Some(text) => serde_json::from_str(&text).map_err(|_| invalid("Invalid cursor."))?,
        };
        let mut processed = 0;
        let (phase, next_after) = match state.phase.as_str() {
            "issues" => {
                let page = self
                    .store
                    .list(&self.scope, &prefix, state.after.as_deref(), REBUILD_PAGE)
                    .await
                    .map_err(storage_error)?;
                for path in page.paths.iter().filter(|path| path.ends_with(".json")) {
                    self.project_card(&catalog, path).await?;
                    processed += 1;
                }
                match page.next_cursor {
                    Some(cursor) => ("issues", Some(cursor)),
                    None => ("stale", None),
                }
            }
            "stale" => {
                let page = catalog
                    .query(
                        &self.scope,
                        &CatalogQuery::default(),
                        state.after.as_deref(),
                        REBUILD_PAGE,
                    )
                    .await
                    .map_err(storage_error)?;
                for card in page
                    .cards
                    .iter()
                    .filter(|card| card.path.starts_with(&prefix))
                {
                    let exists = self
                        .store
                        .get_bounded(&self.scope, &card.path, 1)
                        .await
                        .map(|object| object.is_some())
                        .or_else(|error| match error {
                            StoreError::TooLarge { .. } => Ok(true),
                            other => Err(other),
                        })
                        .map_err(storage_error)?;
                    if !exists {
                        match catalog
                            .delete(&self.scope, &card.path, &card.revision)
                            .await
                        {
                            Ok(()) | Err(StoreError::Conflict) => {}
                            Err(error) => return Err(storage_error(error)),
                        }
                    }
                    processed += 1;
                }
                match page.next_cursor {
                    Some(cursor) => ("stale", Some(cursor)),
                    None => ("done", None),
                }
            }
            _ => return Err(invalid("Invalid cursor.")),
        };
        let complete = phase == "done";
        let next_cursor = (!complete).then(|| {
            serde_json::to_string(&CatalogCursor {
                phase: phase.into(),
                after: next_after,
            })
            .unwrap()
        });
        Ok(json!({"processed":processed,"complete":complete,"next_cursor":next_cursor}))
    }

    async fn project_card(&self, catalog: &Arc<dyn Catalog>, path: &str) -> Result<(), ApiError> {
        for _ in 0..8 {
            let prior = catalog
                .get(&self.scope, path)
                .await
                .map_err(storage_error)?;
            let Some(object) = self
                .store
                .get_bounded(&self.scope, path, MAX_CANONICAL_OBJECT_BYTES)
                .await
                .map_err(storage_error)?
            else {
                return Ok(());
            };
            let value: Value = serde_json::from_slice(&object.bytes).map_err(|_| {
                ApiError::new(503, "invalid_issue", format!("{path} is not valid JSON."))
            })?;
            let mut field_paths: Vec<String> = CARD_FIELD_PATHS
                .iter()
                .map(|name| name.to_string())
                .collect();
            if let Some(prior) = &prior {
                field_paths.extend(prior.fields.keys().cloned());
                field_paths.extend(prior.omitted_fields.iter().cloned());
            }
            let mut fields = BTreeMap::new();
            let mut omitted_fields = Vec::new();
            let mut seen = HashSet::new();
            for field in field_paths {
                if !seen.insert(field.clone()) {
                    continue;
                }
                let mut current = &value;
                let mut present = true;
                for segment in field.split('.') {
                    match current.get(segment) {
                        Some(next) => current = next,
                        None => {
                            present = false;
                            break;
                        }
                    }
                }
                if !present || current.is_array() || current.is_object() {
                    continue;
                }
                fields.insert(field.clone(), current.clone());
                if validate_fields(&fields).is_err() {
                    fields.remove(&field);
                    omitted_fields.push(field);
                }
            }
            let card = Card {
                path: path.to_string(),
                revision: object.revision.clone(),
                hash: content_hash(&object.bytes),
                byte_length: object.bytes.len() as u64,
                fields,
                omitted_fields,
            };
            let condition = prior
                .map(|prior| WriteCondition::Revision(prior.revision))
                .unwrap_or(WriteCondition::Absent);
            match catalog.put(&self.scope, &card, condition).await {
                Ok(()) => return Ok(()),
                Err(StoreError::Conflict) => continue,
                Err(error) => return Err(storage_error(error)),
            }
        }
        Err(ApiError::new(
            409,
            "catalog_contended",
            "The catalog changed during the rebuild; retry.",
        ))
    }

    pub(crate) async fn relations_index_is_built(&self) -> Result<bool, ApiError> {
        let Some(object) = self
            .object_store
            .get_control(&self.scope, RELATIONS_STATE_PATH)
            .await
            .map_err(storage_error)?
        else {
            return Ok(false);
        };
        serde_json::from_slice::<RelationsState>(&object.bytes).map_err(|_| {
            ApiError::new(
                503,
                "invalid_relations",
                "Relations state is not valid JSON.",
            )
        })?;
        Ok(true)
    }

    pub(crate) async fn mark_relations_index_built(&self) -> Result<(), ApiError> {
        match self
            .object_store
            .put_control(
                &self.scope,
                RELATIONS_STATE_PATH,
                &json_bytes(&RelationsState { version: 1 }),
                WriteCondition::Absent,
            )
            .await
        {
            Ok(_) | Err(StoreError::Conflict) => Ok(()),
            Err(error) => Err(storage_error(error)),
        }
    }

    pub(crate) async fn rebuild_relations(
        &self,
        configuration: &ProjectConfiguration,
        request: &ApiRequest,
    ) -> Result<Value, ApiError> {
        require_provisioning(request)?;
        let page = self
            .store
            .list(
                &self.scope,
                &format!("{}/issues/", configuration.project_directory),
                cursor_from(&request.body)?.as_deref(),
                REBUILD_PAGE,
            )
            .await
            .map_err(storage_error)?;
        let mut budget = ReadBudget::default();
        let mut targets: BTreeMap<String, Vec<(relations::RelationKind, String)>> = BTreeMap::new();
        let mut processed = 0;
        for path in page.paths.iter().filter(|path| path.ends_with(".json")) {
            budget.before_read()?;
            let Some(object) = self
                .store
                .get_bounded(&self.scope, path, budget.maximum_bytes())
                .await
                .map_err(|error| budget.read_error(error))?
            else {
                continue;
            };
            budget.accept(&object)?;
            let issue: IssueData = serde_json::from_slice(&object.bytes)
                .map_err(|error| ApiError::new(503, "invalid_issue", error.to_string()))?;
            processed += 1;
            if let Some(parent) = &issue.parent {
                targets
                    .entry(parent.clone())
                    .or_default()
                    .push((relations::RelationKind::Child, issue.identifier.clone()));
            }
            for link in &issue.dependencies {
                targets
                    .entry(link.target.clone())
                    .or_default()
                    .push((relations::RelationKind::Dependent, issue.identifier.clone()));
            }
        }
        for (target, sources) in targets {
            validate_issue_identifier(&target)?;
            self.add_rebuilt_relations(&target, sources).await?;
        }
        let complete = page.next_cursor.is_none();
        if complete {
            self.mark_relations_index_built().await?;
        }
        Ok(json!({"processed":processed,"complete":complete,"next_cursor":page.next_cursor}))
    }
}
