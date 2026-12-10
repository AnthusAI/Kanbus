//! Per-clone trust for hooks that a repository defines.
//!
//! Hooks run arbitrary commands, so a freshly cloned repository must not
//! execute them until the user approves the exact hook configuration. Approval
//! is recorded outside the repository, keyed by repository path and a
//! fingerprint of the configuration, so a changed hook needs approval again.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::config_loader::user_home_directory;
use crate::error::KanbusError;
use crate::models::HooksConfiguration;

pub const TRUST_STORE_PATH_ENVIRONMENT_VARIABLE: &str = "KANBUS_HOOK_TRUST_FILE";
pub const TRUST_ALL_ENVIRONMENT_VARIABLE: &str = "KANBUS_TRUST_HOOKS";

pub fn trust_store_path() -> PathBuf {
    if let Ok(explicit_path) = std::env::var(TRUST_STORE_PATH_ENVIRONMENT_VARIABLE) {
        if !explicit_path.trim().is_empty() {
            return PathBuf::from(explicit_path);
        }
    }
    user_home_directory()
        .join(".kanbus")
        .join("trusted-hooks.json")
}

pub fn hooks_trusted_by_environment() -> bool {
    let raw_value = std::env::var(TRUST_ALL_ENVIRONMENT_VARIABLE)
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    matches!(raw_value.as_str(), "1" | "true" | "yes" | "on")
}

pub fn hook_configuration_fingerprint(configuration: &HooksConfiguration) -> String {
    let mut fingerprint_lines: Vec<String> = Vec::new();
    for (phase_name, hooks_by_event) in [
        ("before", &configuration.before),
        ("after", &configuration.after),
    ] {
        for (event_name, hooks) in hooks_by_event {
            for hook in hooks {
                let command_json = serde_json::to_string(&hook.command).unwrap_or_default();
                let environment_json = serde_json::to_string(&hook.env).unwrap_or_default();
                fingerprint_lines.push(format!(
                    "{phase_name}\t{event_name}\t{}\t{command_json}\t{}\t{environment_json}",
                    hook.id,
                    hook.cwd.clone().unwrap_or_default()
                ));
            }
        }
    }
    let digest = Sha256::digest(fingerprint_lines.join("\n").as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn repository_key(repository_root: &Path) -> String {
    fs::canonicalize(repository_root)
        .unwrap_or_else(|_| repository_root.to_path_buf())
        .display()
        .to_string()
}

fn read_trust_store() -> BTreeMap<String, String> {
    fs::read_to_string(trust_store_path())
        .ok()
        .and_then(|contents| serde_json::from_str(&contents).ok())
        .unwrap_or_default()
}

fn write_trust_store(store: &BTreeMap<String, String>) -> Result<(), KanbusError> {
    let path = trust_store_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| KanbusError::Io(error.to_string()))?;
    }
    let contents =
        serde_json::to_string_pretty(store).map_err(|error| KanbusError::Io(error.to_string()))?;
    fs::write(&path, contents).map_err(|error| KanbusError::Io(error.to_string()))
}

pub fn hooks_are_trusted(repository_root: &Path, configuration: &HooksConfiguration) -> bool {
    if hooks_trusted_by_environment() {
        return true;
    }
    read_trust_store().get(&repository_key(repository_root))
        == Some(&hook_configuration_fingerprint(configuration))
}

pub fn trust_repository_hooks(
    repository_root: &Path,
    configuration: &HooksConfiguration,
) -> Result<(), KanbusError> {
    let mut store = read_trust_store();
    store.insert(
        repository_key(repository_root),
        hook_configuration_fingerprint(configuration),
    );
    write_trust_store(&store)
}

pub fn untrust_repository_hooks(repository_root: &Path) -> Result<bool, KanbusError> {
    let mut store = read_trust_store();
    let removed = store.remove(&repository_key(repository_root)).is_some();
    if removed {
        write_trust_store(&store)?;
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::HookDefinition;

    const FINGERPRINT_SHARED_WITH_PYTHON_IMPLEMENTATION: &str =
        "3ea7184572c15fbdbbf7f2b50bd99d9c6ce57f8859a8c5fdb45c7be76766f55d";

    fn build_configuration(command_word: &str) -> HooksConfiguration {
        let mut configuration: HooksConfiguration =
            serde_yaml::from_str("{}").expect("empty hooks configuration");
        configuration.after.insert(
            "issue.create".to_string(),
            vec![HookDefinition {
                id: "after-create".to_string(),
                command: vec!["./record.sh".to_string(), command_word.to_string()],
                blocking: None,
                timeout_ms: None,
                cwd: None,
                env: BTreeMap::from([
                    ("HOOK_LOG_PATH".to_string(), "./hook.log".to_string()),
                    ("A".to_string(), "é".to_string()),
                ]),
            }],
        );
        configuration
    }

    #[test]
    fn fingerprint_matches_the_python_implementation() {
        assert_eq!(
            hook_configuration_fingerprint(&build_configuration("record")),
            FINGERPRINT_SHARED_WITH_PYTHON_IMPLEMENTATION
        );
    }

    #[test]
    fn trust_round_trip_and_invalidation() {
        let directory = tempfile::tempdir().expect("tempdir");
        std::env::set_var(
            TRUST_STORE_PATH_ENVIRONMENT_VARIABLE,
            directory.path().join("trust.json"),
        );
        let repository = directory.path().join("repo");
        fs::create_dir_all(&repository).expect("repository");
        assert!(!hooks_are_trusted(
            &repository,
            &build_configuration("record")
        ));
        trust_repository_hooks(&repository, &build_configuration("record")).expect("trust");
        assert!(hooks_are_trusted(
            &repository,
            &build_configuration("record")
        ));
        assert!(!hooks_are_trusted(
            &repository,
            &build_configuration("other")
        ));
        assert!(untrust_repository_hooks(&repository).expect("untrust"));
        assert!(!untrust_repository_hooks(&repository).expect("untrust again"));
        assert!(!hooks_are_trusted(
            &repository,
            &build_configuration("record")
        ));
        std::env::remove_var(TRUST_STORE_PATH_ENVIRONMENT_VARIABLE);
    }
}
