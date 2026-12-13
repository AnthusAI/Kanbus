//! Issue selection shared by every listing mode, and the canonical-order walk that lets a
//! client page through a whole board with bounded requests.
//!
//! Sorting by `updated_at` or `priority` must see every candidate before it can order
//! them, so those requests are limited to one request budget of candidates. Sorting by
//! `id` follows the catalog's own path order instead: each request examines a bounded
//! number of cards from a cursor and may return a short page with a cursor, so a board of
//! any size is walked by repeating requests.

use super::*;

pub(crate) struct IssueSelection<'a> {
    pub(crate) query: &'a BTreeMap<String, String>,
    pub(crate) types: &'a [String],
    pub(crate) predicates: &'a [FieldPredicate],
}

impl ScopedApi {
    pub(crate) async fn read_selected_issue(
        &self,
        selection: &IssueSelection<'_>,
        path: &str,
        prefix: &str,
        budget: &mut ReadBudget,
    ) -> Result<Option<(IssueData, Value, String)>, ApiError> {
        budget.before_read()?;
        let Some(stored) = self
            .store
            .get_bounded(&self.scope, path, budget.maximum_bytes())
            .await
            .map_err(|error| budget.read_error(error))?
        else {
            return Ok(None);
        };
        budget.accept(&stored)?;
        let raw: Value = serde_json::from_slice(&stored.bytes)
            .map_err(|error| ApiError::new(503, "invalid_issue", error.to_string()))?;
        let issue: IssueData = serde_json::from_value(raw.clone())
            .map_err(|error| ApiError::new(503, "invalid_issue", error.to_string()))?;
        if validate_issue_identifier(&issue.identifier).is_err()
            || path != format!("{prefix}{}.json", issue.identifier)
        {
            return Err(ApiError::new(
                503,
                "invalid_issue",
                "Canonical issue identity does not match its path.",
            ));
        }
        if !selection.types.is_empty() && !selection.types.contains(&issue.issue_type) {
            return Ok(None);
        }
        let query = selection.query;
        let selected = filter_issues(
            vec![issue.clone()],
            query.get("status").map(String::as_str),
            None,
            query.get("assignee").map(String::as_str),
            query.get("label").map(String::as_str),
            query.get("parent").map(String::as_str),
        );
        if search_issues(selected, query.get("search").map(String::as_str)).is_empty()
            || !selection
                .predicates
                .iter()
                .all(|predicate| predicate.matches(&raw))
        {
            return Ok(None);
        }
        Ok(Some((issue, raw, stored.revision)))
    }

    pub(crate) async fn list_issues_in_canonical_order(
        &self,
        selection: &IssueSelection<'_>,
        candidate_query: &CatalogQuery,
        limit: usize,
        fingerprint: String,
        after: Option<String>,
        project: String,
    ) -> Result<Value, ApiError> {
        let configuration = self.configuration().await?;
        let prefix = format!("{}/issues/", configuration.project_directory);
        let mut budget = ReadBudget::default();
        let mut issues = Vec::new();
        let mut last_examined = after.clone();
        let mut more = false;
        let mut cursor = after;
        'pages: loop {
            if budget.catalog_requests >= MAX_CATALOG_REQUESTS_PER_WALK {
                more = true;
                break;
            }
            let page = self
                .store
                .query(&self.scope, candidate_query, cursor.as_deref(), 100)
                .await
                .map_err(storage_error)?;
            budget.catalog_requests = budget.catalog_requests.saturating_add(page.requests);
            budget.catalog_candidates_examined = budget
                .catalog_candidates_examined
                .saturating_add(page.candidates);
            for card in page.cards {
                if issues.len() == limit || budget.canonical_objects >= MAX_OBJECT_READS {
                    more = true;
                    break 'pages;
                }
                last_examined = Some(card.path.clone());
                if !card.path.starts_with(&prefix) {
                    continue;
                }
                if let Some((_, raw, revision)) = self
                    .read_selected_issue(selection, &card.path, &prefix, &mut budget)
                    .await?
                {
                    issues.push(json!({"issue":raw,"revision":revision,"project":project}));
                }
            }
            cursor = page.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        let next_cursor = match (more, last_examined) {
            (true, Some(path)) => Some(
                URL_SAFE_NO_PAD.encode(
                    serde_json::to_vec(&Cursor {
                        query: fingerprint,
                        offset: 0,
                        after: Some(path),
                    })
                    .unwrap(),
                ),
            ),
            _ => None,
        };
        Ok(json!({"issues":issues,"next_cursor":next_cursor,"cost":budget}))
    }
}
