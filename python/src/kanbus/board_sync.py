"""Share a board between clones: ``kbs sync``, ``kbs resolve`` and the merge driver."""

from __future__ import annotations

import json
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

from kanbus.board_merge import load_events_for_issue, merge_issue_texts
from kanbus.file_io import ensure_git_repository
from kanbus.issue_commit import commit_project_issues
from kanbus.project import ProjectMarkerError, load_project_directory

MAXIMUM_PUSH_ATTEMPTS = 3
MERGE_IDENTITY_FLAGS = ["-c", "user.email=kanbus@localhost", "-c", "user.name=Kanbus"]
PROTECTED_BRANCH_MARKERS = ("protected branch", "GH006", "GH013", "pull request")
MERGE_DRIVER_NAME = "kanbus"


class BoardSyncError(RuntimeError):
    """Raised when syncing or resolving the board fails."""


@dataclass(frozen=True)
class SyncOptions:
    """Options for ``kbs sync``.

    :param dry_run: Report what would merge without changing anything.
    :type dry_run: bool
    :param skip_push: Merge but do not push.
    :type skip_push: bool
    """

    dry_run: bool = False
    skip_push: bool = False


@dataclass
class ResolveReport:
    """Result of resolving conflicted issue files.

    :param resolved_identifiers: Issue identifiers that were resolved.
    :type resolved_identifiers: list[str]
    :param conflicts_by_identifier: Identifiers with fields both sides changed.
    :type conflicts_by_identifier: list[tuple[str, list[str]]]
    :param skipped_paths: Conflicted paths that are not issue files.
    :type skipped_paths: list[str]
    """

    resolved_identifiers: list[str] = field(default_factory=list)
    conflicts_by_identifier: list[tuple[str, list[str]]] = field(default_factory=list)
    skipped_paths: list[str] = field(default_factory=list)


@dataclass(frozen=True)
class _GitOutput:
    success: bool
    stdout: str
    stderr: str


@dataclass(frozen=True)
class _UpstreamTracking:
    remote: str
    remote_branch: str
    tracking_reference: str


def _run_git(root: Path, arguments: list[str]) -> _GitOutput:
    completed = subprocess.run(
        ["git", *arguments],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    return _GitOutput(
        completed.returncode == 0,
        completed.stdout.rstrip(),
        completed.stderr.rstrip(),
    )


def _run_git_checked(root: Path, arguments: list[str]) -> str:
    output = _run_git(root, arguments)
    if output.success:
        return output.stdout
    raise BoardSyncError(
        f"git {' '.join(arguments)} failed: {output.stderr or output.stdout}"
    )


def _repository_root(root: Path) -> Path:
    ensure_git_repository(root)
    return Path(_run_git_checked(root, ["rev-parse", "--show-toplevel"]))


def _relative_board_prefixes(root: Path) -> tuple[str, str]:
    top_level = _repository_root(root).resolve()
    project_directory = load_project_directory(root).resolve()
    relative = project_directory.relative_to(top_level).as_posix()
    return f"{relative}/issues/", f"{relative}/events/"


def _tracked_changes_outside_board(
    root: Path, board_prefixes: tuple[str, str]
) -> list[str]:
    status = _run_git_checked(root, ["status", "--porcelain", "--untracked-files=no"])
    paths = [line[3:].strip('"') for line in status.splitlines() if len(line) > 3]
    return [path for path in paths if not path.startswith(board_prefixes)]


def _merge_in_progress(root: Path) -> bool:
    marker = Path(_run_git_checked(root, ["rev-parse", "--git-path", "MERGE_HEAD"]))
    return (marker if marker.is_absolute() else root / marker).exists()


def _plural(count: int, singular: str) -> str:
    return f"{count} {singular}" if count == 1 else f"{count} {singular}s"


def _read_stage_blob(root: Path, stage: int, path: str) -> str | None:
    output = _run_git(root, ["show", f":{stage}:{path}"])
    return output.stdout if output.success else None


def _conflicted_paths(root: Path) -> list[str]:
    listing = _run_git_checked(root, ["diff", "--name-only", "--diff-filter=U"])
    return listing.splitlines()


def _resolve_one_issue_file(root: Path, path: str, events_directory: Path) -> list[str]:
    base_text = _read_stage_blob(root, 1, path)
    ours_text = _read_stage_blob(root, 2, path)
    theirs_text = _read_stage_blob(root, 3, path)
    issue_identifier = Path(path).stem
    if ours_text is not None and theirs_text is not None:
        events = load_events_for_issue(events_directory, issue_identifier)
        merged_text, conflicting_fields = merge_issue_texts(
            base_text, ours_text, theirs_text, events
        )
    elif ours_text is not None or theirs_text is not None:
        merged_text = ours_text if ours_text is not None else theirs_text
        conflicting_fields = []
    else:
        raise BoardSyncError(f"no readable versions of {path}")
    (root / path).write_text(merged_text, encoding="utf-8")
    _run_git_checked(root, ["add", "--", path])
    return conflicting_fields


def resolve_conflicted_issue_files(
    root: Path, requested_paths: list[str]
) -> ResolveReport:
    """Resolve conflicted issue files in the repository using the board merge rules.

    :param root: Repository root, or any directory inside it.
    :type root: Path
    :param requested_paths: Repository-relative paths, or empty for all conflicted issue files.
    :type requested_paths: list[str]
    :return: What was resolved and what was left alone.
    :rtype: ResolveReport
    :raises BoardSyncError: If git fails or an issue file cannot be merged.
    """
    top_level = _repository_root(root)
    issues_prefix, events_prefix = _relative_board_prefixes(top_level)
    events_directory = top_level / events_prefix.rstrip("/")
    report = ResolveReport()
    for path in _conflicted_paths(top_level):
        if requested_paths and path not in requested_paths:
            continue
        if not path.startswith(issues_prefix) or not path.endswith(".json"):
            report.skipped_paths.append(path)
            continue
        fields = _resolve_one_issue_file(top_level, path, events_directory)
        identifier = Path(path).stem
        if fields:
            report.conflicts_by_identifier.append((identifier, fields))
        report.resolved_identifiers.append(identifier)
    return report


def format_resolve_report(report: ResolveReport) -> str:
    """Format a resolve report for the terminal.

    :param report: Result of :func:`resolve_conflicted_issue_files`.
    :type report: ResolveReport
    :return: Text to print.
    :rtype: str
    """
    lines: list[str] = []
    if not report.resolved_identifiers:
        lines.append("No conflicted issue files")
    else:
        lines.append(f"Resolved {_plural(len(report.resolved_identifiers), 'issue')}")
        lines.extend(f"  {identifier}" for identifier in report.resolved_identifiers)
    for identifier, fields in report.conflicts_by_identifier:
        lines.append(
            f"Both sides changed {', '.join(fields)} on {identifier}; kept the later edit"
        )
    if report.skipped_paths:
        lines.append(f"Left for you to resolve: {', '.join(report.skipped_paths)}")
    return "\n".join(lines)


def run_merge_driver(
    root: Path, base_path: Path, ours_path: Path, theirs_path: Path
) -> None:
    """Merge three files for the git merge driver, writing the result over ours.

    :param root: Directory the driver runs in, used to find the event log.
    :type root: Path
    :param base_path: Common ancestor file.
    :type base_path: Path
    :param ours_path: Current branch file, overwritten with the merge.
    :type ours_path: Path
    :param theirs_path: Other branch file.
    :type theirs_path: Path
    """
    base_text = base_path.read_text(encoding="utf-8")
    ours_text = ours_path.read_text(encoding="utf-8")
    theirs_text = theirs_path.read_text(encoding="utf-8")
    issue_identifier = json.loads(ours_text).get("id", "")
    try:
        events = load_events_for_issue(
            load_project_directory(root) / "events", issue_identifier
        )
    except (ProjectMarkerError, OSError, ValueError):
        events = []
    merged_text, _ = merge_issue_texts(
        base_text if base_text.strip() else None, ours_text, theirs_text, events
    )
    ours_path.write_text(merged_text, encoding="utf-8")


def configure_merge_driver(root: Path, driver_command: str) -> None:
    """Configure the optional merge driver for this clone only.

    :param root: Repository root.
    :type root: Path
    :param driver_command: Command that runs the driver, such as ``kanbus``.
    :type driver_command: str
    """
    top_level = _repository_root(root)
    issues_prefix, _ = _relative_board_prefixes(top_level)
    _run_git_checked(
        top_level, ["config", f"merge.{MERGE_DRIVER_NAME}.name", "Kanbus issue merge"]
    )
    _run_git_checked(
        top_level,
        [
            "config",
            f"merge.{MERGE_DRIVER_NAME}.driver",
            f"{driver_command} merge-driver %O %A %B",
        ],
    )
    attributes_location = _run_git_checked(
        top_level, ["rev-parse", "--git-path", "info/attributes"]
    )
    attributes_path = top_level / attributes_location
    attribute_line = f"{issues_prefix}*.json merge={MERGE_DRIVER_NAME}"
    existing = (
        attributes_path.read_text(encoding="utf-8") if attributes_path.exists() else ""
    )
    if attribute_line in existing.splitlines():
        return
    attributes_path.parent.mkdir(parents=True, exist_ok=True)
    separator = "" if not existing or existing.endswith("\n") else "\n"
    attributes_path.write_text(
        f"{existing}{separator}{attribute_line}\n", encoding="utf-8"
    )


def _find_upstream(root: Path) -> _UpstreamTracking | None:
    branch = _run_git_checked(root, ["rev-parse", "--abbrev-ref", "HEAD"])
    remote = _run_git(root, ["config", f"branch.{branch}.remote"])
    merge_reference = _run_git(root, ["config", f"branch.{branch}.merge"])
    if not remote.success or not merge_reference.success:
        return None
    remote_branch = merge_reference.stdout.removeprefix("refs/heads/")
    return _UpstreamTracking(
        remote.stdout, remote_branch, f"{remote.stdout}/{remote_branch}"
    )


def _ahead_and_behind(root: Path, tracking_reference: str) -> tuple[int, int]:
    counts = _run_git_checked(
        root,
        ["rev-list", "--left-right", "--count", f"HEAD...{tracking_reference}"],
    ).split()
    return int(counts[0]), int(counts[1])


def _issue_identifiers_changed_upstream(
    root: Path, tracking_reference: str, issues_prefix: str
) -> list[str]:
    listing = _run_git_checked(
        root,
        [
            "diff",
            "--name-only",
            f"HEAD...{tracking_reference}",
            "--",
            issues_prefix,
        ],
    )
    return [Path(path).stem for path in listing.splitlines()]


def _merge_upstream(
    root: Path,
    tracking_reference: str,
    issues_prefix: str,
    report: ResolveReport,
) -> None:
    merge = _run_git(
        root, [*MERGE_IDENTITY_FLAGS, "merge", "--no-edit", tracking_reference]
    )
    if merge.success:
        return
    conflicted = _conflicted_paths(root)
    outside_board = [path for path in conflicted if not path.startswith(issues_prefix)]
    if not conflicted or outside_board:
        _run_git(root, ["merge", "--abort"])
        detail = (
            merge.stderr
            if not outside_board
            else f"conflicts outside the board: {', '.join(outside_board)}"
        )
        raise BoardSyncError(
            f"Sync could not merge {tracking_reference}: {detail}. Nothing was changed."
        )
    resolved = resolve_conflicted_issue_files(root, [])
    report.resolved_identifiers.extend(resolved.resolved_identifiers)
    report.conflicts_by_identifier.extend(resolved.conflicts_by_identifier)
    _run_git_checked(root, [*MERGE_IDENTITY_FLAGS, "commit", "--no-edit"])


def _blocked_by_cycle_warnings(records: list[dict]) -> list[str]:
    blockers: dict[str, list[str]] = {}
    for record in records:
        for dependency in record.get("dependencies") or []:
            if dependency.get("type") == "blocked-by" and dependency.get("target"):
                blockers.setdefault(record.get("id", ""), []).append(
                    dependency["target"]
                )
    warnings: list[str] = []
    for start, direct_blockers in blockers.items():
        stack = list(direct_blockers)
        visited: set[str] = set()
        while stack:
            current = stack.pop()
            if current == start:
                warnings.append(f"{start} is part of a blocked-by cycle")
                break
            if current not in visited:
                visited.add(current)
                stack.extend(blockers.get(current, []))
    return warnings


def _board_integrity_warnings(issues_directory: Path) -> list[str]:
    records: list[dict] = []
    for path in sorted(issues_directory.glob("*.json")):
        try:
            records.append(json.loads(path.read_text(encoding="utf-8")))
        except (OSError, ValueError):
            continue
    known = {record.get("id") for record in records}
    warnings: list[str] = []
    for record in records:
        identifier = record.get("id", "")
        parent = record.get("parent")
        if isinstance(parent, str) and parent not in known:
            warnings.append(f"{identifier} has a parent that does not exist: {parent}")
        for dependency in record.get("dependencies") or []:
            target = dependency.get("target")
            if isinstance(target, str) and target not in known:
                warnings.append(
                    f"{identifier} depends on an issue that does not exist: {target}"
                )
    warnings.extend(_blocked_by_cycle_warnings(records))
    return sorted(warnings)


def _push_current_branch(root: Path, upstream: _UpstreamTracking) -> str:
    push = _run_git(root, ["push", upstream.remote, f"HEAD:{upstream.remote_branch}"])
    if push.success:
        return "pushed"
    if any(marker in push.stderr for marker in PROTECTED_BRANCH_MARKERS):
        return "needs_pull_request"
    if "rejected" in push.stderr or "fetch first" in push.stderr:
        return "remote_moved"
    raise BoardSyncError(f"git push failed: {push.stderr}")


def sync_board(root: Path, options: SyncOptions) -> str:
    """Merge the upstream board into the current branch and push the result.

    :param root: Repository root.
    :type root: Path
    :param options: Dry run and push settings.
    :type options: SyncOptions
    :return: Text to print.
    :rtype: str
    :raises BoardSyncError: If files outside the board are modified, git fails, or the merge cannot complete.
    """
    top_level = _repository_root(root)
    board_prefixes = _relative_board_prefixes(top_level)
    issues_prefix = board_prefixes[0]
    if _merge_in_progress(top_level):
        raise BoardSyncError(
            "A merge is in progress. Run kbs resolve, finish the merge, then sync again."
        )
    outside_board = _tracked_changes_outside_board(top_level, board_prefixes)
    if outside_board:
        raise BoardSyncError(
            "Cannot sync with uncommitted changes outside the board: "
            f"{', '.join(outside_board)}. Commit or stash them first."
        )
    lines: list[str] = []
    changed = False
    if not options.dry_run and commit_project_issues(top_level).committed:
        lines.append("Committed local board changes")
        changed = True
    upstream = _find_upstream(top_level)
    if upstream is None:
        lines.append("No upstream is configured for this branch; nothing to sync with")
        return "\n".join(lines)
    _run_git_checked(top_level, ["fetch", upstream.remote])
    ahead, behind = _ahead_and_behind(top_level, upstream.tracking_reference)
    if options.dry_run:
        if behind == 0:
            lines.append("Already up to date")
        else:
            lines.append(
                f"Would merge {_plural(behind, 'commit')} from {upstream.tracking_reference}"
            )
            lines.extend(
                f"  {identifier}"
                for identifier in _issue_identifiers_changed_upstream(
                    top_level, upstream.tracking_reference, issues_prefix
                )
            )
        if ahead > 0:
            lines.append(f"Would push {_plural(ahead, 'commit')}")
        return "\n".join(lines)
    report = ResolveReport()
    needs_pull_request = False
    for attempt in range(MAXIMUM_PUSH_ATTEMPTS):
        ahead, behind = _ahead_and_behind(top_level, upstream.tracking_reference)
        if behind > 0:
            _merge_upstream(
                top_level, upstream.tracking_reference, issues_prefix, report
            )
            lines.append(
                f"Merged {_plural(behind, 'commit')} from {upstream.tracking_reference}"
            )
            changed = True
        ahead_after_merge, _ = _ahead_and_behind(top_level, upstream.tracking_reference)
        if options.skip_push or (ahead == 0 and ahead_after_merge == 0):
            break
        outcome = _push_current_branch(top_level, upstream)
        if outcome == "pushed":
            lines.append(f"Pushed to {upstream.tracking_reference}")
            changed = True
            break
        if outcome == "needs_pull_request":
            needs_pull_request = True
            break
        if attempt + 1 == MAXIMUM_PUSH_ATTEMPTS:
            raise BoardSyncError(
                "The remote kept changing during sync; run kbs sync again"
            )
        _run_git_checked(top_level, ["fetch", upstream.remote])
    if needs_pull_request:
        lines.append(
            f"Merged locally. {upstream.tracking_reference} does not accept direct "
            "pushes; open a pull request to share the board changes"
        )
    if report.resolved_identifiers:
        lines.append(format_resolve_report(report))
    lines.extend(
        f"Warning: {warning}"
        for warning in _board_integrity_warnings(top_level / issues_prefix.rstrip("/"))
    )
    if not changed and not report.resolved_identifiers:
        lines.insert(0, "Already up to date")
    return "\n".join(lines)
