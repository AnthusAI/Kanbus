from __future__ import annotations

from pathlib import Path

import pytest

from kanbus import board_sync
from kanbus.board_sync import BoardSyncError

ISSUES_PREFIX = "project/issues/"


def test_failed_git_command_raises_a_board_sync_error(tmp_path: Path) -> None:
    with pytest.raises(BoardSyncError, match="failed"):
        board_sync._run_git_checked(tmp_path, ["rev-parse", "--verify", "nothing"])


def test_a_modify_delete_conflict_keeps_the_surviving_version(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    stages = {1: "{}", 2: None, 3: '{"id": "kbs-1"}'}
    monkeypatch.setattr(
        board_sync, "_read_stage_blob", lambda root, stage, path: stages[stage]
    )
    monkeypatch.setattr(board_sync, "_run_git_checked", lambda root, arguments: "")
    path = f"{ISSUES_PREFIX}kbs-1.json"
    (tmp_path / "project" / "issues").mkdir(parents=True)
    fields = board_sync._resolve_one_issue_file(tmp_path, path, tmp_path / "events")
    assert fields == []
    assert (tmp_path / path).read_text(encoding="utf-8") == '{"id": "kbs-1"}'


def test_a_conflict_with_no_readable_version_is_an_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(board_sync, "_read_stage_blob", lambda root, stage, path: None)
    with pytest.raises(BoardSyncError, match="no readable versions"):
        board_sync._resolve_one_issue_file(
            tmp_path, f"{ISSUES_PREFIX}kbs-1.json", tmp_path
        )


def test_resolve_only_touches_requested_paths(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(board_sync, "_repository_root", lambda root: tmp_path)
    monkeypatch.setattr(
        board_sync,
        "_relative_board_prefixes",
        lambda root: (ISSUES_PREFIX, "project/events/"),
    )
    monkeypatch.setattr(
        board_sync, "_conflicted_paths", lambda root: [f"{ISSUES_PREFIX}kbs-1.json"]
    )
    report = board_sync.resolve_conflicted_issue_files(tmp_path, ["other.json"])
    assert report.resolved_identifiers == []
    assert report.skipped_paths == []


@pytest.mark.parametrize(
    ("stderr", "expected"),
    [
        ("remote rejected: fetch first", "remote_moved"),
        ("GH006 protected branch", "needs_pull_request"),
    ],
)
def test_push_failures_are_classified(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    stderr: str,
    expected: str,
) -> None:
    monkeypatch.setattr(
        board_sync,
        "_run_git",
        lambda root, arguments: board_sync._GitOutput(False, "", stderr),
    )
    upstream = board_sync._UpstreamTracking("origin", "main", "origin/main")
    assert board_sync._push_current_branch(tmp_path, upstream) == expected


def test_an_unclassified_push_failure_is_an_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(
        board_sync,
        "_run_git",
        lambda root, arguments: board_sync._GitOutput(False, "", "disk quota exceeded"),
    )
    upstream = board_sync._UpstreamTracking("origin", "main", "origin/main")
    with pytest.raises(BoardSyncError, match="git push failed"):
        board_sync._push_current_branch(tmp_path, upstream)
