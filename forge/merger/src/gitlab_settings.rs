//! The GitLab project settings a landing depends on (forge decision 0021,
//! amendment of 2026-12-23), written here in code and put back by the gate.
//!
//! GitLab refuses a push whose Git LFS pointers name objects its own LFS
//! store lacks, and ours live in our own store. It skips that check only
//! for a project with Git LFS turned off (its `Checks::LfsIntegrity` asks
//! `lfs_enabled?` first), so the project keeps LFS off.
//!
//! The gate does it, not `infra`, because it already holds GitLab's only
//! Maintainer token; an OpenTofu `gitlab_project` would need two more
//! hand-made ones and would put the project's runner token in state
//! (IAC-002). [`crate::gitlab_settings_glue`] reads the project once an hour,
//! and again before it lands a change with LFS files, so GitHub's main
//! never takes a commit GitLab would refuse.

use serde_json::{Map, Value};

/// Each setting as GitLab's project API names it, with the value it keeps.
pub const KEPT: &[(&str, bool)] = &[("lfs_enabled", false)];

/// How often, in minutes, the gate reads the settings.
pub const EVERY_MINUTES: u64 = 60;

/// Whether the 2-minute cron's run at `minute` (since the epoch) reads the
/// settings: two minutes past the hour, never with the reviewer's sweep.
#[must_use]
pub fn due(minute: u64) -> bool {
    minute % EVERY_MINUTES == 2
}

/// The settings to write so that `project` (GitLab's answer) has every
/// [`KEPT`] value: `None` when it already does.
///
/// # Errors
///
/// A setting GitLab's answer doesn't have, so nothing is known about it.
pub fn to_write(project: &Value) -> Result<Option<Value>, String> {
    let mut body = Map::new();
    for (name, want) in KEPT {
        let is = project
            .get(name)
            .and_then(Value::as_bool)
            .ok_or_else(|| format!("GitLab's project has no {name} setting"))?;
        if is != *want {
            body.insert((*name).into(), Value::Bool(*want));
        }
    }
    Ok((!body.is_empty()).then_some(Value::Object(body)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn writes_only_what_differs() {
        let on = json!({ "id": 1, "lfs_enabled": true, "visibility": "private" });
        assert_eq!(to_write(&on), Ok(Some(json!({ "lfs_enabled": false }))));
        let off = json!({ "id": 1, "lfs_enabled": false });
        assert_eq!(to_write(&off), Ok(None));
    }

    #[test]
    fn an_answer_without_the_setting_is_an_error_not_a_write() {
        for bad in [
            json!({ "id": 1 }),
            json!({ "lfs_enabled": null }),
            json!([]),
        ] {
            let why = to_write(&bad).unwrap_err();
            assert!(why.contains("lfs_enabled"), "{why}");
        }
    }

    #[test]
    fn reads_once_an_hour_in_a_run_without_the_sweep() {
        let runs: Vec<u64> = (0..180).step_by(2).filter(|m| due(*m)).collect();
        assert_eq!(runs, [2, 62, 122]);
        assert!(runs.iter().all(|m| !crate::sweep::due(*m)));
    }
}
