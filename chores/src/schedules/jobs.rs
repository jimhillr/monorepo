//! `job-engine` schedule reader (`operate/docs/decisions/0003-job-engine.md`).
//!
//! Reads every `<project>/jobs/<name>.toml` in the repository and emits one
//! [`Entry`] per job with `kind = "job-engine"`. Validates required fields
//! (`SCH-005`): `name` (matches file stem), 5-field `schedule`, `timezone`,
//! `command`, `timeout_seconds > 0`, `credentials` (names only, never values),
//! `record`, `notify`, and `state` (`live` or `off`).

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use super::Entry;

/// One `<project>/jobs/<name>.toml` job definition.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JobFile {
    pub name: String,
    pub schedule: String,
    pub timezone: String,
    pub command: String,
    pub timeout_seconds: u64,
    #[serde(default)]
    pub credentials: Vec<String>,
    pub record: String,
    pub notify: String,
    #[serde(default = "default_state")]
    pub state: String,
    #[serde(default, skip_serializing)]
    #[allow(dead_code)]
    pub description: Option<String>,
}

fn default_state() -> String {
    "live".to_string()
}

/// Parses and validates a single job TOML file against `SCH-005`.
pub fn parse_job(stem: &str, text: &str) -> std::result::Result<JobFile, String> {
    let job: JobFile = toml::from_str(text).map_err(|e| format!("invalid TOML: {e}"))?;
    if job.name.trim().is_empty() {
        return Err("`name` must not be empty".to_string());
    }
    if job.name != stem {
        return Err(format!(
            "`name` `{}` must match filename `{stem}.toml`",
            job.name
        ));
    }
    if job.schedule.split_whitespace().count() != 5 {
        return Err(format!(
            "`schedule` `{}` must be a 5-field cron expression",
            job.schedule
        ));
    }
    if job.timezone.trim().is_empty() {
        return Err("`timezone` must not be empty".to_string());
    }
    if job.command.trim().is_empty() {
        return Err("`command` must not be empty".to_string());
    }
    if job.timeout_seconds == 0 {
        return Err("`timeout_seconds` must be greater than 0".to_string());
    }
    for cred in &job.credentials {
        if cred.trim().is_empty() || cred.contains('=') || cred.contains(' ') {
            return Err(format!(
                "credential `{cred}` must be a secrets credential name, never a secret value"
            ));
        }
    }
    if job.record.trim().is_empty() {
        return Err("`record` must not be empty".to_string());
    }
    if job.notify.trim().is_empty() {
        return Err("`notify` must not be empty".to_string());
    }
    if !matches!(job.state.as_str(), "live" | "off") {
        return Err(format!("`state` `{}` must be `live` or `off`", job.state));
    }
    Ok(job)
}

/// One validated `<project>/jobs/<name>.toml` file with its project and repo-relative path.
#[derive(Debug, Clone)]
pub struct LoadedJob {
    pub project: String,
    pub source: String,
    pub job: JobFile,
}

/// Loads every valid `<project>/jobs/*.toml` under `root`, returning
/// `(jobs, problems)`.
pub fn load_jobs(root: &Path) -> Result<(Vec<LoadedJob>, Vec<String>)> {
    let mut out = Vec::new();
    let mut problems = Vec::new();
    let mut dirs = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let jobs_dir = entry.path().join("jobs");
        if jobs_dir.is_dir() {
            dirs.push((name.to_string(), jobs_dir));
        }
    }
    dirs.sort_by(|a, b| a.0.cmp(&b.0));

    for (project, jobs_dir) in dirs {
        let mut files = Vec::new();
        for entry in fs::read_dir(&jobs_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() && path.extension().is_some_and(|e| e == "toml") {
                files.push(path);
            }
        }
        files.sort();
        for path in files {
            let rel = format!(
                "{project}/jobs/{}",
                path.file_name().and_then(|n| n.to_str()).unwrap_or("")
            );
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let text = match fs::read_to_string(&path) {
                Ok(t) => t,
                Err(e) => {
                    problems.push(format!("error[SCH-005] {rel}: reading file: {e}"));
                    continue;
                }
            };
            match parse_job(stem, &text) {
                Ok(job) => out.push(LoadedJob {
                    project: project.clone(),
                    source: rel,
                    job,
                }),
                Err(e) => problems.push(format!("error[SCH-005] {rel}: {e}")),
            }
        }
    }
    Ok((out, problems))
}

/// Scans every `<project>/jobs/*.toml` under `root` and returns
/// `(entries, problems)`.
pub fn entries(root: &Path) -> Result<(Vec<Entry>, Vec<String>)> {
    let (loaded, problems) = load_jobs(root)?;
    let out = loaded
        .into_iter()
        .map(|l| Entry {
            kind: "job-engine".to_string(),
            name: format!("{}/{}", l.project, l.job.name),
            schedule: l.job.schedule,
            timezone: l.job.timezone,
            state: l.job.state,
            source: l.source,
        })
        .collect();
    Ok((out, problems))
}

/// Serializes every `<project>/jobs/*.toml` under `root` to a JSON array
/// matching `operate_job_engine::scheduler::JobDef`.
pub fn jobs_json(root: &Path) -> Result<String> {
    let (loaded, problems) = load_jobs(root)?;
    if !problems.is_empty() {
        bail!("{}", problems.join("\n"));
    }
    let defs: Vec<JobFile> = loaded.into_iter().map(|l| l.job).collect();
    Ok(serde_json::to_string_pretty(&defs)?)
}

/// POSTs all `<project>/jobs/*.toml` definitions to `<base_url>/v1/jobs/sync`.
pub fn sync_jobs(root: &Path, base_url: &str) -> Result<String> {
    let payload = jobs_json(root)?;
    let endpoint = format!("{}/v1/jobs/sync", base_url.trim_end_matches('/'));
    let mut child = Command::new("curl")
        .args([
            "-fsS",
            "--max-time",
            "20",
            "-X",
            "POST",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            &endpoint,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("spawning curl to POST {endpoint}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(payload.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        bail!(
            "sync to {endpoint} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let body = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let v: serde_json::Value = serde_json::from_str(&body)
        .with_context(|| format!("parsing sync response from {endpoint}: {body}"))?;
    if let Some(errs) = v["errors"].as_array()
        && !errs.is_empty()
    {
        bail!("job engine rejected sync: {errs:?}");
    }
    let count = v["jobs"].as_u64().unwrap_or(0);
    Ok(format!("schedules: synced {count} job(s) to {endpoint}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    const VALID: &str = r#"
name = "delete-branches"
schedule = "0 9 * * *"
timezone = "UTC"
command = "github-delete-branches"
timeout_seconds = 120
credentials = ["github:contents:write"]
record = "evals-results:jobs/delete-branches.json"
notify = "operate/watchdog"
state = "live"
description = "Delete merged branches"
"#;

    #[test]
    fn parses_valid_job_file() {
        let job = parse_job("delete-branches", VALID).expect("valid job");
        assert_eq!(job.name, "delete-branches");
        assert_eq!(job.timeout_seconds, 120);
        assert_eq!(job.credentials, vec!["github:contents:write"]);
    }

    #[test]
    fn rejects_invalid_cron_mismatched_name_and_secret_values() {
        assert!(parse_job("other", VALID).is_err());
        let bad_cron = VALID.replace("0 9 * * *", "0 9 * *");
        assert!(parse_job("delete-branches", &bad_cron).is_err());
        let bad_cred = VALID.replace("github:contents:write", "token=ghp_secret");
        assert!(parse_job("delete-branches", &bad_cred).is_err());
    }

    #[test]
    fn scans_project_jobs_directories_and_serializes_job_defs() {
        let dir = tempdir().expect("tempdir");
        fs::create_dir_all(dir.path().join("operate/jobs")).expect("mkdir");
        fs::write(dir.path().join("operate/jobs/delete-branches.toml"), VALID).expect("write");
        let (found, problems) = entries(dir.path()).expect("scan");
        assert!(problems.is_empty(), "problems: {problems:?}");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, "job-engine");
        assert_eq!(found[0].name, "operate/delete-branches");
        assert_eq!(found[0].source, "operate/jobs/delete-branches.toml");

        let json = jobs_json(dir.path()).expect("jobs_json");
        let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
        let arr = parsed.as_array().expect("array");
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["name"], "delete-branches");
        assert_eq!(arr[0]["command"], "github-delete-branches");
        assert!(
            arr[0].get("description").is_none(),
            "description is omitted from JobDef sync payload"
        );
    }
}
