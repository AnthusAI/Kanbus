//! Field-level three-way merge of one issue, following docs/GIT_SYNC.md.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value};

use crate::error::KanbusError;

const DERIVED_FIELD_NAMES: [&str; 4] = [
    "updated_at",
    "closed_at",
    "right_now_summary",
    "right_now_updated_at",
];
const SET_FIELD_NAMES: [&str; 2] = ["labels", "dependencies"];
const COMMENTS_FIELD_NAME: &str = "comments";
const CUSTOM_FIELD_NAME: &str = "custom";
const STATUS_FIELD_NAME: &str = "status";

/// Outcome of merging one issue.
#[derive(Debug, Clone, PartialEq)]
pub struct IssueMergeResult {
    /// Merged issue record with keys in output order.
    pub merged_record: Map<String, Value>,
    /// Sorted names of fields changed differently on both sides.
    pub conflicting_field_names: Vec<String>,
}

/// Return compact JSON with sorted keys, used for tie-breaking and identity.
///
/// # Arguments
/// * `value` - Any JSON value.
pub fn canonical_json_text(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<&String, &Value> = map.iter().collect();
            let parts: Vec<String> = sorted
                .iter()
                .map(|(key, entry)| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(key).unwrap_or_default(),
                        canonical_json_text(entry)
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json_text).collect();
            format!("[{}]", parts.join(","))
        }
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// Normalize an RFC 3339 UTC timestamp so text comparison orders by instant.
///
/// # Arguments
/// * `timestamp` - Timestamp value, any non-string yields empty text.
pub fn normalize_timestamp_text(timestamp: Option<&Value>) -> String {
    let text = match timestamp.and_then(Value::as_str) {
        Some(text) if !text.is_empty() => text,
        _ => return String::new(),
    };
    let trimmed = text.strip_suffix('Z').unwrap_or(text);
    let (whole, fraction) = match trimmed.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (trimmed, ""),
    };
    format!("{whole}.{fraction:0<9}")
}

/// Serialize an issue record the way the board stores it.
///
/// # Arguments
/// * `record` - Issue record.
///
/// # Returns
/// Two-space pretty JSON without a trailing newline.
pub fn serialize_issue_record(record: &Map<String, Value>) -> String {
    serde_json::to_string_pretty(record).unwrap_or_default()
}

fn event_sets_field_to(event: &Value, field_name: &str, value: &Value) -> bool {
    let payload = &event["payload"];
    match event["event_type"].as_str() {
        Some("field_updated") => payload["changes"]
            .get(field_name)
            .map(|change| change.get("to") == Some(value))
            .unwrap_or(false),
        Some("state_transition") if field_name == STATUS_FIELD_NAME => {
            payload.get("to_status") == Some(value)
        }
        _ => false,
    }
}

fn latest_event_key_setting_value(
    events: &[Value],
    field_name: &str,
    value: &Value,
) -> Option<(String, String)> {
    events
        .iter()
        .filter(|event| event_sets_field_to(event, field_name, value))
        .map(|event| {
            (
                normalize_timestamp_text(event.get("occurred_at")),
                match event.get("event_id") {
                    Some(Value::String(text)) => text.clone(),
                    Some(other) => other.to_string(),
                    None => "null".to_string(),
                },
            )
        })
        .max()
}

fn greater_canonical(first: &Value, second: &Value) -> Value {
    if canonical_json_text(second) > canonical_json_text(first) {
        second.clone()
    } else {
        first.clone()
    }
}

fn choose_conflict_winner(
    field_name: &str,
    ours_value: &Value,
    theirs_value: &Value,
    ours_record: &Map<String, Value>,
    theirs_record: &Map<String, Value>,
    events: &[Value],
) -> Value {
    let ours_key = latest_event_key_setting_value(events, field_name, ours_value);
    let theirs_key = latest_event_key_setting_value(events, field_name, theirs_value);
    match (&ours_key, &theirs_key) {
        (Some(_), None) => return ours_value.clone(),
        (None, Some(_)) => return theirs_value.clone(),
        (Some(ours), Some(theirs)) if ours != theirs => {
            return if ours > theirs {
                ours_value.clone()
            } else {
                theirs_value.clone()
            };
        }
        _ => {}
    }
    let ours_updated = normalize_timestamp_text(ours_record.get("updated_at"));
    let theirs_updated = normalize_timestamp_text(theirs_record.get("updated_at"));
    if ours_updated != theirs_updated {
        return if ours_updated > theirs_updated {
            ours_value.clone()
        } else {
            theirs_value.clone()
        };
    }
    greater_canonical(ours_value, theirs_value)
}

struct MergeContext<'a> {
    ours_record: &'a Map<String, Value>,
    theirs_record: &'a Map<String, Value>,
    events: &'a [Value],
}

fn merge_scalar(
    field_name: &str,
    base_value: Option<&Value>,
    ours_value: Option<&Value>,
    theirs_value: Option<&Value>,
    context: &MergeContext,
    conflicts: &mut Vec<String>,
) -> Option<Value> {
    if ours_value == theirs_value {
        return ours_value.cloned();
    }
    if ours_value == base_value {
        return theirs_value.cloned();
    }
    if theirs_value == base_value {
        return ours_value.cloned();
    }
    conflicts.push(field_name.to_string());
    match (ours_value, theirs_value) {
        (None, other) => other.cloned(),
        (other, None) => other.cloned(),
        (Some(ours), Some(theirs)) => Some(choose_conflict_winner(
            field_name,
            ours,
            theirs,
            context.ours_record,
            context.theirs_record,
            context.events,
        )),
    }
}

fn as_list(value: Option<&Value>) -> Vec<Value> {
    match value {
        Some(Value::Array(items)) => items.clone(),
        _ => Vec::new(),
    }
}

fn identities(items: &[Value]) -> BTreeSet<String> {
    items.iter().map(canonical_json_text).collect()
}

fn merge_element_set(
    base_value: Option<&Value>,
    ours_value: Option<&Value>,
    theirs_value: Option<&Value>,
) -> Value {
    let base_list = as_list(base_value);
    let ours_list = as_list(ours_value);
    let theirs_list = as_list(theirs_value);
    let base_identities = identities(&base_list);
    let ours_identities = identities(&ours_list);
    let theirs_identities = identities(&theirs_list);
    let removed: BTreeSet<String> = base_identities
        .difference(&ours_identities)
        .chain(base_identities.difference(&theirs_identities))
        .cloned()
        .collect();
    let mut merged: Vec<Value> = base_list
        .iter()
        .filter(|element| !removed.contains(&canonical_json_text(element)))
        .cloned()
        .collect();
    let mut added_by_identity: BTreeMap<String, Value> = BTreeMap::new();
    for element in ours_list.iter().chain(theirs_list.iter()) {
        let identity = canonical_json_text(element);
        if !base_identities.contains(&identity) {
            added_by_identity.insert(identity, element.clone());
        }
    }
    merged.extend(added_by_identity.into_values());
    Value::Array(merged)
}

fn comments_by_identifier(value: Option<&Value>) -> BTreeMap<String, Value> {
    as_list(value)
        .into_iter()
        .map(|comment| {
            let identifier = comment
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            (identifier, comment)
        })
        .collect()
}

fn merge_comments(
    base_value: Option<&Value>,
    ours_value: Option<&Value>,
    theirs_value: Option<&Value>,
    conflicts: &mut Vec<String>,
) -> Value {
    let base_comments = comments_by_identifier(base_value);
    let ours_comments = comments_by_identifier(ours_value);
    let theirs_comments = comments_by_identifier(theirs_value);
    let identifiers: BTreeSet<&String> =
        ours_comments.keys().chain(theirs_comments.keys()).collect();
    let mut merged: Vec<Value> = Vec::new();
    for identifier in identifiers {
        let base_comment = base_comments.get(identifier);
        let ours_comment = ours_comments.get(identifier);
        let theirs_comment = theirs_comments.get(identifier);
        if base_comment.is_some() && (ours_comment.is_none() || theirs_comment.is_none()) {
            continue;
        }
        let chosen = match (ours_comment, theirs_comment) {
            (ours, theirs) if ours == theirs => ours.cloned(),
            (None, theirs) => theirs.cloned(),
            (ours, None) => ours.cloned(),
            (Some(ours), Some(theirs)) if Some(ours) == base_comment => Some(theirs.clone()),
            (Some(ours), Some(theirs)) if Some(theirs) == base_comment => Some(ours.clone()),
            (Some(ours), Some(theirs)) => {
                conflicts.push(format!("comments.{identifier}"));
                Some(greater_canonical(ours, theirs))
            }
        };
        if let Some(comment) = chosen {
            merged.push(comment);
        }
    }
    merged.sort_by_key(|comment| {
        (
            normalize_timestamp_text(comment.get("created_at")),
            comment
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        )
    });
    Value::Array(merged)
}

fn as_map(value: Option<&Value>) -> Map<String, Value> {
    match value {
        Some(Value::Object(map)) => map.clone(),
        _ => Map::new(),
    }
}

fn merge_custom(
    base_value: Option<&Value>,
    ours_value: Option<&Value>,
    theirs_value: Option<&Value>,
    context: &MergeContext,
    conflicts: &mut Vec<String>,
) -> Option<Value> {
    if ours_value == theirs_value || theirs_value == base_value {
        return ours_value.cloned();
    }
    if ours_value == base_value {
        return theirs_value.cloned();
    }
    let base_map = as_map(base_value);
    let ours_map = as_map(ours_value);
    let theirs_map = as_map(theirs_value);
    let key_names: BTreeSet<&String> = ours_map.keys().chain(theirs_map.keys()).collect();
    let mut merged = Map::new();
    for key in key_names {
        let value = merge_scalar(
            &format!("custom.{key}"),
            base_map.get(key),
            ours_map.get(key),
            theirs_map.get(key),
            context,
            conflicts,
        );
        if let Some(value) = value {
            merged.insert(key.clone(), value);
        }
    }
    Some(Value::Object(merged))
}

fn later_timestamp_value(
    ours_value: Option<&Value>,
    theirs_value: Option<&Value>,
) -> Option<Value> {
    let ours_text = normalize_timestamp_text(ours_value);
    let theirs_text = normalize_timestamp_text(theirs_value);
    if ours_text != theirs_text {
        return if ours_text > theirs_text {
            ours_value.cloned()
        } else {
            theirs_value.cloned()
        };
    }
    match (ours_value, theirs_value) {
        (Some(ours), Some(theirs)) => Some(greater_canonical(ours, theirs)),
        (other, None) | (None, other) => other.cloned(),
    }
}

fn merge_closed_at(
    merged_status: Option<&Value>,
    ours_record: &Map<String, Value>,
    theirs_record: &Map<String, Value>,
) -> Value {
    let candidates: Vec<&Value> = [ours_record, theirs_record]
        .into_iter()
        .filter(|record| record.get(STATUS_FIELD_NAME) == merged_status)
        .filter_map(|record| record.get("closed_at"))
        .filter(|value| !value.is_null())
        .collect();
    match candidates.as_slice() {
        [] => Value::Null,
        [only] => (*only).clone(),
        [first, second] => later_timestamp_value(Some(first), Some(second)).unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

fn merge_right_now_pair(
    ours_record: &Map<String, Value>,
    theirs_record: &Map<String, Value>,
) -> Map<String, Value> {
    let ours_stamp = normalize_timestamp_text(ours_record.get("right_now_updated_at"));
    let theirs_stamp = normalize_timestamp_text(theirs_record.get("right_now_updated_at"));
    let source = if ours_stamp != theirs_stamp {
        if ours_stamp > theirs_stamp {
            ours_record
        } else {
            theirs_record
        }
    } else {
        let null = Value::Null;
        let ours_summary =
            canonical_json_text(ours_record.get("right_now_summary").unwrap_or(&null));
        let theirs_summary =
            canonical_json_text(theirs_record.get("right_now_summary").unwrap_or(&null));
        if ours_summary >= theirs_summary {
            ours_record
        } else {
            theirs_record
        }
    };
    let mut pair = Map::new();
    for name in ["right_now_summary", "right_now_updated_at"] {
        if let Some(value) = source.get(name) {
            pair.insert(name.to_string(), value.clone());
        }
    }
    pair
}

fn output_key_order(
    ours_record: &Map<String, Value>,
    theirs_record: &Map<String, Value>,
) -> Vec<String> {
    let ours_rank = (
        ours_record.len(),
        canonical_json_text(&Value::Object(ours_record.clone())),
    );
    let theirs_rank = (
        theirs_record.len(),
        canonical_json_text(&Value::Object(theirs_record.clone())),
    );
    let (primary, secondary) = if ours_rank >= theirs_rank {
        (ours_record, theirs_record)
    } else {
        (theirs_record, ours_record)
    };
    let mut order: Vec<String> = primary.keys().cloned().collect();
    order.extend(
        secondary
            .keys()
            .filter(|key| !primary.contains_key(*key))
            .cloned(),
    );
    order
}

fn merge_collection_field(
    key: &str,
    base_value: Option<&Value>,
    ours_value: Option<&Value>,
    theirs_value: Option<&Value>,
    conflicts: &mut Vec<String>,
) -> Option<Value> {
    if ours_value.is_none() || theirs_value.is_none() {
        return ours_value.or(theirs_value).cloned();
    }
    if ours_value == theirs_value || theirs_value == base_value {
        return ours_value.cloned();
    }
    if ours_value == base_value {
        return theirs_value.cloned();
    }
    if key == COMMENTS_FIELD_NAME {
        Some(merge_comments(
            base_value,
            ours_value,
            theirs_value,
            conflicts,
        ))
    } else {
        Some(merge_element_set(base_value, ours_value, theirs_value))
    }
}

/// Merge two edited copies of one issue against their common base.
///
/// # Arguments
/// * `base_record` - Common ancestor, or `None` when both sides added the issue.
/// * `ours_record` - One side's record.
/// * `theirs_record` - The other side's record.
/// * `events` - Events of this issue, used to order conflicting scalar edits.
pub fn merge_issue_records(
    base_record: Option<&Map<String, Value>>,
    ours_record: &Map<String, Value>,
    theirs_record: &Map<String, Value>,
    events: &[Value],
) -> IssueMergeResult {
    let empty = Map::new();
    let base = base_record.unwrap_or(&empty);
    let context = MergeContext {
        ours_record,
        theirs_record,
        events,
    };
    let mut conflicts: Vec<String> = Vec::new();
    let mut merged = Map::new();
    let key_order = output_key_order(ours_record, theirs_record);
    for key in &key_order {
        if DERIVED_FIELD_NAMES.contains(&key.as_str()) {
            continue;
        }
        let base_value = base.get(key);
        let ours_value = ours_record.get(key);
        let theirs_value = theirs_record.get(key);
        let merged_value = if SET_FIELD_NAMES.contains(&key.as_str()) || key == COMMENTS_FIELD_NAME
        {
            merge_collection_field(key, base_value, ours_value, theirs_value, &mut conflicts)
        } else if key == CUSTOM_FIELD_NAME {
            merge_custom(
                base_value,
                ours_value,
                theirs_value,
                &context,
                &mut conflicts,
            )
        } else {
            merge_scalar(
                key,
                base_value,
                ours_value,
                theirs_value,
                &context,
                &mut conflicts,
            )
        };
        if let Some(value) = merged_value {
            merged.insert(key.clone(), value);
        }
    }
    let merged = apply_derived_fields(&merged, &key_order, ours_record, theirs_record);
    let conflicting_field_names: Vec<String> = conflicts
        .into_iter()
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    IssueMergeResult {
        merged_record: merged,
        conflicting_field_names,
    }
}

fn apply_derived_fields(
    merged: &Map<String, Value>,
    key_order: &[String],
    ours_record: &Map<String, Value>,
    theirs_record: &Map<String, Value>,
) -> Map<String, Value> {
    let right_now_pair = merge_right_now_pair(ours_record, theirs_record);
    let mut ordered = Map::new();
    for key in key_order {
        if key == "updated_at" {
            if let Some(value) = later_timestamp_value(ours_record.get(key), theirs_record.get(key))
            {
                ordered.insert(key.clone(), value);
            }
        } else if key == "closed_at" {
            ordered.insert(
                key.clone(),
                merge_closed_at(merged.get(STATUS_FIELD_NAME), ours_record, theirs_record),
            );
        } else if let Some(value) = right_now_pair.get(key) {
            ordered.insert(key.clone(), value.clone());
        } else if let Some(value) = merged.get(key) {
            ordered.insert(key.clone(), value.clone());
        }
    }
    ordered
}

/// Load every event file that belongs to one issue.
///
/// # Arguments
/// * `events_directory` - Directory holding event files.
/// * `issue_identifier` - Full issue identifier.
///
/// # Errors
/// Returns `KanbusError::Io` when an event file cannot be read or parsed.
pub fn load_events_for_issue(
    events_directory: &Path,
    issue_identifier: &str,
) -> Result<Vec<Value>, KanbusError> {
    if !events_directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<_> = std::fs::read_dir(events_directory)
        .map_err(|error| KanbusError::Io(error.to_string()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|extension| extension.to_str()) == Some("json"))
        .collect();
    paths.sort();
    let mut events = Vec::new();
    for path in paths {
        let text =
            std::fs::read_to_string(&path).map_err(|error| KanbusError::Io(error.to_string()))?;
        if !text.contains(issue_identifier) {
            continue;
        }
        let event: Value =
            serde_json::from_str(&text).map_err(|error| KanbusError::Io(error.to_string()))?;
        if event.get("issue_id").and_then(Value::as_str) == Some(issue_identifier) {
            events.push(event);
        }
    }
    Ok(events)
}

/// Merge three issue file contents into the merged file contents.
///
/// # Arguments
/// * `base_text` - Common ancestor file text, if any.
/// * `ours_text` - One side's file text.
/// * `theirs_text` - The other side's file text.
/// * `events` - Events of the issue.
///
/// # Returns
/// Merged file text and conflicting field names.
///
/// # Errors
/// Returns `KanbusError::Io` when any input is not a JSON object.
pub fn merge_issue_texts(
    base_text: Option<&str>,
    ours_text: &str,
    theirs_text: &str,
    events: &[Value],
) -> Result<(String, Vec<String>), KanbusError> {
    let parse = |text: &str| -> Result<Map<String, Value>, KanbusError> {
        match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(map)) => Ok(map),
            Ok(_) => Err(KanbusError::Io(
                "issue file is not a JSON object".to_string(),
            )),
            Err(error) => Err(KanbusError::Io(error.to_string())),
        }
    };
    let base_record = base_text.map(parse).transpose()?;
    let result = merge_issue_records(
        base_record.as_ref(),
        &parse(ours_text)?,
        &parse(theirs_text)?,
        events,
    );
    Ok((
        serialize_issue_record(&result.merged_record),
        result.conflicting_field_names,
    ))
}
