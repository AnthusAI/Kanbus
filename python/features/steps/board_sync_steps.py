"""Behave steps for kbs sync, kbs resolve and the board merge fixtures."""

from __future__ import annotations

import json
import shlex
import subprocess
from pathlib import Path
from types import SimpleNamespace

from behave import given, then, when

from features.steps.shared import run_cli
from kanbus.board_merge import merge_issue_texts

FIXTURES_ROOT = Path(__file__).resolve().parents[3] / "testdata" / "board-merge"


def _run_git(directory: Path, arguments: list[str]) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["git", *arguments],
        cwd=directory,
        capture_output=True,
        text=True,
        check=False,
    )


def _require_git_success(directory: Path, arguments: list[str]) -> None:
    completed = _run_git(directory, arguments)
    assert (
        completed.returncode == 0
    ), f"git {' '.join(arguments)} failed: {completed.stderr}"


@given('a shared board remote with clones "{first_name}" and "{second_name}"')
def given_shared_board_remote(
    context: object, first_name: str, second_name: str
) -> None:
    root = Path(context.temp_dir)
    remote_path = root / "remote.git"
    first_path = root / first_name
    remote_path.mkdir()
    first_path.mkdir()
    _require_git_success(remote_path, ["init", "--bare", "-b", "main"])
    _require_git_success(first_path, ["init", "-b", "main"])
    _require_git_success(first_path, ["config", "user.email", "team@example.com"])
    _require_git_success(first_path, ["config", "user.name", "Team"])
    context.working_directory = first_path
    run_cli(context, "kanbus init")
    assert context.result.exit_code == 0, context.result.output
    (first_path / "README.md").write_text("shared repository\n", encoding="utf-8")
    _require_git_success(first_path, ["add", "-A"])
    _require_git_success(first_path, ["commit", "-m", "Initial commit"])
    _require_git_success(first_path, ["remote", "add", "origin", str(remote_path)])
    _require_git_success(first_path, ["push", "-u", "origin", "main"])
    _require_git_success(root, ["clone", str(remote_path), second_name])
    second_path = root / second_name
    _require_git_success(second_path, ["config", "user.email", "team@example.com"])
    _require_git_success(second_path, ["config", "user.name", "Team"])


@given('I switch to clone "{name}"')
@when('I switch to clone "{name}"')
def switch_to_clone(context: object, name: str) -> None:
    context.working_directory = Path(context.temp_dir) / name


@given('the tracked file "{relative_path}" has uncommitted changes')
def given_tracked_file_modified(context: object, relative_path: str) -> None:
    (Path(context.working_directory) / relative_path).write_text(
        "local edit not yet committed\n", encoding="utf-8"
    )


def _run_git_command(context: object, arguments: str) -> None:
    completed = _run_git(Path(context.working_directory), shlex.split(arguments))
    context.last_command = f"git {arguments}"
    context.result = SimpleNamespace(
        exit_code=completed.returncode,
        stdout=completed.stdout,
        stderr=completed.stderr,
        output=completed.stdout + completed.stderr,
    )


@given('I run git "{arguments}"')
@when('I run git "{arguments}"')
def run_git_command(context: object, arguments: str) -> None:
    _run_git_command(context, arguments)


def _fixture_text(case_name: str, file_name: str) -> str:
    return (FIXTURES_ROOT / case_name / file_name).read_text(encoding="utf-8")


def _merge_fixture_both_orders(case_name: str) -> list[tuple[str, list[str]]]:
    base = _fixture_text(case_name, "base.json")
    ours = _fixture_text(case_name, "ours.json")
    theirs = _fixture_text(case_name, "theirs.json")
    events = json.loads(_fixture_text(case_name, "events.json"))
    return [
        merge_issue_texts(base, ours, theirs, events),
        merge_issue_texts(base, theirs, ours, events),
    ]


@when('I merge the board fixture "{case_name}"')
def when_merge_board_fixture(context: object, case_name: str) -> None:
    context.board_merge_fixture_case = case_name


@then("the merged issue should match the fixture expectation")
def then_merged_issue_matches(context: object) -> None:
    case_name = context.board_merge_fixture_case
    expected = _fixture_text(case_name, "expected.json")
    forward, reverse = _merge_fixture_both_orders(case_name)
    assert forward[0] == expected, "ours then theirs"
    assert reverse[0] == expected, "theirs then ours"


@then("the merge conflicts should match the fixture expectation")
def then_merge_conflicts_match(context: object) -> None:
    case_name = context.board_merge_fixture_case
    expected = json.loads(_fixture_text(case_name, "conflicts.json"))
    forward, reverse = _merge_fixture_both_orders(case_name)
    assert forward[1] == expected
    assert reverse[1] == expected


@given('the file "{relative_path}" contains "{text}"')
def given_file_contains(context: object, relative_path: str, text: str) -> None:
    (Path(context.working_directory) / relative_path).write_text(
        f"{text}\n", encoding="utf-8"
    )


def _install_remote_push_hook(context: object, message: str) -> None:
    hook_path = Path(context.temp_dir) / "remote.git" / "hooks" / "pre-receive"
    hook_path.write_text(
        f"#!/bin/sh\necho '{message}' >&2\nexit 1\n",
        encoding="utf-8",
    )
    hook_path.chmod(0o755)


@given("the remote refuses direct pushes as a protected branch")
def given_remote_protects_branch(context: object) -> None:
    _install_remote_push_hook(context, "GH006: Protected branch update failed")


@given("the remote rejects every push as out of date")
def given_remote_rejects_pushes_as_stale(context: object) -> None:
    _install_remote_push_hook(context, "remote rejected: fetch first")
