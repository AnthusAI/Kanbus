//! Edge cases of the board merge engine and the merge driver entry point.

use kanbus::board_merge::{
    load_events_for_issue, merge_issue_records, merge_issue_texts, normalize_timestamp_text,
};
use kanbus::board_sync::{board_integrity_warnings, run_merge_driver};
use serde_json::{json, Map, Value};
use tempfile::TempDir;

const ISSUE_IDENTIFIER: &str = "kbs-1";

fn build_record(overrides: Value) -> Map<String, Value> {
    let mut record = json!({
        "id": ISSUE_IDENTIFIER,
        "title": "Base",
        "status": "open",
        "labels": [],
        "dependencies": [],
        "comments": [],
        "updated_at": "2026-12-01T10:00:00.000000000Z",
        "closed_at": null,
        "custom": {}
    })
    .as_object()
    .cloned()
    .expect("object");
    for (key, value) in overrides.as_object().expect("overrides") {
        record.insert(key.clone(), value.clone());
    }
    record
}

fn comment(identifier: &str, text: &str) -> Value {
    json!({"id": identifier, "text": text, "created_at": "2026-12-01T10:00:00.000000000Z"})
}

#[test]
fn timestamps_are_padded_and_missing_values_are_empty() {
    assert_eq!(
        normalize_timestamp_text(Some(&json!("2026-12-01T10:00:00Z"))),
        "2026-12-01T10:00:00.000000000"
    );
    assert_eq!(normalize_timestamp_text(None), "");
}

#[test]
fn state_transition_event_decides_a_status_conflict() {
    let events = vec![
        json!({"event_id": "e1", "event_type": "state_transition", "occurred_at": "2026-12-02T10:00:00.000Z", "payload": {"to_status": "closed"}}),
        json!({"event_id": "e2", "event_type": "state_transition", "occurred_at": "2026-12-02T09:00:00.000Z", "payload": {"to_status": "in_progress"}}),
    ];
    let result = merge_issue_records(
        Some(&build_record(json!({}))),
        &build_record(json!({"status": "in_progress"})),
        &build_record(json!({"status": "closed"})),
        &events,
    );
    assert_eq!(result.merged_record["status"], "closed");
    assert_eq!(result.conflicting_field_names, vec!["status".to_string()]);
}

#[test]
fn issue_added_on_both_sides_merges_against_an_empty_base() {
    let result = merge_issue_records(
        None,
        &build_record(json!({"labels": ["a"]})),
        &build_record(json!({"labels": ["b"]})),
        &[],
    );
    assert_eq!(result.merged_record["labels"], json!(["a", "b"]));
}

#[test]
fn comment_edited_differently_on_both_sides_takes_the_greater_text() {
    let base = build_record(json!({"comments": [comment("c1", "base")]}));
    let ours = build_record(json!({"comments": [comment("c1", "ours")]}));
    let theirs = build_record(json!({"comments": [comment("c1", "theirs")]}));
    let result = merge_issue_records(Some(&base), &ours, &theirs, &[]);
    assert_eq!(result.merged_record["comments"][0]["text"], "theirs");
    assert_eq!(
        result.conflicting_field_names,
        vec!["comments.c1".to_string()]
    );
}

#[test]
fn comment_deleted_on_one_side_stays_deleted() {
    let base = build_record(json!({"comments": [comment("c1", "base"), comment("c2", "keep")]}));
    let ours = build_record(json!({"comments": [comment("c1", "edited"), comment("c2", "keep")]}));
    let theirs = build_record(json!({"comments": [comment("c1", "base")]}));
    let result = merge_issue_records(Some(&base), &ours, &theirs, &[]);
    assert_eq!(
        result.merged_record["comments"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn field_missing_on_one_side_is_kept() {
    let mut ours = build_record(json!({}));
    ours.remove("labels");
    let result = merge_issue_records(
        Some(&build_record(json!({}))),
        &ours,
        &build_record(json!({})),
        &[],
    );
    assert!(result.merged_record.contains_key("labels"));
}

#[test]
fn custom_fields_merge_key_by_key_and_conflicts_are_named() {
    let base = build_record(json!({"custom": {"a": 1}}));
    let ours = build_record(json!({"custom": {"a": 2, "b": 1}}));
    let theirs = build_record(json!({"custom": {"a": 3}}));
    let result = merge_issue_records(Some(&base), &ours, &theirs, &[]);
    assert_eq!(result.merged_record["custom"]["b"], 1);
    assert_eq!(result.conflicting_field_names, vec!["custom.a".to_string()]);
}

#[test]
fn closed_at_uses_the_later_value_when_both_sides_closed() {
    let ours =
        build_record(json!({"status": "closed", "closed_at": "2026-12-03T10:00:00.000000000Z"}));
    let theirs =
        build_record(json!({"status": "closed", "closed_at": "2026-12-04T10:00:00.000000000Z"}));
    let result = merge_issue_records(Some(&build_record(json!({}))), &ours, &theirs, &[]);
    assert_eq!(
        result.merged_record["closed_at"],
        "2026-12-04T10:00:00.000000000Z"
    );
}

#[test]
fn right_now_pair_tie_goes_to_the_greater_summary() {
    let ours = build_record(
        json!({"right_now_summary": "a", "right_now_updated_at": "2026-12-01T10:00:00Z"}),
    );
    let theirs = build_record(
        json!({"right_now_summary": "b", "right_now_updated_at": "2026-12-01T10:00:00Z"}),
    );
    let result = merge_issue_records(Some(&build_record(json!({}))), &ours, &theirs, &[]);
    assert_eq!(result.merged_record["right_now_summary"], "b");
}

#[test]
fn merged_text_has_no_trailing_newline_and_non_objects_are_rejected() {
    let text = serde_json::to_string(&build_record(json!({}))).unwrap();
    let (merged, conflicts) = merge_issue_texts(Some(&text), &text, &text, &[]).unwrap();
    assert!(!merged.ends_with('\n'));
    assert!(conflicts.is_empty());
    assert!(merge_issue_texts(None, "[]", &text, &[]).is_err());
    assert!(merge_issue_texts(None, "{", &text, &[]).is_err());
}

#[test]
fn events_are_filtered_by_issue_and_a_missing_directory_is_empty() {
    let directory = TempDir::new().unwrap();
    assert!(
        load_events_for_issue(&directory.path().join("missing"), ISSUE_IDENTIFIER)
            .unwrap()
            .is_empty()
    );
    std::fs::write(
        directory.path().join("a.json"),
        json!({"event_id": "1", "issue_id": ISSUE_IDENTIFIER}).to_string(),
    )
    .unwrap();
    std::fs::write(
        directory.path().join("b.json"),
        json!({"event_id": "2", "issue_id": "kbs-2", "note": ISSUE_IDENTIFIER}).to_string(),
    )
    .unwrap();
    let events = load_events_for_issue(directory.path(), ISSUE_IDENTIFIER).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["event_id"], "1");
}

#[test]
fn merge_driver_writes_the_merge_over_the_ours_file() {
    let directory = TempDir::new().unwrap();
    let base = directory.path().join("base.json");
    let ours = directory.path().join("ours.json");
    let theirs = directory.path().join("theirs.json");
    std::fs::write(
        &base,
        serde_json::to_string(&build_record(json!({}))).unwrap(),
    )
    .unwrap();
    std::fs::write(
        &ours,
        serde_json::to_string(&build_record(json!({"labels": ["a"]}))).unwrap(),
    )
    .unwrap();
    std::fs::write(
        &theirs,
        serde_json::to_string(&build_record(json!({"title": "Theirs"}))).unwrap(),
    )
    .unwrap();
    run_merge_driver(directory.path(), &base, &ours, &theirs).unwrap();
    let merged: Value = serde_json::from_str(&std::fs::read_to_string(&ours).unwrap()).unwrap();
    assert_eq!(merged["labels"], json!(["a"]));
    assert_eq!(merged["title"], "Theirs");
}

#[test]
fn integrity_warnings_name_missing_parents_targets_and_cycles() {
    let directory = TempDir::new().unwrap();
    let records = [
        build_record(json!({"id": "kbs-a", "parent": "kbs-gone"})),
        build_record(
            json!({"id": "kbs-b", "dependencies": [{"target": "kbs-c", "type": "blocked-by"}]}),
        ),
        build_record(
            json!({"id": "kbs-c", "dependencies": [{"target": "kbs-b", "type": "blocked-by"}]}),
        ),
        build_record(
            json!({"id": "kbs-d", "dependencies": [{"target": "kbs-none", "type": "relates-to"}]}),
        ),
    ];
    for record in records {
        let name = format!("{}.json", record["id"].as_str().unwrap());
        std::fs::write(
            directory.path().join(name),
            serde_json::to_string(&record).unwrap(),
        )
        .unwrap();
    }
    std::fs::write(directory.path().join("broken.json"), "{").unwrap();
    let warnings = board_integrity_warnings(directory.path());
    assert!(warnings.contains(&"kbs-a has a parent that does not exist: kbs-gone".to_string()));
    assert!(warnings.contains(&"kbs-b is part of a blocked-by cycle".to_string()));
    assert!(
        warnings.contains(&"kbs-d depends on an issue that does not exist: kbs-none".to_string())
    );
}

#[test]
fn events_of_other_types_never_decide_a_conflict() {
    let events = vec![
        json!({"event_id": "e1", "event_type": "comment_added", "occurred_at": "2026-12-02T10:00:00.000Z", "payload": {}}),
        json!({"event_id": "e2", "event_type": "state_transition", "occurred_at": "2026-12-02T10:00:00.000Z", "payload": {"to_status": "x"}}),
    ];
    let ours = build_record(json!({"title": "Ours", "updated_at": "2026-12-03T10:00:00Z"}));
    let theirs = build_record(json!({"title": "Theirs", "updated_at": "2026-12-02T10:00:00Z"}));
    let result = merge_issue_records(Some(&build_record(json!({}))), &ours, &theirs, &events);
    assert_eq!(result.merged_record["title"], "Ours");
}

#[test]
fn only_one_side_having_a_matching_event_makes_that_side_win() {
    let ours = build_record(json!({"title": "Ours"}));
    let theirs = build_record(json!({"title": "Theirs"}));
    for (winner, loser) in [("Theirs", "Ours"), ("Ours", "Theirs")] {
        let events = vec![
            json!({"event_id": 7, "occurred_at": "2026-12-02T10:00:00.000Z", "event_type": "field_updated", "payload": {"changes": {"title": {"to": winner}}}}),
            json!({"occurred_at": "2026-12-02T10:00:00.000Z", "event_type": "comment_added", "payload": {"changes": {"title": {"to": loser}}}}),
        ];
        let result = merge_issue_records(Some(&build_record(json!({}))), &ours, &theirs, &events);
        assert_eq!(result.merged_record["title"], winner);
    }
}

#[test]
fn a_field_removed_on_one_side_and_changed_on_the_other_keeps_the_change() {
    let base = build_record(json!({"extra": "base"}));
    let ours = build_record(json!({"extra": "ours"}));
    let theirs = build_record(json!({}));
    let forward = merge_issue_records(Some(&base), &ours, &theirs, &[]);
    let reverse = merge_issue_records(Some(&base), &theirs, &ours, &[]);
    assert_eq!(forward.merged_record["extra"], "ours");
    assert_eq!(reverse.merged_record["extra"], "ours");
    assert_eq!(forward.conflicting_field_names, vec!["extra".to_string()]);
}

#[test]
fn a_comment_edited_on_one_side_survives_an_addition_on_the_other() {
    let base = build_record(json!({"comments": [comment("c1", "base")]}));
    let ours = build_record(json!({"comments": [comment("c1", "base"), comment("c2", "added")]}));
    let theirs = build_record(json!({"comments": [comment("c1", "edited")]}));
    let forward = merge_issue_records(Some(&base), &ours, &theirs, &[]);
    let reverse = merge_issue_records(Some(&base), &theirs, &ours, &[]);
    assert_eq!(forward.merged_record, reverse.merged_record);
    assert_eq!(forward.merged_record["comments"][0]["text"], "edited");
    assert_eq!(forward.merged_record["comments"][1]["text"], "added");
}

#[test]
fn custom_object_missing_on_one_side_and_non_object_custom_are_tolerated() {
    let base = build_record(json!({"custom": {"a": 1}}));
    let mut ours = build_record(json!({"custom": {"a": 2}}));
    let theirs = build_record(json!({"custom": "not an object"}));
    let result = merge_issue_records(Some(&base), &ours, &theirs, &[]);
    assert!(result.merged_record.contains_key("custom"));
    ours.remove("closed_at");
    let without_closed = merge_issue_records(Some(&base), &ours, &theirs, &[]);
    assert!(without_closed.merged_record.contains_key("custom"));
}
