use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use cucumber::{given, then, when};
use serde_json::Value;
use tempfile::TempDir;

use kanbus::board_merge::merge_issue_texts;

use crate::step_definitions::command_steps::run_cli_command;
use crate::step_definitions::initialization_steps::KanbusWorld;

fn run_git_in(directory: &Path, arguments: &[&str]) -> std::process::Output {
    Command::new("git")
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("run git")
}

fn require_git_success(directory: &Path, arguments: &[&str]) {
    let output = run_git_in(directory, arguments);
    assert!(
        output.status.success(),
        "git {} failed: {}",
        arguments.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn clone_directory(world: &KanbusWorld, name: &str) -> PathBuf {
    world.temp_dir.as_ref().expect("temp dir").path().join(name)
}

#[given(expr = "a shared board remote with clones {string} and {string}")]
fn given_shared_board_remote(world: &mut KanbusWorld, first_name: String, second_name: String) {
    std::env::set_var("KANBUS_DAEMON", "0");
    let temp_dir = TempDir::new().expect("tempdir");
    let remote_path = temp_dir.path().join("remote.git");
    let first_path = temp_dir.path().join(&first_name);
    let second_path = temp_dir.path().join(&second_name);
    fs::create_dir_all(&remote_path).expect("remote dir");
    fs::create_dir_all(&first_path).expect("first dir");
    require_git_success(&remote_path, &["init", "--bare", "-b", "main"]);
    require_git_success(&first_path, &["init", "-b", "main"]);
    require_git_success(&first_path, &["config", "user.email", "team@example.com"]);
    require_git_success(&first_path, &["config", "user.name", "Team"]);
    world.working_directory = Some(first_path.clone());
    world.temp_dir = Some(temp_dir);
    run_cli_command(world, "kanbus init");
    assert_eq!(world.exit_code, Some(0));
    fs::write(first_path.join("README.md"), "shared repository\n").expect("write readme");
    require_git_success(&first_path, &["add", "-A"]);
    require_git_success(&first_path, &["commit", "-m", "Initial commit"]);
    let remote_text = remote_path.to_string_lossy().to_string();
    require_git_success(&first_path, &["remote", "add", "origin", &remote_text]);
    require_git_success(&first_path, &["push", "-u", "origin", "main"]);
    let parent = first_path.parent().expect("parent").to_path_buf();
    require_git_success(&parent, &["clone", &remote_text, &second_name]);
    require_git_success(&second_path, &["config", "user.email", "team@example.com"]);
    require_git_success(&second_path, &["config", "user.name", "Team"]);
}

#[given(expr = "I switch to clone {string}")]
#[when(expr = "I switch to clone {string}")]
fn switch_to_clone(world: &mut KanbusWorld, name: String) {
    world.working_directory = Some(clone_directory(world, &name));
}

#[given(expr = "the tracked file {string} has uncommitted changes")]
fn given_tracked_file_modified(world: &mut KanbusWorld, relative_path: String) {
    let directory = world.working_directory.clone().expect("working directory");
    fs::write(
        directory.join(relative_path),
        "local edit not yet committed\n",
    )
    .expect("write file");
}

fn run_git_command(world: &mut KanbusWorld, arguments: &str) {
    let directory = world.working_directory.clone().expect("working directory");
    let parts = shell_words::split(arguments).expect("parse git arguments");
    let argument_refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    let output = run_git_in(&directory, &argument_refs);
    world.exit_code = Some(output.status.code().unwrap_or(1));
    world.stdout = Some(String::from_utf8_lossy(&output.stdout).to_string());
    world.stderr = Some(String::from_utf8_lossy(&output.stderr).to_string());
}

#[given(expr = "I run git {string}")]
fn given_run_git(world: &mut KanbusWorld, arguments: String) {
    run_git_command(world, &arguments);
}

#[when(expr = "I run git {string}")]
fn when_run_git(world: &mut KanbusWorld, arguments: String) {
    run_git_command(world, &arguments);
}

fn fixture_directory(case_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("testdata")
        .join("board-merge")
        .join(case_name)
}

fn read_fixture_text(case_name: &str, file_name: &str) -> String {
    fs::read_to_string(fixture_directory(case_name).join(file_name)).expect("read fixture file")
}

fn fixture_events(case_name: &str) -> Vec<Value> {
    let parsed: Value =
        serde_json::from_str(&read_fixture_text(case_name, "events.json")).expect("events json");
    parsed.as_array().cloned().unwrap_or_default()
}

#[when(expr = "I merge the board fixture {string}")]
fn when_merge_board_fixture(world: &mut KanbusWorld, case_name: String) {
    world.board_merge_fixture_case = Some(case_name);
}

#[then("the merged issue should match the fixture expectation")]
fn then_merged_issue_matches(world: &mut KanbusWorld) {
    let case_name = world
        .board_merge_fixture_case
        .clone()
        .expect("fixture case");
    let base = read_fixture_text(&case_name, "base.json");
    let ours = read_fixture_text(&case_name, "ours.json");
    let theirs = read_fixture_text(&case_name, "theirs.json");
    let expected = read_fixture_text(&case_name, "expected.json");
    let events = fixture_events(&case_name);
    let (forward, _) = merge_issue_texts(Some(&base), &ours, &theirs, &events).expect("merge");
    let (reverse, _) = merge_issue_texts(Some(&base), &theirs, &ours, &events).expect("merge");
    assert_eq!(forward, expected, "ours then theirs");
    assert_eq!(reverse, expected, "theirs then ours");
}

#[then("the merge conflicts should match the fixture expectation")]
fn then_merge_conflicts_match(world: &mut KanbusWorld) {
    let case_name = world
        .board_merge_fixture_case
        .clone()
        .expect("fixture case");
    let base = read_fixture_text(&case_name, "base.json");
    let ours = read_fixture_text(&case_name, "ours.json");
    let theirs = read_fixture_text(&case_name, "theirs.json");
    let expected_conflicts: Vec<String> =
        serde_json::from_str(&read_fixture_text(&case_name, "conflicts.json")).expect("conflicts");
    let events = fixture_events(&case_name);
    let (_, forward) = merge_issue_texts(Some(&base), &ours, &theirs, &events).expect("merge");
    let (_, reverse) = merge_issue_texts(Some(&base), &theirs, &ours, &events).expect("merge");
    assert_eq!(forward, expected_conflicts);
    assert_eq!(reverse, expected_conflicts);
}

#[given(expr = "the file {string} contains {string}")]
fn given_file_contains(world: &mut KanbusWorld, relative_path: String, text: String) {
    let directory = world.working_directory.clone().expect("working directory");
    fs::write(directory.join(relative_path), format!("{text}\n")).expect("write file");
}

fn install_remote_push_hook(world: &KanbusWorld, message: &str) {
    use std::os::unix::fs::PermissionsExt;
    let hook_path = world
        .temp_dir
        .as_ref()
        .expect("temp dir")
        .path()
        .join("remote.git")
        .join("hooks")
        .join("pre-receive");
    fs::write(
        &hook_path,
        format!("#!/bin/sh\necho '{message}' >&2\nexit 1\n"),
    )
    .expect("write hook");
    fs::set_permissions(&hook_path, fs::Permissions::from_mode(0o755)).expect("chmod hook");
}

#[given("the remote refuses direct pushes as a protected branch")]
fn given_remote_protects_branch(world: &mut KanbusWorld) {
    install_remote_push_hook(world, "GH006: Protected branch update failed");
}

#[given("the remote rejects every push as out of date")]
fn given_remote_rejects_pushes_as_stale(world: &mut KanbusWorld) {
    install_remote_push_hook(world, "remote rejected: fetch first");
}
