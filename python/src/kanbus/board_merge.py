"""Field-level three-way merge of one issue, following docs/GIT_SYNC.md."""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

MISSING = object()

DERIVED_FIELD_NAMES = (
    "updated_at",
    "closed_at",
    "right_now_summary",
    "right_now_updated_at",
)
SET_FIELD_NAMES = ("labels", "dependencies")
COMMENTS_FIELD_NAME = "comments"
CUSTOM_FIELD_NAME = "custom"
STATUS_FIELD_NAME = "status"


@dataclass
class IssueMergeResult:
    """Outcome of merging one issue.

    :param merged_record: Merged issue record with keys in output order.
    :type merged_record: dict[str, Any]
    :param conflicting_field_names: Sorted names of fields changed differently on both sides.
    :type conflicting_field_names: list[str]
    """

    merged_record: dict[str, Any]
    conflicting_field_names: list[str] = field(default_factory=list)


def canonical_json_text(value: Any) -> str:
    """Return compact JSON with sorted keys, used for tie-breaking and identity.

    :param value: Any JSON value.
    :type value: Any
    :return: Canonical text.
    :rtype: str
    """
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def normalize_timestamp_text(timestamp: Any) -> str:
    """Normalize an RFC 3339 UTC timestamp so text comparison orders by instant.

    :param timestamp: Timestamp text or None.
    :type timestamp: Any
    :return: Comparable text, empty for missing values.
    :rtype: str
    """
    if not isinstance(timestamp, str) or not timestamp:
        return ""
    text = timestamp[:-1] if timestamp.endswith("Z") else timestamp
    whole, _, fraction = text.partition(".")
    return f"{whole}.{fraction.ljust(9, '0')}"


def serialize_issue_record(record: dict[str, Any]) -> str:
    """Serialize an issue record the way the board stores it.

    :param record: Issue record.
    :type record: dict[str, Any]
    :return: Two-space pretty JSON without a trailing newline.
    :rtype: str
    """
    return json.dumps(record, indent=2, ensure_ascii=False)


def _event_sets_field_to(event: dict[str, Any], field_name: str, value: Any) -> bool:
    payload = event.get("payload") or {}
    event_type = event.get("event_type")
    if event_type == "field_updated":
        change = (payload.get("changes") or {}).get(field_name)
        return isinstance(change, dict) and change.get("to") == value
    if event_type == "state_transition" and field_name == STATUS_FIELD_NAME:
        return payload.get("to_status") == value
    return False


def _latest_event_key_setting_value(
    events: list[dict[str, Any]], field_name: str, value: Any
) -> tuple[str, str] | None:
    keys = [
        (normalize_timestamp_text(event.get("occurred_at")), str(event.get("event_id")))
        for event in events
        if _event_sets_field_to(event, field_name, value)
    ]
    return max(keys) if keys else None


def _choose_conflict_winner(
    field_name: str,
    ours_value: Any,
    theirs_value: Any,
    ours_record: dict[str, Any],
    theirs_record: dict[str, Any],
    events: list[dict[str, Any]],
) -> Any:
    ours_key = _latest_event_key_setting_value(events, field_name, ours_value)
    theirs_key = _latest_event_key_setting_value(events, field_name, theirs_value)
    if ours_key is not None and theirs_key is None:
        return ours_value
    if theirs_key is not None and ours_key is None:
        return theirs_value
    if ours_key is not None and theirs_key is not None and ours_key != theirs_key:
        return ours_value if ours_key > theirs_key else theirs_value
    ours_updated = normalize_timestamp_text(ours_record.get("updated_at"))
    theirs_updated = normalize_timestamp_text(theirs_record.get("updated_at"))
    if ours_updated != theirs_updated:
        return ours_value if ours_updated > theirs_updated else theirs_value
    return max(
        (ours_value, theirs_value),
        key=lambda candidate: canonical_json_text(candidate),
    )


def _merge_scalar(
    field_name: str,
    base_value: Any,
    ours_value: Any,
    theirs_value: Any,
    ours_record: dict[str, Any],
    theirs_record: dict[str, Any],
    events: list[dict[str, Any]],
    conflicts: list[str],
) -> Any:
    if ours_value == theirs_value:
        return ours_value
    if ours_value == base_value:
        return theirs_value
    if theirs_value == base_value:
        return ours_value
    conflicts.append(field_name)
    if ours_value is MISSING:
        return theirs_value
    if theirs_value is MISSING:
        return ours_value
    return _choose_conflict_winner(
        field_name, ours_value, theirs_value, ours_record, theirs_record, events
    )


def _merge_element_set(
    base_value: Any, ours_value: Any, theirs_value: Any
) -> list[Any]:
    base_list = base_value if isinstance(base_value, list) else []
    ours_list = ours_value if isinstance(ours_value, list) else []
    theirs_list = theirs_value if isinstance(theirs_value, list) else []
    base_identities = {canonical_json_text(element) for element in base_list}
    ours_identities = {canonical_json_text(element) for element in ours_list}
    theirs_identities = {canonical_json_text(element) for element in theirs_list}
    removed = (base_identities - ours_identities) | (base_identities - theirs_identities)
    survivors = [
        element
        for element in base_list
        if canonical_json_text(element) not in removed
    ]
    added_by_identity: dict[str, Any] = {}
    for element in ours_list + theirs_list:
        identity = canonical_json_text(element)
        if identity not in base_identities:
            added_by_identity[identity] = element
    return survivors + [added_by_identity[key] for key in sorted(added_by_identity)]


def _merge_comments(
    base_value: Any,
    ours_value: Any,
    theirs_value: Any,
    conflicts: list[str],
) -> list[Any]:
    def by_identifier(value: Any) -> dict[str, Any]:
        return {
            comment.get("id"): comment
            for comment in (value if isinstance(value, list) else [])
        }

    base_comments = by_identifier(base_value)
    ours_comments = by_identifier(ours_value)
    theirs_comments = by_identifier(theirs_value)
    merged: dict[str, Any] = {}
    for identifier in set(ours_comments) | set(theirs_comments):
        base_comment = base_comments.get(identifier, MISSING)
        ours_comment = ours_comments.get(identifier, MISSING)
        theirs_comment = theirs_comments.get(identifier, MISSING)
        if base_comment is not MISSING and (
            ours_comment is MISSING or theirs_comment is MISSING
        ):
            continue
        if ours_comment == theirs_comment:
            merged[identifier] = ours_comment
        elif ours_comment is MISSING:
            merged[identifier] = theirs_comment
        elif theirs_comment is MISSING:
            merged[identifier] = ours_comment
        elif ours_comment == base_comment:
            merged[identifier] = theirs_comment
        elif theirs_comment == base_comment:
            merged[identifier] = ours_comment
        else:
            conflicts.append(f"comments.{identifier}")
            merged[identifier] = max(
                (ours_comment, theirs_comment), key=canonical_json_text
            )
    return sorted(
        merged.values(),
        key=lambda comment: (
            normalize_timestamp_text(comment.get("created_at")),
            str(comment.get("id")),
        ),
    )


def _merge_custom(
    base_value: Any,
    ours_value: Any,
    theirs_value: Any,
    ours_record: dict[str, Any],
    theirs_record: dict[str, Any],
    events: list[dict[str, Any]],
    conflicts: list[str],
) -> dict[str, Any]:
    base_map = base_value if isinstance(base_value, dict) else {}
    ours_map = ours_value if isinstance(ours_value, dict) else {}
    theirs_map = theirs_value if isinstance(theirs_value, dict) else {}
    if ours_value == theirs_value or theirs_value == base_value:
        return ours_value
    if ours_value == base_value:
        return theirs_value
    merged: dict[str, Any] = {}
    for key in sorted(set(ours_map) | set(theirs_map)):
        value = _merge_scalar(
            f"custom.{key}",
            base_map.get(key, MISSING),
            ours_map.get(key, MISSING),
            theirs_map.get(key, MISSING),
            ours_record,
            theirs_record,
            events,
            conflicts,
        )
        if value is not MISSING:
            merged[key] = value
    return merged


def _later_timestamp_value(ours_value: Any, theirs_value: Any) -> Any:
    ours_text = normalize_timestamp_text(ours_value)
    theirs_text = normalize_timestamp_text(theirs_value)
    if ours_text != theirs_text:
        return ours_value if ours_text > theirs_text else theirs_value
    return max((ours_value, theirs_value), key=canonical_json_text)


def _merge_closed_at(
    merged_status: Any, ours_record: dict[str, Any], theirs_record: dict[str, Any]
) -> Any:
    candidates = [
        record.get("closed_at")
        for record in (ours_record, theirs_record)
        if record.get(STATUS_FIELD_NAME) == merged_status and record.get("closed_at")
    ]
    if not candidates:
        return None
    if len(candidates) == 1:
        return candidates[0]
    return _later_timestamp_value(candidates[0], candidates[1])


def _merge_right_now_pair(
    ours_record: dict[str, Any], theirs_record: dict[str, Any]
) -> dict[str, Any]:
    ours_stamp = normalize_timestamp_text(ours_record.get("right_now_updated_at"))
    theirs_stamp = normalize_timestamp_text(theirs_record.get("right_now_updated_at"))
    if ours_stamp != theirs_stamp:
        source = ours_record if ours_stamp > theirs_stamp else theirs_record
    else:
        source = max(
            (ours_record, theirs_record),
            key=lambda record: canonical_json_text(record.get("right_now_summary")),
        )
    return {
        name: source[name]
        for name in ("right_now_summary", "right_now_updated_at")
        if name in source
    }


def _output_key_order(
    ours_record: dict[str, Any], theirs_record: dict[str, Any]
) -> list[str]:
    ours_leads = (len(ours_record), canonical_json_text(ours_record)) >= (
        len(theirs_record),
        canonical_json_text(theirs_record),
    )
    primary, secondary = (
        (ours_record, theirs_record) if ours_leads else (theirs_record, ours_record)
    )
    return list(primary) + [key for key in secondary if key not in primary]


def merge_issue_records(
    base_record: dict[str, Any] | None,
    ours_record: dict[str, Any],
    theirs_record: dict[str, Any],
    events: list[dict[str, Any]],
) -> IssueMergeResult:
    """Merge two edited copies of one issue against their common base.

    :param base_record: Common ancestor, or None when both sides added the issue.
    :type base_record: dict[str, Any] | None
    :param ours_record: One side's record.
    :type ours_record: dict[str, Any]
    :param theirs_record: The other side's record.
    :type theirs_record: dict[str, Any]
    :param events: Events of this issue, used to order conflicting scalar edits.
    :type events: list[dict[str, Any]]
    :return: Merged record and the names of fields that conflicted.
    :rtype: IssueMergeResult
    """
    base = base_record or {}
    conflicts: list[str] = []
    merged: dict[str, Any] = {}
    key_order = _output_key_order(ours_record, theirs_record)
    for key in key_order:
        base_value = base.get(key, MISSING)
        ours_value = ours_record.get(key, MISSING)
        theirs_value = theirs_record.get(key, MISSING)
        if key in DERIVED_FIELD_NAMES:
            continue
        if key in SET_FIELD_NAMES or key == COMMENTS_FIELD_NAME:
            if ours_value is MISSING or theirs_value is MISSING:
                merged[key] = theirs_value if ours_value is MISSING else ours_value
                continue
        if key in SET_FIELD_NAMES:
            if ours_value == theirs_value:
                merged[key] = ours_value
            elif ours_value == base_value:
                merged[key] = theirs_value
            elif theirs_value == base_value:
                merged[key] = ours_value
            else:
                merged[key] = _merge_element_set(base_value, ours_value, theirs_value)
        elif key == COMMENTS_FIELD_NAME:
            if ours_value == theirs_value:
                merged[key] = ours_value
            elif ours_value == base_value:
                merged[key] = theirs_value
            elif theirs_value == base_value:
                merged[key] = ours_value
            else:
                merged[key] = _merge_comments(
                    base_value, ours_value, theirs_value, conflicts
                )
        elif key == CUSTOM_FIELD_NAME:
            merged[key] = _merge_custom(
                base_value,
                ours_value,
                theirs_value,
                ours_record,
                theirs_record,
                events,
                conflicts,
            )
        else:
            value = _merge_scalar(
                key,
                base_value,
                ours_value,
                theirs_value,
                ours_record,
                theirs_record,
                events,
                conflicts,
            )
            if value is not MISSING:
                merged[key] = value
    _apply_derived_fields(merged, key_order, ours_record, theirs_record)
    return IssueMergeResult(merged, sorted(set(conflicts)))


def _apply_derived_fields(
    merged: dict[str, Any],
    key_order: list[str],
    ours_record: dict[str, Any],
    theirs_record: dict[str, Any],
) -> None:
    right_now_pair = _merge_right_now_pair(ours_record, theirs_record)
    ordered: dict[str, Any] = {}
    for key in key_order:
        if key == "updated_at":
            ordered[key] = _later_timestamp_value(
                ours_record.get(key), theirs_record.get(key)
            )
        elif key == "closed_at":
            ordered[key] = _merge_closed_at(
                merged.get(STATUS_FIELD_NAME), ours_record, theirs_record
            )
        elif key in right_now_pair:
            ordered[key] = right_now_pair[key]
        elif key in merged:
            ordered[key] = merged[key]
    merged.clear()
    merged.update(ordered)


def load_events_for_issue(events_directory: Path, issue_identifier: str) -> list[dict[str, Any]]:
    """Load every event file that belongs to one issue.

    :param events_directory: Directory holding event files.
    :type events_directory: Path
    :param issue_identifier: Full issue identifier.
    :type issue_identifier: str
    :return: Parsed events.
    :rtype: list[dict[str, Any]]
    """
    if not events_directory.is_dir():
        return []
    events: list[dict[str, Any]] = []
    for path in sorted(events_directory.glob("*.json")):
        text = path.read_text(encoding="utf-8")
        if issue_identifier not in text:
            continue
        event = json.loads(text)
        if event.get("issue_id") == issue_identifier:
            events.append(event)
    return events


def merge_issue_texts(
    base_text: str | None,
    ours_text: str,
    theirs_text: str,
    events: list[dict[str, Any]],
) -> tuple[str, list[str]]:
    """Merge three issue file contents into the merged file contents.

    :param base_text: Common ancestor file text, or None.
    :type base_text: str | None
    :param ours_text: One side's file text.
    :type ours_text: str
    :param theirs_text: The other side's file text.
    :type theirs_text: str
    :param events: Events of the issue.
    :type events: list[dict[str, Any]]
    :return: Merged file text and conflicting field names.
    :rtype: tuple[str, list[str]]
    """
    result = merge_issue_records(
        json.loads(base_text) if base_text else None,
        json.loads(ours_text),
        json.loads(theirs_text),
        events,
    )
    return serialize_issue_record(result.merged_record), result.conflicting_field_names
