//! GitLab's side of the gate: the API paths it reads and writes, and
//! parsing what comes back. No I/O here, so it tests natively.

use serde_json::Value;

use crate::policy::{Event, parse_time};

pub const APPROVED_NOTE: &str = "approved this merge request";
pub const UNAPPROVED_NOTE: &str = "unapproved this merge request";

/// The status name every host must require (decision 0001, point 2).
pub const STATUS_NAME: &str = "jimhillr/gate";
/// The CI job that checks approvals itself and fails closed.
pub const GATE_JOB: &str = "jimhillr-gate";

/// URL-encode a project path such as `jim.hill.r/forge-sandbox`.
pub fn enc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub fn project(api: &str, project: &str) -> String {
    format!("{api}/projects/{}", enc(project))
}

pub fn open_mrs(api: &str, p: &str) -> String {
    format!(
        "{}/merge_requests?state=opened&target_branch=main&per_page=50",
        project(api, p)
    )
}

pub fn mr(api: &str, p: &str, iid: u64) -> String {
    format!("{}/merge_requests/{iid}", project(api, p))
}

pub fn mrs_for_commit(api: &str, p: &str, sha: &str) -> String {
    format!(
        "{}/repository/commits/{sha}/merge_requests",
        project(api, p)
    )
}

pub fn notes(api: &str, p: &str, iid: u64) -> String {
    format!(
        "{}/notes?per_page=100&sort=desc&order_by=created_at",
        mr(api, p, iid)
    )
}

pub fn versions(api: &str, p: &str, iid: u64) -> String {
    format!("{}/versions", mr(api, p, iid))
}

pub fn diffs(api: &str, p: &str, iid: u64) -> String {
    format!("{}/diffs?per_page=100", mr(api, p, iid))
}

pub fn status(api: &str, p: &str, sha: &str) -> String {
    format!("{}/statuses/{sha}", project(api, p))
}

pub fn pipeline_jobs(api: &str, p: &str, pipeline: u64) -> String {
    format!("{}/pipelines/{pipeline}/jobs?per_page=100", project(api, p))
}

pub fn retry_job(api: &str, p: &str, job: u64) -> String {
    format!("{}/jobs/{job}/retry", project(api, p))
}

/// An open merge request into main.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenMr {
    pub iid: u64,
    pub sha: String,
    pub pipeline: Option<u64>,
}

pub fn parse_mr(v: &Value) -> Option<OpenMr> {
    Some(OpenMr {
        iid: v.get("iid")?.as_u64()?,
        sha: v.get("sha")?.as_str()?.to_string(),
        pipeline: v
            .get("head_pipeline")
            .and_then(|p| p.get("id"))
            .and_then(Value::as_u64),
    })
}

/// The open MR into main whose head is `sha`, from
/// `GET /repository/commits/:sha/merge_requests`.
pub fn mr_for_head(list: &Value, sha: &str) -> Option<u64> {
    list.as_array()?
        .iter()
        .filter(|m| m.get("state").and_then(Value::as_str) == Some("opened"))
        .filter(|m| m.get("target_branch").and_then(Value::as_str) == Some("main"))
        .filter(|m| m.get("sha").and_then(Value::as_str) == Some(sha))
        .find_map(|m| m.get("iid").and_then(Value::as_u64))
}

/// Approve and unapprove events, from the system notes GitLab writes.
pub fn events(notes: &Value) -> Vec<Event> {
    let Some(list) = notes.as_array() else {
        return vec![];
    };
    list.iter()
        .filter(|n| n.get("system").and_then(Value::as_bool) == Some(true))
        .filter_map(|n| {
            let body = n.get("body")?.as_str()?;
            let approve = match body {
                APPROVED_NOTE => true,
                UNAPPROVED_NOTE => false,
                _ => return None,
            };
            Some(Event {
                login: n.get("author")?.get("username")?.as_str()?.to_string(),
                approve,
                at: parse_time(n.get("created_at")?.as_str()?)?,
            })
        })
        .collect()
}

/// When `sha` became the MR's head: the latest diff version with that head.
/// Taking the latest is the strict choice when a branch returns to an old
/// commit.
pub fn head_at(versions: &Value, sha: &str) -> Option<i64> {
    versions
        .as_array()?
        .iter()
        .filter(|v| v.get("head_commit_sha").and_then(Value::as_str) == Some(sha))
        .filter_map(|v| parse_time(v.get("created_at")?.as_str()?))
        .max()
}

/// Every path an MR touches, old and new names both.
pub fn paths(diffs: &Value) -> Vec<String> {
    let mut out: Vec<String> = diffs
        .as_array()
        .map(|a| {
            a.iter()
                .flat_map(|d| {
                    ["old_path", "new_path"]
                        .into_iter()
                        .filter_map(|k| d.get(k).and_then(Value::as_str).map(str::to_string))
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out.dedup();
    out
}

/// The gate job in a pipeline, if it finished without passing.
pub fn failed_gate_job(jobs: &Value) -> Option<u64> {
    jobs.as_array()?
        .iter()
        .filter(|j| j.get("name").and_then(Value::as_str) == Some(GATE_JOB))
        .filter(|j| {
            matches!(
                j.get("status").and_then(Value::as_str),
                Some("failed" | "canceled")
            )
        })
        .find_map(|j| j.get("id").and_then(Value::as_u64))
}

/// The body of `POST /statuses/:sha`.
pub fn status_body(approved: bool, reason: &str) -> Value {
    serde_json::json!({
        "state": if approved { "success" } else { "failed" },
        "name": STATUS_NAME,
        "description": reason.chars().take(140).collect::<String>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn encodes_project_paths() {
        assert_eq!(
            enc("jim.hill.r/forge-sandbox"),
            "jim.hill.r%2Fforge-sandbox"
        );
    }

    #[test]
    fn reads_approval_notes() {
        let notes = json!([
            {"system": true, "body": "unapproved this merge request", "author": {"username": "jim.hill.r"}, "created_at": "2026-11-28T17:30:00.000Z"},
            {"system": true, "body": "approved this merge request", "author": {"username": "jim.hill.r"}, "created_at": "2026-11-28T17:20:00.000Z"},
            {"system": false, "body": "approved this merge request", "author": {"username": "faker"}, "created_at": "2026-11-28T17:40:00.000Z"},
            {"system": true, "body": "added 1 commit", "author": {"username": "bot"}, "created_at": "2026-11-28T17:10:00.000Z"}
        ]);
        let e = events(&notes);
        assert_eq!(
            e.len(),
            2,
            "a comment that only says the words is not an approval"
        );
        assert!(!e[0].approve);
        assert!(e[1].approve);
    }

    #[test]
    fn finds_the_head_time_and_the_mr() {
        let versions = json!([
            {"head_commit_sha": "b", "created_at": "2026-11-28T17:30:00Z"},
            {"head_commit_sha": "a", "created_at": "2026-11-28T17:20:00Z"},
            {"head_commit_sha": "a", "created_at": "2026-11-28T17:10:00Z"}
        ]);
        assert_eq!(head_at(&versions, "a"), parse_time("2026-11-28T17:20:00Z"));
        assert_eq!(head_at(&versions, "c"), None);
        let mrs = json!([
            {"iid": 3, "state": "closed", "target_branch": "main", "sha": "a"},
            {"iid": 4, "state": "opened", "target_branch": "other", "sha": "a"},
            {"iid": 5, "state": "opened", "target_branch": "main", "sha": "a"}
        ]);
        assert_eq!(mr_for_head(&mrs, "a"), Some(5));
        assert_eq!(mr_for_head(&mrs, "b"), None);
    }

    #[test]
    fn lists_paths_and_the_failed_gate_job() {
        let d = json!([{"old_path": "a.md", "new_path": "b.md"}, {"old_path": "infra/x", "new_path": "infra/x"}]);
        assert_eq!(paths(&d), vec!["a.md", "b.md", "infra/x"]);
        let jobs = json!([{"id": 1, "name": "ci", "status": "failed"}, {"id": 2, "name": "jimhillr-gate", "status": "failed"}]);
        assert_eq!(failed_gate_job(&jobs), Some(2));
        let jobs = json!([{"id": 2, "name": "jimhillr-gate", "status": "success"}]);
        assert_eq!(failed_gate_job(&jobs), None);
    }
}
