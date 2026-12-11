"""Behave steps for issue file format compatibility scenarios."""

from __future__ import annotations

import json
from pathlib import Path

from behave import given, then


def _issue_file(context: object, identifier: str) -> Path:
    working_directory = getattr(context, "working_directory", None)
    if working_directory is None:
        raise RuntimeError("working directory not set")
    return Path(working_directory) / "project" / "issues" / f"{identifier}.json"


@given(
    'the issue file for "{identifier}" has an extra field "{field}" set to "{value}"'
)
def given_issue_file_has_extra_field(
    context: object, identifier: str, field: str, value: str
) -> None:
    path = _issue_file(context, identifier)
    record = json.loads(path.read_text(encoding="utf-8"))
    record[field] = value
    path.write_text(json.dumps(record, indent=2), encoding="utf-8")


@then(
    'the issue file for "{identifier}" should still have the field "{field}" set to "{value}"'
)
def then_issue_file_still_has_field(
    context: object, identifier: str, field: str, value: str
) -> None:
    record = json.loads(_issue_file(context, identifier).read_text(encoding="utf-8"))
    assert record.get(field) == value, f"{field} was {record.get(field)!r}"
