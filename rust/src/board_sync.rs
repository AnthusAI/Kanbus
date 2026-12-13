//! Share a board between clones: `kbs sync`, `kbs resolve` and the merge driver.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::board_merge::{load_events_for_issue, merge_issue_texts};
use crate::error::KanbusError;
use crate::file_io::{ensure_git_repository, load_project_directory};
use crate::issue_commit::commit_project_issues;

const MAXIMUM_PUSH_ATTEMPTS: usize = 3;
const MERGE_IDENTITY_FLAGS: [&str; 4] = [
    "-c",
    "user.email=kanbus@localhost",
    "-c",
    "user.name=Kanbus",
];
const PROTECTED_BRANCH_MARKERS: [&str; 4] = ["protected branch", "GH006", "GH013", "pull request"];
const MERGE_DRIVER_NAME: &str = "kanbus";

/// Options for `kbs sync`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SyncOptions {
    /// Report what a merge would do without changing anything.
    pub dry_run: bool,
    /// Merge but do not push.
    pub skip_push: bool,
}

/// Result of resolving conflicted issue files.
#[derive(Debug, Clone, Default)]
pub struct ResolveReport {
    /// Issue identifiers that were resolved.
    pub resolved_identifiers: Vec<String>,
    /// Issue identifiers where both sides changed the same field, with the field names.
    pub conflicts_by_identifier: Vec<(String, Vec<String>)>,
    /// Conflicted paths that are not issue files and were left alone.
    pub skipped_paths: Vec<String>,
}

struct GitOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

fn run_git(root: &Path, arguments: &[&str]) -> Result<GitOutput, KanbusError> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(root)
        .output()
        .map_err(|error| KanbusError::Io(error.to_string()))?;
    Ok(GitOutput {
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_string(),
        stderr: String::from_utf8_lossy(&output.stderr)
            .trim_end()
            .to_string(),
    })
}

fn run_git_checked(root: &Path, arguments: &[&str]) -> Result<String, KanbusError> {
    let output = run_git(root, arguments)?;
    if output.success {
        Ok(output.stdout)
    } else {
        Err(KanbusError::IssueOperation(format!(
            "git {} failed: {}",
            arguments.join(" "),
            if output.stderr.is_empty() {
                output.stdout
            } else {
                output.stderr
            }
        )))
    }
}

fn repository_root(root: &Path) -> Result<PathBuf, KanbusError> {
    ensure_git_repository(root)?;
    Ok(PathBuf::from(run_git_checked(
        root,
        &["rev-parse", "--show-toplevel"],
    )?))
}

fn relative_board_prefixes(root: &Path) -> Result<(String, String), KanbusError> {
    let top_level = repository_root(root)?;
    let project_directory = load_project_directory(root)?;
    let project_directory = project_directory
        .canonicalize()
        .unwrap_or(project_directory);
    let top_level = top_level.canonicalize().unwrap_or(top_level);
    let relative = project_directory
        .strip_prefix(&top_level)
        .map_err(|error| KanbusError::Io(error.to_string()))?
        .to_string_lossy()
        .replace('\\', "/");
    Ok((format!("{relative}/issues/"), format!("{relative}/events/")))
}

fn tracked_changes_outside_board(
    root: &Path,
    board_prefixes: &(String, String),
) -> Result<Vec<String>, KanbusError> {
    let status = run_git_checked(root, &["status", "--porcelain", "--untracked-files=no"])?;
    Ok(status
        .lines()
        .filter_map(|line| line.get(3..))
        .map(|path| path.trim_matches('"').to_string())
        .filter(|path| !path.starts_with(&board_prefixes.0) && !path.starts_with(&board_prefixes.1))
        .collect())
}

fn merge_in_progress(root: &Path) -> Result<bool, KanbusError> {
    let marker = run_git_checked(root, &["rev-parse", "--git-path", "MERGE_HEAD"])?;
    let marker_path = PathBuf::from(&marker);
    let marker_path = if marker_path.is_absolute() {
        marker_path
    } else {
        root.join(marker_path)
    };
    Ok(marker_path.exists())
}

fn plural(count: usize, singular: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {singular}s")
    }
}

fn read_stage_blob(root: &Path, stage: u8, path: &str) -> Result<Option<String>, KanbusError> {
    let output = run_git(root, &["show", &format!(":{stage}:{path}")])?;
    Ok(if output.success {
        Some(output.stdout)
    } else {
        None
    })
}

fn conflicted_paths(root: &Path) -> Result<Vec<String>, KanbusError> {
    let listing = run_git_checked(root, &["diff", "--name-only", "--diff-filter=U"])?;
    Ok(listing.lines().map(str::to_string).collect())
}

fn resolve_one_issue_file(
    root: &Path,
    path: &str,
    events_directory: &Path,
) -> Result<Vec<String>, KanbusError> {
    let base_text = read_stage_blob(root, 1, path)?;
    let ours_text = read_stage_blob(root, 2, path)?;
    let theirs_text = read_stage_blob(root, 3, path)?;
    let issue_identifier = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_string();
    let (merged_text, conflicting_fields) = match (ours_text, theirs_text) {
        (Some(ours), Some(theirs)) => {
            let events = load_events_for_issue(events_directory, &issue_identifier)?;
            merge_issue_texts(base_text.as_deref(), &ours, &theirs, &events)?
        }
        (Some(only), None) | (None, Some(only)) => (only, Vec::new()),
        (None, None) => {
            return Err(KanbusError::IssueOperation(format!(
                "no readable versions of {path}"
            )))
        }
    };
    std::fs::write(root.join(path), merged_text)
        .map_err(|error| KanbusError::Io(error.to_string()))?;
    run_git_checked(root, &["add", "--", path])?;
    Ok(conflicting_fields)
}

/// Resolve conflicted issue files in the repository using the board merge rules.
///
/// # Arguments
/// * `root` - Repository root (or any directory inside it).
/// * `requested_paths` - Repository-relative paths to resolve, or empty for all conflicted issue files.
///
/// # Errors
/// Returns `KanbusError` when git fails or an issue file cannot be merged.
pub fn resolve_conflicted_issue_files(
    root: &Path,
    requested_paths: &[String],
) -> Result<ResolveReport, KanbusError> {
    let top_level = repository_root(root)?;
    let board_prefixes = relative_board_prefixes(&top_level)?;
    let events_directory = top_level.join(board_prefixes.1.trim_end_matches('/'));
    let mut report = ResolveReport::default();
    for path in conflicted_paths(&top_level)? {
        if !requested_paths.is_empty() && !requested_paths.contains(&path) {
            continue;
        }
        if !path.starts_with(&board_prefixes.0) || !path.ends_with(".json") {
            report.skipped_paths.push(path);
            continue;
        }
        let fields = resolve_one_issue_file(&top_level, &path, &events_directory)?;
        let identifier = Path::new(&path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_string();
        if !fields.is_empty() {
            report
                .conflicts_by_identifier
                .push((identifier.clone(), fields));
        }
        report.resolved_identifiers.push(identifier);
    }
    Ok(report)
}

/// Format a resolve report for the terminal.
///
/// # Arguments
/// * `report` - Result of `resolve_conflicted_issue_files`.
pub fn format_resolve_report(report: &ResolveReport) -> String {
    let mut lines = Vec::new();
    if report.resolved_identifiers.is_empty() {
        lines.push("No conflicted issue files".to_string());
    } else {
        lines.push(format!(
            "Resolved {}",
            plural(report.resolved_identifiers.len(), "issue")
        ));
        for identifier in &report.resolved_identifiers {
            lines.push(format!("  {identifier}"));
        }
    }
    for (identifier, fields) in &report.conflicts_by_identifier {
        lines.push(format!(
            "Both sides changed {} on {identifier}; kept the later edit",
            fields.join(", ")
        ));
    }
    if !report.skipped_paths.is_empty() {
        lines.push(format!(
            "Left for you to resolve: {}",
            report.skipped_paths.join(", ")
        ));
    }
    lines.join("\n")
}

/// Merge three files for the git merge driver, writing the result over the ours file.
///
/// # Arguments
/// * `root` - Directory the driver runs in, used to find the event log.
/// * `base_path` - Common ancestor file.
/// * `ours_path` - Current branch file, overwritten with the merge.
/// * `theirs_path` - Other branch file.
///
/// # Errors
/// Returns `KanbusError::Io` when a file cannot be read, written or parsed.
pub fn run_merge_driver(
    root: &Path,
    base_path: &Path,
    ours_path: &Path,
    theirs_path: &Path,
) -> Result<(), KanbusError> {
    let read = |path: &Path| {
        std::fs::read_to_string(path).map_err(|error| KanbusError::Io(error.to_string()))
    };
    let base_text = read(base_path)?;
    let ours_text = read(ours_path)?;
    let theirs_text = read(theirs_path)?;
    let issue_identifier = serde_json::from_str::<Value>(&ours_text)
        .ok()
        .and_then(|record| record.get("id").and_then(Value::as_str).map(str::to_string))
        .unwrap_or_default();
    let events = match load_project_directory(root) {
        Ok(project_directory) => {
            load_events_for_issue(&project_directory.join("events"), &issue_identifier)?
        }
        Err(_) => Vec::new(),
    };
    let base = if base_text.trim().is_empty() {
        None
    } else {
        Some(base_text.as_str())
    };
    let (merged_text, _) = merge_issue_texts(base, &ours_text, &theirs_text, &events)?;
    std::fs::write(ours_path, merged_text).map_err(|error| KanbusError::Io(error.to_string()))
}

/// Configure the optional merge driver for this clone only.
///
/// # Arguments
/// * `root` - Repository root.
/// * `driver_command` - Command that runs the merge driver, such as `kbs`.
///
/// # Errors
/// Returns `KanbusError` when git configuration or the attributes file cannot be written.
pub fn configure_merge_driver(root: &Path, driver_command: &str) -> Result<(), KanbusError> {
    let top_level = repository_root(root)?;
    let board_prefixes = relative_board_prefixes(&top_level)?;
    run_git_checked(
        &top_level,
        &[
            "config",
            &format!("merge.{MERGE_DRIVER_NAME}.name"),
            "Kanbus issue merge",
        ],
    )?;
    run_git_checked(
        &top_level,
        &[
            "config",
            &format!("merge.{MERGE_DRIVER_NAME}.driver"),
            &format!("{driver_command} merge-driver %O %A %B"),
        ],
    )?;
    let attributes_location =
        run_git_checked(&top_level, &["rev-parse", "--git-path", "info/attributes"])?;
    let attributes_path = top_level.join(attributes_location);
    let attribute_line = format!("{}*.json merge={MERGE_DRIVER_NAME}", board_prefixes.0);
    let existing = std::fs::read_to_string(&attributes_path).unwrap_or_default();
    if existing.lines().any(|line| line == attribute_line) {
        return Ok(());
    }
    if let Some(parent) = attributes_path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| KanbusError::Io(error.to_string()))?;
    }
    let separator = if existing.is_empty() || existing.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    std::fs::write(
        &attributes_path,
        format!("{existing}{separator}{attribute_line}\n"),
    )
    .map_err(|error| KanbusError::Io(error.to_string()))
}

struct UpstreamTracking {
    remote: String,
    remote_branch: String,
    tracking_reference: String,
}

fn find_upstream(root: &Path) -> Result<Option<UpstreamTracking>, KanbusError> {
    let branch = run_git_checked(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let remote = run_git(root, &["config", &format!("branch.{branch}.remote")])?;
    let merge_reference = run_git(root, &["config", &format!("branch.{branch}.merge")])?;
    if !remote.success || !merge_reference.success {
        return Ok(None);
    }
    let remote_branch = merge_reference
        .stdout
        .trim_start_matches("refs/heads/")
        .to_string();
    Ok(Some(UpstreamTracking {
        tracking_reference: format!("{}/{}", remote.stdout, remote_branch),
        remote: remote.stdout,
        remote_branch,
    }))
}

fn ahead_and_behind(root: &Path, tracking_reference: &str) -> Result<(usize, usize), KanbusError> {
    let counts = run_git_checked(
        root,
        &[
            "rev-list",
            "--left-right",
            "--count",
            &format!("HEAD...{tracking_reference}"),
        ],
    )?;
    let mut parts = counts
        .split_whitespace()
        .map(|part| part.parse::<usize>().unwrap_or(0));
    Ok((parts.next().unwrap_or(0), parts.next().unwrap_or(0)))
}

fn issue_identifiers_changed_upstream(
    root: &Path,
    tracking_reference: &str,
    issues_prefix: &str,
) -> Result<Vec<String>, KanbusError> {
    let listing = run_git_checked(
        root,
        &[
            "diff",
            "--name-only",
            &format!("HEAD...{tracking_reference}"),
            "--",
            issues_prefix,
        ],
    )?;
    Ok(listing
        .lines()
        .filter_map(|path| Path::new(path).file_stem())
        .filter_map(|stem| stem.to_str())
        .map(str::to_string)
        .collect())
}

fn merge_upstream(
    root: &Path,
    tracking_reference: &str,
    board_prefixes: &(String, String),
    report: &mut ResolveReport,
) -> Result<(), KanbusError> {
    let mut arguments: Vec<&str> = MERGE_IDENTITY_FLAGS.to_vec();
    arguments.extend(["merge", "--no-edit", tracking_reference]);
    let merge = run_git(root, &arguments)?;
    if merge.success {
        return Ok(());
    }
    let conflicted = conflicted_paths(root)?;
    let outside_board: Vec<String> = conflicted
        .iter()
        .filter(|path| !path.starts_with(&board_prefixes.0))
        .cloned()
        .collect();
    if conflicted.is_empty() || !outside_board.is_empty() {
        let _ = run_git(root, &["merge", "--abort"]);
        let detail = if outside_board.is_empty() {
            merge.stderr
        } else {
            format!("conflicts outside the board: {}", outside_board.join(", "))
        };
        return Err(KanbusError::IssueOperation(format!(
            "Sync could not merge {tracking_reference}: {detail}. Nothing was changed."
        )));
    }
    let resolved = resolve_conflicted_issue_files(root, &[])?;
    report
        .resolved_identifiers
        .extend(resolved.resolved_identifiers);
    report
        .conflicts_by_identifier
        .extend(resolved.conflicts_by_identifier);
    let mut commit_arguments: Vec<&str> = MERGE_IDENTITY_FLAGS.to_vec();
    commit_arguments.extend(["commit", "--no-edit"]);
    run_git_checked(root, &commit_arguments)?;
    Ok(())
}

/// Describe missing parents, missing dependency targets and blocked-by cycles in a board.
///
/// # Arguments
/// * `issues_directory` - Directory of issue JSON files.
pub fn board_integrity_warnings(issues_directory: &Path) -> Vec<String> {
    let mut records: Vec<Value> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(issues_directory) {
        for entry in entries.filter_map(Result::ok) {
            if let Ok(text) = std::fs::read_to_string(entry.path()) {
                if let Ok(record) = serde_json::from_str::<Value>(&text) {
                    records.push(record);
                }
            }
        }
    }
    let known: BTreeSet<String> = records
        .iter()
        .filter_map(|record| record.get("id").and_then(Value::as_str).map(str::to_string))
        .collect();
    let mut warnings = Vec::new();
    for record in &records {
        let identifier = record.get("id").and_then(Value::as_str).unwrap_or_default();
        if let Some(parent) = record.get("parent").and_then(Value::as_str) {
            if !known.contains(parent) {
                warnings.push(format!(
                    "{identifier} has a parent that does not exist: {parent}"
                ));
            }
        }
        for dependency in record
            .get("dependencies")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(target) = dependency.get("target").and_then(Value::as_str) {
                if !known.contains(target) {
                    warnings.push(format!(
                        "{identifier} depends on an issue that does not exist: {target}"
                    ));
                }
            }
        }
    }
    warnings.extend(blocked_by_cycle_warnings(&records));
    warnings.sort();
    warnings
}

fn blocked_by_cycle_warnings(records: &[Value]) -> Vec<String> {
    use std::collections::BTreeMap;
    let mut blockers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for record in records {
        let identifier = record.get("id").and_then(Value::as_str).unwrap_or_default();
        for dependency in record
            .get("dependencies")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if dependency.get("type").and_then(Value::as_str) == Some("blocked-by") {
                if let Some(target) = dependency.get("target").and_then(Value::as_str) {
                    blockers
                        .entry(identifier.to_string())
                        .or_default()
                        .push(target.to_string());
                }
            }
        }
    }
    let mut warnings = Vec::new();
    for start in blockers.keys() {
        let mut stack: Vec<String> = blockers.get(start).cloned().unwrap_or_default();
        let mut visited: BTreeSet<String> = BTreeSet::new();
        while let Some(current) = stack.pop() {
            if &current == start {
                warnings.push(format!("{start} is part of a blocked-by cycle"));
                break;
            }
            if visited.insert(current.clone()) {
                stack.extend(blockers.get(&current).cloned().unwrap_or_default());
            }
        }
    }
    warnings
}

fn push_current_branch(
    root: &Path,
    upstream: &UpstreamTracking,
) -> Result<PushOutcome, KanbusError> {
    let target = format!("HEAD:{}", upstream.remote_branch);
    let push = run_git(root, &["push", &upstream.remote, &target])?;
    if push.success {
        return Ok(PushOutcome::Pushed);
    }
    if PROTECTED_BRANCH_MARKERS
        .iter()
        .any(|marker| push.stderr.contains(marker))
    {
        return Ok(PushOutcome::NeedsPullRequest);
    }
    if push.stderr.contains("rejected") || push.stderr.contains("fetch first") {
        return Ok(PushOutcome::RemoteMoved);
    }
    Err(KanbusError::IssueOperation(format!(
        "git push failed: {}",
        push.stderr
    )))
}

enum PushOutcome {
    Pushed,
    NeedsPullRequest,
    RemoteMoved,
}

/// Merge the upstream board into the current branch and push the result.
///
/// # Arguments
/// * `root` - Repository root.
/// * `options` - Dry run and push settings.
///
/// # Returns
/// The text to print.
///
/// # Errors
/// Returns `KanbusError` when files outside the board are modified, git fails, or the merge cannot be completed.
pub fn sync_board(root: &Path, options: SyncOptions) -> Result<String, KanbusError> {
    let top_level = repository_root(root)?;
    let board_prefixes = relative_board_prefixes(&top_level)?;
    if merge_in_progress(&top_level)? {
        return Err(KanbusError::IssueOperation(
            "A merge is in progress. Run kbs resolve, finish the merge, then sync again."
                .to_string(),
        ));
    }
    let outside_board = tracked_changes_outside_board(&top_level, &board_prefixes)?;
    if !outside_board.is_empty() {
        return Err(KanbusError::IssueOperation(format!(
            "Cannot sync with uncommitted changes outside the board: {}. Commit or stash them first.",
            outside_board.join(", ")
        )));
    }
    let mut lines: Vec<String> = Vec::new();
    let mut changed = false;
    if !options.dry_run && commit_project_issues(&top_level)?.committed {
        lines.push("Committed local board changes".to_string());
        changed = true;
    }
    let upstream = match find_upstream(&top_level)? {
        Some(upstream) => upstream,
        None => {
            lines.push(
                "No upstream is configured for this branch; nothing to sync with".to_string(),
            );
            return Ok(lines.join("\n"));
        }
    };
    run_git_checked(&top_level, &["fetch", &upstream.remote])?;
    let (ahead, behind) = ahead_and_behind(&top_level, &upstream.tracking_reference)?;
    if options.dry_run {
        if behind == 0 {
            lines.push("Already up to date".to_string());
        } else {
            let identifiers = issue_identifiers_changed_upstream(
                &top_level,
                &upstream.tracking_reference,
                &board_prefixes.0,
            )?;
            lines.push(format!(
                "Would merge {} from {}",
                plural(behind, "commit"),
                upstream.tracking_reference
            ));
            for identifier in identifiers {
                lines.push(format!("  {identifier}"));
            }
        }
        if ahead > 0 {
            lines.push(format!("Would push {}", plural(ahead, "commit")));
        }
        return Ok(lines.join("\n"));
    }
    let mut report = ResolveReport::default();
    let mut needs_pull_request = false;
    for attempt in 0..MAXIMUM_PUSH_ATTEMPTS {
        let (ahead, behind) = ahead_and_behind(&top_level, &upstream.tracking_reference)?;
        if behind > 0 {
            merge_upstream(
                &top_level,
                &upstream.tracking_reference,
                &board_prefixes,
                &mut report,
            )?;
            lines.push(format!(
                "Merged {} from {}",
                plural(behind, "commit"),
                upstream.tracking_reference
            ));
            changed = true;
        }
        let (ahead_after_merge, _) = ahead_and_behind(&top_level, &upstream.tracking_reference)?;
        if options.skip_push || (ahead == 0 && ahead_after_merge == 0) {
            break;
        }
        match push_current_branch(&top_level, &upstream)? {
            PushOutcome::Pushed => {
                lines.push(format!("Pushed to {}", upstream.tracking_reference));
                changed = true;
                break;
            }
            PushOutcome::NeedsPullRequest => {
                needs_pull_request = true;
                break;
            }
            PushOutcome::RemoteMoved => {
                if attempt + 1 == MAXIMUM_PUSH_ATTEMPTS {
                    return Err(KanbusError::IssueOperation(
                        "The remote kept changing during sync; run kbs sync again".to_string(),
                    ));
                }
                run_git_checked(&top_level, &["fetch", &upstream.remote])?;
            }
        }
    }
    if needs_pull_request {
        lines.push(format!(
            "Merged locally. {} does not accept direct pushes; open a pull request to share the board changes",
            upstream.tracking_reference
        ));
    }
    if !report.resolved_identifiers.is_empty() {
        lines.push(format_resolve_report(&report));
    }
    let issues_directory = top_level.join(board_prefixes.0.trim_end_matches('/'));
    for warning in board_integrity_warnings(&issues_directory) {
        lines.push(format!("Warning: {warning}"));
    }
    if !changed && report.resolved_identifiers.is_empty() {
        lines.insert(0, "Already up to date".to_string());
    }
    Ok(lines.join("\n"))
}
