//! Issue identifier generation.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use uuid::Uuid;

use crate::error::KanbusError;

/// Request to generate a unique issue identifier.
#[derive(Debug, Clone)]
pub struct IssueIdentifierRequest {
    /// Issue title.
    pub title: String,
    /// Existing identifiers to avoid collisions.
    pub existing_ids: HashSet<String>,
    /// ID project key (prefix).
    pub prefix: String,
    /// Explicitly requested issue ID.
    pub requested_id: Option<String>,
}

/// Generated issue identifier.
#[derive(Debug, Clone)]
pub struct IssueIdentifierResult {
    /// Unique issue identifier.
    pub identifier: String,
}

static TEST_UUID_SEQUENCE: OnceLock<Mutex<Vec<Uuid>>> = OnceLock::new();

/// Set a deterministic UUID sequence for tests.
///
/// # Arguments
/// * `sequence` - Optional list of UUIDs to consume before falling back to random.
pub fn set_test_uuid_sequence(sequence: Option<Vec<Uuid>>) {
    let cell = TEST_UUID_SEQUENCE.get_or_init(|| Mutex::new(Vec::new()));
    let mut guard = cell.lock().expect("lock test uuid sequence");
    *guard = sequence.unwrap_or_default();
}

fn next_uuid() -> Uuid {
    let cell = TEST_UUID_SEQUENCE.get_or_init(|| Mutex::new(Vec::new()));
    let mut guard = cell.lock().expect("lock test uuid sequence");
    if let Some(next) = guard.first().cloned() {
        guard.remove(0);
        return next;
    }
    Uuid::new_v4()
}

/// Produce a display-friendly issue key.
///
/// # Arguments
/// * `identifier` - Full issue identifier (may include project key and UUID).
/// * `project_context` - When true, omit the project key.
///
/// # Returns
/// Formatted key with optional project key and abbreviated hash.
const DEFAULT_DISPLAY_IDENTIFIER_LENGTH: usize = 6;

thread_local! {
    static DISPLAY_IDENTIFIER_LENGTHS: std::cell::RefCell<std::collections::HashMap<String, usize>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

fn display_identifier_length(identifier: &str) -> usize {
    DISPLAY_IDENTIFIER_LENGTHS.with(|lengths| {
        lengths
            .borrow()
            .get(identifier)
            .copied()
            .unwrap_or(DEFAULT_DISPLAY_IDENTIFIER_LENGTH)
    })
}

fn display_base(identifier: &str) -> String {
    let remainder = identifier
        .split_once('-')
        .filter(|(key, rest)| !key.is_empty() && !rest.is_empty())
        .map(|(_, rest)| rest)
        .unwrap_or(identifier);
    let base = remainder
        .split_once('.')
        .map_or(remainder, |(head, _)| head);
    base.chars().filter(|ch| *ch != '-').collect()
}

/// Finds the identifiers whose six-character display form would collide with another
/// identifier in the same list, and the shortest length that tells each group apart.
pub fn unambiguous_display_lengths(
    identifiers: &[String],
) -> std::collections::HashMap<String, usize> {
    let mut groups: std::collections::HashMap<String, Vec<&String>> =
        std::collections::HashMap::new();
    for identifier in identifiers {
        let key_part = identifier.split_once('-').map(|(key, _)| key).unwrap_or("");
        let short: String = display_base(identifier)
            .chars()
            .take(DEFAULT_DISPLAY_IDENTIFIER_LENGTH)
            .collect();
        groups
            .entry(format!("{key_part}-{short}"))
            .or_default()
            .push(identifier);
    }
    let mut lengths = std::collections::HashMap::new();
    for members in groups.values().filter(|members| members.len() > 1) {
        let bases: Vec<String> = members
            .iter()
            .map(|identifier| display_base(identifier))
            .collect();
        let longest = bases
            .iter()
            .map(|base| base.chars().count())
            .max()
            .unwrap_or(0);
        let length = (DEFAULT_DISPLAY_IDENTIFIER_LENGTH + 1..=longest)
            .find(|length| {
                let prefixes: std::collections::HashSet<String> = bases
                    .iter()
                    .map(|base| base.chars().take(*length).collect())
                    .collect();
                prefixes.len() == bases.len()
            })
            .unwrap_or(longest);
        for identifier in members {
            lengths.insert((*identifier).clone(), length);
        }
    }
    lengths
}

/// Runs `render` with collision-free identifier lengths for `identifiers`, so every id a
/// listing prints can be passed back to `show` without being ambiguous.
pub fn with_unambiguous_display_ids<T>(identifiers: &[String], render: impl FnOnce() -> T) -> T {
    let lengths = unambiguous_display_lengths(identifiers);
    DISPLAY_IDENTIFIER_LENGTHS.with(|current| *current.borrow_mut() = lengths);
    let rendered = render();
    DISPLAY_IDENTIFIER_LENGTHS.with(|current| current.borrow_mut().clear());
    rendered
}

pub fn format_issue_key(identifier: &str, project_context: bool) -> String {
    if identifier.chars().all(|ch| ch.is_ascii_digit()) {
        return identifier.to_string();
    }

    let (key_part, remainder) = if let Some((key, rest)) = identifier.split_once('-') {
        if key.is_empty() || rest.is_empty() {
            (None, identifier)
        } else {
            (Some(key), rest)
        }
    } else {
        (None, identifier)
    };

    let (base, suffix) = if let Some((head, tail)) = remainder.split_once('.') {
        (head, Some(tail))
    } else {
        (remainder, None)
    };

    let normalized: String = base.chars().filter(|ch| *ch != '-').collect();
    let truncated: String = normalized
        .chars()
        .take(display_identifier_length(identifier))
        .collect();

    if project_context {
        return match suffix {
            Some(tail) => format!("{}.{}", truncated, tail),
            None => truncated,
        };
    }

    if let Some(key) = key_part {
        return match suffix {
            Some(tail) => format!("{}-{}.{}", key, truncated, tail),
            None => format!("{}-{}", key, truncated),
        };
    }

    match suffix {
        Some(tail) => format!("{}.{}", truncated, tail),
        None => truncated,
    }
}

/// Check if a candidate identifier matches a full issue identifier.
///
/// Accepts full identifiers, project-context short ids, and abbreviated prefixes.
///
/// # Arguments
/// * `candidate` - User-provided identifier value.
/// * `full_id` - Full issue identifier from storage.
///
/// # Returns
/// True if the candidate matches the full identifier.
pub fn issue_identifier_matches(candidate: &str, full_id: &str) -> bool {
    if candidate == full_id {
        return true;
    }

    if candidate == format_issue_key(full_id, false) {
        return true;
    }

    if candidate == format_issue_key(full_id, true) {
        return true;
    }

    if candidate.len() >= full_id.len() {
        return false;
    }

    if full_id.starts_with(candidate) {
        return true;
    }

    let is_lengthened_short_id = candidate.chars().count() > DEFAULT_DISPLAY_IDENTIFIER_LENGTH
        && !candidate.contains('-')
        && !candidate.contains('.');
    is_lengthened_short_id && display_base(full_id).starts_with(candidate)
}

/// Generate a unique issue ID using a UUID.
///
/// # Arguments
///
/// * `request` - Validated request containing title and existing IDs.
///
/// # Returns
///
/// A unique ID string with format '{prefix}-{uuid}'.
///
/// # Errors
///
/// Returns `KanbusError::IdGenerationFailed` if unable to generate unique ID after 10 attempts.
pub fn generate_issue_identifier(
    request: &IssueIdentifierRequest,
) -> Result<IssueIdentifierResult, KanbusError> {
    if let Some(req_id) = &request.requested_id {
        if request.existing_ids.contains(req_id) {
            return Err(KanbusError::IssueOperation(format!(
                "requested id '{}' already exists",
                req_id
            )));
        }
        return Ok(IssueIdentifierResult {
            identifier: req_id.clone(),
        });
    }

    for _ in 0..10 {
        let identifier = format!("{}-{}", request.prefix, next_uuid());
        if !request.existing_ids.contains(&identifier) {
            return Ok(IssueIdentifierResult { identifier });
        }
    }

    Err(KanbusError::IdGenerationFailed(
        "unable to generate unique id after 10 attempts".to_string(),
    ))
}

/// Generate multiple identifiers for uniqueness checks.
///
/// # Arguments
///
/// * `title` - Base title for hashing.
/// * `prefix` - ID prefix.
/// * `count` - Number of IDs to generate.
///
/// # Returns
///
/// Set of generated identifiers.
///
/// # Errors
///
/// Returns `KanbusError` if ID generation fails.
pub fn generate_many_identifiers(
    title: &str,
    prefix: &str,
    count: usize,
) -> Result<HashSet<String>, KanbusError> {
    let mut existing = HashSet::new();
    for _ in 0..count {
        let request = IssueIdentifierRequest {
            title: title.to_string(),
            existing_ids: existing.clone(),
            prefix: prefix.to_string(),

            requested_id: None,
        };
        let result = generate_issue_identifier(&request)?;
        existing.insert(result.identifier);
    }
    Ok(existing)
}
