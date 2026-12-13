//! Per-issue history index: control objects that list the event files of each issue so a
//! history read costs the length of that one history, never the size of the board.
//!
//! The canonical event files keep their ordinary paths and bytes. Each issue has one
//! control object, `history/<issue id>.json`, listing the paths of its events. A write adds
//! its event entries to the index before the canonical commit, so the index is always a
//! superset of the committed events; a reader skips entries whose object does not exist,
//! which is what an in-flight or abandoned request leaves behind. A board-level state
//! object, `history-state.json`, records that the index covers the whole board; boards
//! created before the index existed receive it from the resumable rebuild route.

use super::*;

const HISTORY_PREFIX: &str = "history/";
const HISTORY_STATE_PATH: &str = "history-state.json";
const HISTORY_ATTEMPTS: usize = 16;
const HISTORY_PAGE_LIMIT: usize = 100;
const REBUILD_PATHS_PER_REQUEST: usize = 500;

#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct HistoryIndex {
    #[serde(default)]
    event_paths: Vec<String>,
}

impl HistoryIndex {
    fn insert(&mut self, path: String) -> bool {
        match self.event_paths.binary_search(&path) {
            Ok(_) => false,
            Err(position) => {
                self.event_paths.insert(position, path);
                true
            }
        }
    }
}

fn event_filename_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoryState {
    version: u32,
}

fn history_path(identifier: &str) -> String {
    format!("{HISTORY_PREFIX}{identifier}.json")
}

fn history_index_not_built() -> ApiError {
    ApiError::new(
        409,
        "history_index_not_built",
        "This board has no history index yet. A provisioning principal must run POST /api/board/history-index/rebuild until it reports complete.",
    )
}

fn invalid_history(message: &'static str) -> ApiError {
    ApiError::new(503, "invalid_history_index", message)
}

fn event_path(configuration: &ProjectConfiguration, event: &EventRecord) -> String {
    format!(
        "{}/events/{}",
        configuration.project_directory,
        event_filename(&event.occurred_at, &event.event_id)
    )
}

impl ScopedApi {
    async fn load_history_index(
        &self,
        identifier: &str,
    ) -> Result<Option<(HistoryIndex, String)>, ApiError> {
        let Some(object) = self
            .object_store
            .get_control(&self.scope, &history_path(identifier))
            .await
            .map_err(storage_error)?
        else {
            return Ok(None);
        };
        let index = serde_json::from_slice(&object.bytes)
            .map_err(|_| invalid_history("History index is not valid JSON."))?;
        Ok(Some((index, object.revision)))
    }

    pub(crate) async fn record_history_entries(
        &self,
        identifier: &str,
        entries: Vec<String>,
    ) -> Result<(), ApiError> {
        if entries.is_empty() {
            return Ok(());
        }
        for _ in 0..HISTORY_ATTEMPTS {
            let (mut index, condition) = match self.load_history_index(identifier).await? {
                Some((index, revision)) => (index, WriteCondition::Revision(revision)),
                None => (HistoryIndex::default(), WriteCondition::Absent),
            };
            let mut changed = false;
            for entry in &entries {
                changed |= index.insert(entry.clone());
            }
            if !changed {
                return Ok(());
            }
            let bytes = json_bytes(&index);
            if bytes.len() > MAX_CANONICAL_OBJECT_BYTES {
                return Err(ApiError::new(
                    422,
                    "history_index_full",
                    "This issue has more history than one index can hold.",
                ));
            }
            match self
                .object_store
                .put_control(&self.scope, &history_path(identifier), &bytes, condition)
                .await
            {
                Ok(_) => return Ok(()),
                Err(StoreError::Conflict) => continue,
                Err(error) => return Err(storage_error(error)),
            }
        }
        Err(ApiError::new(
            409,
            "history_index_contended",
            "The history index is being updated by other writers; retry.",
        ))
    }

    pub(crate) async fn record_history_for_events(
        &self,
        configuration: &ProjectConfiguration,
        events: &[EventRecord],
    ) -> Result<(), ApiError> {
        let mut by_issue: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for event in events {
            by_issue
                .entry(event.issue_id.as_str())
                .or_default()
                .push(event_path(configuration, event));
        }
        for (identifier, entries) in by_issue {
            self.record_history_entries(identifier, entries).await?;
        }
        Ok(())
    }

    pub(crate) async fn mark_history_index_built(&self) -> Result<(), ApiError> {
        let bytes = json_bytes(&HistoryState { version: 1 });
        match self
            .object_store
            .put_control(
                &self.scope,
                HISTORY_STATE_PATH,
                &bytes,
                WriteCondition::Absent,
            )
            .await
        {
            Ok(_) | Err(StoreError::Conflict) => Ok(()),
            Err(error) => Err(storage_error(error)),
        }
    }

    async fn history_index_is_built(&self) -> Result<bool, ApiError> {
        let Some(object) = self
            .object_store
            .get_control(&self.scope, HISTORY_STATE_PATH)
            .await
            .map_err(storage_error)?
        else {
            return Ok(false);
        };
        serde_json::from_slice::<HistoryState>(&object.bytes)
            .map_err(|_| invalid_history("History state is not valid JSON."))?;
        Ok(true)
    }

    pub(crate) async fn events(
        &self,
        configuration: &ProjectConfiguration,
        identifier: &str,
        query: &BTreeMap<String, String>,
    ) -> Result<Value, ApiError> {
        issue_path(configuration, identifier)?;
        if query.keys().any(|key| key != "limit" && key != "before") {
            return Err(invalid("Unknown query parameter."));
        }
        let limit = query
            .get("limit")
            .map(|value| value.parse::<usize>())
            .transpose()
            .map_err(|_| invalid("Invalid limit."))?
            .unwrap_or(HISTORY_PAGE_LIMIT);
        if !(1..=HISTORY_PAGE_LIMIT).contains(&limit) {
            return Err(invalid("Limit must be between 1 and 100."));
        }
        let before = query.get("before").map(String::as_str);
        if before.is_some_and(|name| name.is_empty() || name.contains('/')) {
            return Err(invalid("Invalid before cursor."));
        }
        if !self.history_index_is_built().await? {
            return Err(history_index_not_built());
        }
        let index = self
            .load_history_index(identifier)
            .await?
            .map(|(index, _)| index)
            .unwrap_or_default();
        let mut budget = ReadBudget::default();
        let mut events = Vec::new();
        let mut last_filename = None;
        let mut more = false;
        for path in index
            .event_paths
            .iter()
            .rev()
            .filter(|path| before.is_none_or(|before| event_filename_of(path) < before))
        {
            if events.len() == limit {
                more = true;
                break;
            }
            last_filename = Some(event_filename_of(path).to_string());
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
            let value: Value = serde_json::from_slice(&object.bytes)
                .map_err(|error| invalid(error.to_string()))?;
            events.push(value);
        }
        if events.is_empty() && !more && before.is_none() {
            self.issue(configuration, identifier).await?;
        }
        let next_before = if more { last_filename } else { None };
        Ok(json!({"issue_id":identifier,"events":events,"next_before":next_before,"cost":budget}))
    }

    pub(crate) async fn rebuild_history_index(
        &self,
        configuration: &ProjectConfiguration,
        request: &ApiRequest,
    ) -> Result<Value, ApiError> {
        if !request.principal.provision {
            return Err(forbidden());
        }
        let resume_after = match request.body.get("cursor") {
            None | Some(Value::Null) => None,
            Some(Value::String(cursor)) => Some(cursor.clone()),
            Some(_) => return Err(invalid("cursor must be a string.")),
        };
        let mut cursor = resume_after;
        let mut budget = ReadBudget::default();
        let mut by_issue: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut processed = 0;
        let mut complete = false;
        'pages: while processed < REBUILD_PATHS_PER_REQUEST {
            let page = self
                .store
                .list(
                    &self.scope,
                    &format!("{}/events/", configuration.project_directory),
                    cursor.as_deref(),
                    100,
                )
                .await
                .map_err(storage_error)?;
            for path in &page.paths {
                if budget.maximum_bytes() < MAX_CANONICAL_OBJECT_BYTES {
                    break 'pages;
                }
                processed += 1;
                cursor = Some(path.clone());
                if !path.ends_with(".json") {
                    continue;
                }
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
                let value: Value = serde_json::from_slice(&object.bytes).map_err(|_| {
                    ApiError::new(
                        503,
                        "invalid_event",
                        format!("Event {path} is not valid JSON."),
                    )
                })?;
                let field =
                    |name: &str| value.get(name).and_then(Value::as_str).map(str::to_string);
                let Some(issue_id) = field("issue_id") else {
                    return Err(ApiError::new(
                        503,
                        "invalid_event",
                        format!("Event {path} lacks issue_id."),
                    ));
                };
                by_issue.entry(issue_id).or_default().push(path.clone());
            }
            if page.next_cursor.is_none() {
                cursor = None;
                complete = true;
                break;
            }
            cursor = page.next_cursor;
        }
        for (identifier, entries) in by_issue {
            validate_issue_identifier(&identifier).map_err(|_| {
                ApiError::new(503, "invalid_event", "An event names an invalid issue.")
            })?;
            self.record_history_entries(&identifier, entries).await?;
        }
        if complete {
            self.mark_history_index_built().await?;
        }
        Ok(json!({"processed":processed,"complete":complete,"next_cursor":cursor,"cost":budget}))
    }
}
