//! Step definitions for issue file format compatibility scenarios.

use std::fs;
use std::path::PathBuf;

use cucumber::{given, then, when};

use crate::step_definitions::initialization_steps::KanbusWorld;

fn issue_file(world: &KanbusWorld, identifier: &str) -> PathBuf {
    world
        .working_directory
        .as_ref()
        .expect("working directory not set")
        .join("project")
        .join("issues")
        .join(format!("{identifier}.json"))
}

#[given(expr = "the issue file for {string} has an extra field {string} set to {string}")]
async fn given_issue_file_has_extra_field(
    world: &mut KanbusWorld,
    identifier: String,
    field: String,
    value: String,
) {
    let path = issue_file(world, &identifier);
    let mut record: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read issue file"))
            .expect("parse issue file");
    record[field] = serde_json::Value::String(value);
    fs::write(
        &path,
        serde_json::to_string_pretty(&record).expect("serialize"),
    )
    .expect("write issue file");
}

#[then(expr = "the issue file for {string} should still have the field {string} set to {string}")]
async fn then_issue_file_still_has_field(
    world: &mut KanbusWorld,
    identifier: String,
    field: String,
    value: String,
) {
    let record: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(issue_file(world, &identifier)).expect("read issue file"),
    )
    .expect("parse issue file");
    assert_eq!(record[&field], serde_json::Value::String(value));
}

#[when(expr = "{int} comments are added to {string} at the same time")]
async fn when_comments_added_concurrently(
    world: &mut KanbusWorld,
    count: usize,
    identifier: String,
) {
    let working_directory = world
        .working_directory
        .as_ref()
        .expect("working directory not set")
        .clone();
    let children: Vec<std::process::Child> = (0..count)
        .map(|index| {
            std::process::Command::new(env!("CARGO_BIN_EXE_kbs"))
                .args([
                    "comment",
                    &identifier,
                    &format!("Concurrent comment {index}"),
                    "--no-agent-provenance",
                ])
                .current_dir(&working_directory)
                .env("KANBUS_DAEMON", "0")
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .expect("spawn comment")
        })
        .collect();
    world.concurrent_exit_codes = children
        .into_iter()
        .map(|mut child| child.wait().expect("wait").code().unwrap_or(-1))
        .collect();
}

#[then("every concurrent command should have succeeded")]
async fn then_every_concurrent_command_succeeded(world: &mut KanbusWorld) {
    assert!(
        world.concurrent_exit_codes.iter().all(|code| *code == 0),
        "exit codes: {:?}",
        world.concurrent_exit_codes
    );
}
