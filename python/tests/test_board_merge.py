from __future__ import annotations

import json
from pathlib import Path

from kanbus.board_merge import (
    load_events_for_issue,
    merge_issue_records,
    merge_issue_texts,
    normalize_timestamp_text,
)
from kanbus.board_sync import (
    _blocked_by_cycle_warnings,
    _board_integrity_warnings,
    run_merge_driver,
)

ISSUE_IDENTIFIER = "kbs-1"


def build_record(**overrides: object) -> dict:
    record = {
        "id": ISSUE_IDENTIFIER,
        "title": "Base",
        "status": "open",
        "labels": [],
        "dependencies": [],
        "comments": [],
        "updated_at": "2026-12-01T10:00:00.000000000Z",
        "closed_at": None,
        "custom": {},
    }
    record.update(overrides)
    return record


def comment(identifier: str, text: str) -> dict:
    return {
        "id": identifier,
        "text": text,
        "created_at": "2026-12-01T10:00:00.000000000Z",
    }


def test_normalize_timestamp_text_pads_fractions_and_ignores_missing_values() -> None:
    assert normalize_timestamp_text("2026-12-01T10:00:00Z") == (
        "2026-12-01T10:00:00.000000000"
    )
    assert normalize_timestamp_text(None) == ""


def test_state_transition_event_decides_a_status_conflict() -> None:
    base = build_record()
    ours = build_record(status="in_progress")
    theirs = build_record(status="closed")
    events = [
        {
            "event_id": "e1",
            "event_type": "state_transition",
            "occurred_at": "2026-12-02T10:00:00.000Z",
            "payload": {"to_status": "closed"},
        },
        {
            "event_id": "e2",
            "event_type": "state_transition",
            "occurred_at": "2026-12-02T09:00:00.000Z",
            "payload": {"to_status": "in_progress"},
        },
    ]
    result = merge_issue_records(base, ours, theirs, events)
    assert result.merged_record["status"] == "closed"
    assert result.conflicting_field_names == ["status"]


def test_issue_added_on_both_sides_merges_against_an_empty_base() -> None:
    ours = build_record(labels=["a"])
    theirs = build_record(labels=["b"])
    result = merge_issue_records(None, ours, theirs, [])
    assert result.merged_record["labels"] == ["a", "b"]


def test_comment_edited_differently_on_both_sides_takes_the_greater_text() -> None:
    base = build_record(comments=[comment("c1", "base")])
    ours = build_record(comments=[comment("c1", "ours")])
    theirs = build_record(comments=[comment("c1", "theirs")])
    result = merge_issue_records(base, ours, theirs, [])
    assert result.merged_record["comments"][0]["text"] == "theirs"
    assert result.conflicting_field_names == ["comments.c1"]


def test_comment_edit_on_one_side_survives_an_unchanged_other_side() -> None:
    base = build_record(comments=[comment("c1", "base"), comment("c2", "keep")])
    ours = build_record(comments=[comment("c1", "edited"), comment("c2", "keep")])
    theirs = build_record(comments=[comment("c1", "base")])
    result = merge_issue_records(base, ours, theirs, [])
    assert [entry["id"] for entry in result.merged_record["comments"]] == ["c1"]


def test_field_missing_on_one_side_is_kept() -> None:
    ours = build_record()
    theirs = build_record()
    del ours["labels"]
    result = merge_issue_records(build_record(), ours, theirs, [])
    assert "labels" in result.merged_record


def test_custom_fields_merge_key_by_key_and_conflicts_are_named() -> None:
    base = build_record(custom={"a": 1})
    ours = build_record(custom={"a": 2, "b": 1})
    theirs = build_record(custom={"a": 3})
    result = merge_issue_records(base, ours, theirs, [])
    assert result.merged_record["custom"]["b"] == 1
    assert result.conflicting_field_names == ["custom.a"]


def test_closed_at_uses_the_later_value_when_both_sides_closed() -> None:
    base = build_record()
    ours = build_record(status="closed", closed_at="2026-12-03T10:00:00.000000000Z")
    theirs = build_record(status="closed", closed_at="2026-12-04T10:00:00.000000000Z")
    result = merge_issue_records(base, ours, theirs, [])
    assert result.merged_record["closed_at"] == "2026-12-04T10:00:00.000000000Z"


def test_right_now_pair_tie_goes_to_the_greater_summary() -> None:
    ours = build_record(
        right_now_summary="a", right_now_updated_at="2026-12-01T10:00:00Z"
    )
    theirs = build_record(
        right_now_summary="b", right_now_updated_at="2026-12-01T10:00:00Z"
    )
    result = merge_issue_records(build_record(), ours, theirs, [])
    assert result.merged_record["right_now_summary"] == "b"


def test_merge_issue_texts_returns_text_without_trailing_newline() -> None:
    text = json.dumps(build_record())
    merged_text, conflicts = merge_issue_texts(text, text, text, [])
    assert not merged_text.endswith("\n")
    assert conflicts == []


def test_load_events_for_issue_filters_by_issue_and_tolerates_missing_directory(
    tmp_path: Path,
) -> None:
    assert load_events_for_issue(tmp_path / "missing", ISSUE_IDENTIFIER) == []
    (tmp_path / "a.json").write_text(
        json.dumps({"event_id": "1", "issue_id": ISSUE_IDENTIFIER}), encoding="utf-8"
    )
    (tmp_path / "b.json").write_text(
        json.dumps({"event_id": "2", "issue_id": "kbs-2", "note": ISSUE_IDENTIFIER}),
        encoding="utf-8",
    )
    events = load_events_for_issue(tmp_path, ISSUE_IDENTIFIER)
    assert [event["event_id"] for event in events] == ["1"]


def test_merge_driver_writes_the_merge_over_the_ours_file(tmp_path: Path) -> None:
    base = tmp_path / "base.json"
    ours = tmp_path / "ours.json"
    theirs = tmp_path / "theirs.json"
    base.write_text(json.dumps(build_record()), encoding="utf-8")
    ours.write_text(json.dumps(build_record(labels=["a"])), encoding="utf-8")
    theirs.write_text(json.dumps(build_record(title="Theirs")), encoding="utf-8")
    run_merge_driver(tmp_path, base, ours, theirs)
    merged = json.loads(ours.read_text(encoding="utf-8"))
    assert merged["labels"] == ["a"]
    assert merged["title"] == "Theirs"


def test_integrity_warnings_name_missing_parents_targets_and_cycles(
    tmp_path: Path,
) -> None:
    records = [
        build_record(id="kbs-a", parent="kbs-gone"),
        build_record(
            id="kbs-b", dependencies=[{"target": "kbs-c", "type": "blocked-by"}]
        ),
        build_record(
            id="kbs-c", dependencies=[{"target": "kbs-b", "type": "blocked-by"}]
        ),
        build_record(
            id="kbs-d", dependencies=[{"target": "kbs-none", "type": "relates-to"}]
        ),
    ]
    for record in records:
        (tmp_path / f"{record['id']}.json").write_text(
            json.dumps(record), encoding="utf-8"
        )
    (tmp_path / "broken.json").write_text("{", encoding="utf-8")
    warnings = _board_integrity_warnings(tmp_path)
    assert "kbs-a has a parent that does not exist: kbs-gone" in warnings
    assert "kbs-b is part of a blocked-by cycle" in warnings
    assert "kbs-d depends on an issue that does not exist: kbs-none" in warnings
    assert _blocked_by_cycle_warnings([]) == []


def test_events_of_other_types_never_decide_a_conflict() -> None:
    events = [
        {
            "event_id": "e1",
            "event_type": "comment_added",
            "occurred_at": "2026-12-02T10:00:00.000Z",
            "payload": {},
        },
        {
            "event_id": "e2",
            "event_type": "state_transition",
            "occurred_at": "2026-12-02T10:00:00.000Z",
            "payload": {"to_status": "x"},
        },
    ]
    ours = build_record(title="Ours", updated_at="2026-12-03T10:00:00Z")
    theirs = build_record(title="Theirs", updated_at="2026-12-02T10:00:00Z")
    result = merge_issue_records(build_record(), ours, theirs, events)
    assert result.merged_record["title"] == "Ours"


def test_only_one_side_having_a_matching_event_makes_that_side_win() -> None:
    events = [
        {
            "event_id": "e1",
            "event_type": "field_updated",
            "occurred_at": "2026-12-02T10:00:00.000Z",
            "payload": {"changes": {"title": {"to": "Theirs"}}},
        }
    ]
    ours = build_record(title="Ours")
    theirs = build_record(title="Theirs")
    assert (
        merge_issue_records(build_record(), ours, theirs, events).merged_record["title"]
        == "Theirs"
    )
    events[0]["payload"]["changes"]["title"]["to"] = "Ours"
    assert (
        merge_issue_records(build_record(), ours, theirs, events).merged_record["title"]
        == "Ours"
    )


def test_a_field_removed_on_one_side_and_changed_on_the_other_keeps_the_change() -> (
    None
):
    base = build_record(extra="base")
    ours = build_record(extra="ours")
    theirs = build_record()
    result = merge_issue_records(base, ours, theirs, [])
    assert result.merged_record["extra"] == "ours"
    swapped = merge_issue_records(base, theirs, ours, [])
    assert swapped.merged_record["extra"] == "ours"
    assert result.conflicting_field_names == ["extra"]


def test_a_comment_edited_on_one_side_survives_an_addition_on_the_other() -> None:
    base = build_record(comments=[comment("c1", "base")])
    ours = build_record(comments=[comment("c1", "base"), comment("c2", "added")])
    theirs = build_record(comments=[comment("c1", "edited")])
    result = merge_issue_records(base, ours, theirs, [])
    texts = {entry["id"]: entry["text"] for entry in result.merged_record["comments"]}
    assert texts == {"c1": "edited", "c2": "added"}
    swapped = merge_issue_records(base, theirs, ours, [])
    assert swapped.merged_record == result.merged_record
