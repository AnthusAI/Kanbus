//! Step definitions for issue file format compatibility scenarios.

use std::fs;
use std::path::PathBuf;

use cucumber::{given, then};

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
