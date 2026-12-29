//! `GET /runs`, `GET /runs/<id>`, `GET /runs/<id>/log` and
//! `GET /runs/<id>/plan` (`crate::plan_lines`): read-only CI
//! runs on `main` and on agents' `claude/*` branches, for sessions, which can't reach the forge's API
//! themselves (pane decision 0003). Sessions see why a check on `main` is
//! red (the run, its failed jobs and steps, and the tail of each failed
//! job's log) without asking Jim to open GitHub Actions. GitHub only for
//! now; GitLab pipelines would map to the same answers.
//!
//! Pure: the request parser, the API paths and the answer shapes, so
//! `cargo test` checks them natively. The calls are made in `glue_runs`.

use serde::Serialize;
use serde_json::Value;

use crate::github::{OWNER, REPO};

/// Runs listed when the caller doesn't say.
pub const DEFAULT_LIMIT: u32 = 20;
/// The most runs one call lists.
pub const MAX_LIMIT: u32 = 50;
/// Log lines kept from the end of each failed job when the caller doesn't say.
pub const DEFAULT_LINES: u32 = 80;
/// The most log lines kept per job.
pub const MAX_LINES: u32 = 400;
/// The most failed jobs whose logs one call reads.
pub const MAX_LOG_JOBS: usize = 3;
/// The longest log line kept, in characters; longer ones are cut.
pub const MAX_LINE_CHARS: usize = 400;
/// Lines kept after the last `##[error]` line.
pub const ERROR_AFTER: usize = 2;

/// A `/runs` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// The latest runs on `main`, newest first, optionally of one workflow
    /// and only finished ones.
    List {
        /// `main` or a `claude/*` branch.
        branch: String,
        workflow: Option<String>,
        limit: u32,
        failed_only: bool,
    },
    /// One run and its jobs, with each failed job's failed steps.
    Run(u64),
    /// The tail of each failed job's log in one run.
    Log { run: u64, lines: u32 },
    /// What each infra plan of one run changes, in names only.
    Plan(u64),
}

/// Parses a request. Only `GET`, and only runs on `main` or `claude/*`.
pub fn parse(method: &str, path: &str, query: Option<&str>) -> Result<Op, String> {
    if method != "GET" && method != "HEAD" {
        return Err("read only: use GET".into());
    }
    let pairs: Vec<(&str, &str)> = query
        .unwrap_or_default()
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| p.split_once('=').unwrap_or((p, "")))
        .collect();
    let get = |key: &str| pairs.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
    let rest = path
        .strip_prefix("/runs")
        .ok_or_else(|| "not a runs route".to_string())?;
    let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    match parts[..] {
        [] => {
            let branch = match get("branch").map(|b| b.replace("%2F", "/").replace("%2f", "/")) {
                None => "main".to_string(),
                Some(b) if b.is_empty() => "main".to_string(),
                Some(b) if is_served_branch(&b) => b,
                Some(b) => {
                    return Err(format!("only runs on main or claude/* are served, not {b}"));
                }
            };
            let workflow = match get("workflow") {
                None | Some("") => None,
                Some(w) if is_workflow_file(w) => Some(w.to_string()),
                Some(w) => return Err(format!("not a workflow file name: {w}")),
            };
            let limit = number(get("limit"), DEFAULT_LIMIT, MAX_LIMIT, "limit")?;
            let failed_only = matches!(get("failed"), Some("1" | "true"));
            Ok(Op::List {
                branch,
                workflow,
                limit,
                failed_only,
            })
        }
        [id] => Ok(Op::Run(run_id(id)?)),
        [id, "log"] => Ok(Op::Log {
            run: run_id(id)?,
            lines: number(get("lines"), DEFAULT_LINES, MAX_LINES, "lines")?,
        }),
        [id, "plan"] => Ok(Op::Plan(run_id(id)?)),
        _ => Err("use /runs, /runs/<id>, /runs/<id>/log or /runs/<id>/plan".into()),
    }
}

fn number(text: Option<&str>, default: u32, max: u32, name: &str) -> Result<u32, String> {
    match text {
        None | Some("") => Ok(default),
        Some(t) => match t.parse::<u32>() {
            Ok(n) if (1..=max).contains(&n) => Ok(n),
            _ => Err(format!("{name} must be 1 to {max}")),
        },
    }
}

fn run_id(text: &str) -> Result<u64, String> {
    text.parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("not a run id: {text}"))
}

/// A plain workflow file name such as `push-main.yml`.
pub fn is_workflow_file(name: &str) -> bool {
    (name.ends_with(".yml") || name.ends_with(".yaml"))
        && name.len() <= 100
        && !name.contains("..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// `main`, or an agent branch `claude/<name>` (letters, digits, `-`, `_`,
/// `.` and `/`; no `..`).
pub fn is_served_branch(branch: &str) -> bool {
    if branch == "main" {
        return true;
    }
    branch.len() <= 200
        && branch.strip_prefix("claude/").is_some_and(|rest| {
            !rest.is_empty()
                && !rest.contains("..")
                && rest
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'))
        })
}

/// The GitHub API path that lists runs for [`Op::List`].
pub fn list_path(branch: &str, workflow: Option<&str>, limit: u32, failed_only: bool) -> String {
    let base = match workflow {
        Some(w) => format!("/repos/{OWNER}/{REPO}/actions/workflows/{w}/runs"),
        None => format!("/repos/{OWNER}/{REPO}/actions/runs"),
    };
    let status = if failed_only { "&status=failure" } else { "" };
    format!("{base}?branch={branch}&exclude_pull_requests=true&per_page={limit}{status}")
}

/// The GitHub API path for one run.
pub fn run_path(id: u64) -> String {
    format!("/repos/{OWNER}/{REPO}/actions/runs/{id}")
}

/// The GitHub API path for one run's jobs (latest attempt).
pub fn jobs_path(id: u64) -> String {
    format!("/repos/{OWNER}/{REPO}/actions/runs/{id}/jobs?per_page=100")
}

/// The GitHub API path for one job's log, which answers with a redirect to
/// a short-lived download URL.
pub fn job_log_path(job: u64) -> String {
    format!("/repos/{OWNER}/{REPO}/actions/jobs/{job}/logs")
}

/// One run, as agents see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Run {
    pub id: u64,
    /// `main` or a `claude/*` branch.
    pub branch: String,
    /// The workflow's name, such as `Push Main CI/CD`.
    pub workflow: String,
    /// The workflow file, such as `.github/workflows/push-main.yml`.
    pub path: String,
    pub event: String,
    pub status: String,
    /// `success`, `failure`, `cancelled`, ... or `None` while running.
    pub conclusion: Option<String>,
    pub head_sha: String,
    pub created_at: String,
    pub updated_at: String,
    pub url: String,
}

/// Reads one run from GitHub's JSON; `None` when it isn't on a served
/// branch ([`is_served_branch`]).
pub fn read_run(v: &Value) -> Option<Run> {
    let branch = v["head_branch"].as_str().filter(|b| is_served_branch(b))?;
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    Some(Run {
        id: v["id"].as_u64()?,
        branch: branch.to_string(),
        workflow: text("name"),
        path: text("path"),
        event: text("event"),
        status: text("status"),
        conclusion: v["conclusion"].as_str().map(str::to_string),
        head_sha: text("head_sha"),
        created_at: text("created_at"),
        updated_at: text("updated_at"),
        url: text("html_url"),
    })
}

/// Reads a list of runs (`workflow_runs`), keeping only `branch`'s.
pub fn read_runs(v: &Value, branch: &str) -> Vec<Run> {
    v["workflow_runs"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(read_run)
                .filter(|r| r.branch == branch)
                .collect()
        })
        .unwrap_or_default()
}

/// One step of a job that took at least a second.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepTime {
    pub name: String,
    pub started_at: String,
    pub completed_at: String,
}

/// The steps that ran for a second or more, so a session can see what makes
/// a job slow. GitHub gives whole seconds, so a quicker one starts and ends
/// at the same time.
fn step_times(job: &Value) -> Vec<StepTime> {
    let steps = job["steps"].as_array().map_or(&[][..], Vec::as_slice);
    steps
        .iter()
        .filter_map(|s| {
            let started_at = s["started_at"].as_str()?;
            let completed_at = s["completed_at"].as_str()?;
            (started_at != completed_at).then(|| StepTime {
                name: s["name"].as_str().unwrap_or_default().to_string(),
                started_at: started_at.to_string(),
                completed_at: completed_at.to_string(),
            })
        })
        .collect()
}

/// One job of a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Job {
    pub id: u64,
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    /// When it got a runner and when it ended, so a session can see how long
    /// a job takes; `None` before that.
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub url: String,
    /// The steps that failed, by number and name.
    pub failed_steps: Vec<String>,
    /// How long each step took.
    pub steps: Vec<StepTime>,
}

impl Job {
    /// Whether it failed (a log tail is worth reading).
    pub fn failed(&self) -> bool {
        matches!(
            self.conclusion.as_deref(),
            Some("failure" | "timed_out" | "startup_failure")
        )
    }
}

/// Reads a run's jobs (`jobs`).
pub fn read_jobs(v: &Value) -> Vec<Job> {
    let Some(jobs) = v["jobs"].as_array() else {
        return Vec::new();
    };
    jobs.iter()
        .filter_map(|j| {
            let failed_steps = j["steps"]
                .as_array()
                .map(|steps| {
                    steps
                        .iter()
                        .filter(|s| {
                            matches!(s["conclusion"].as_str(), Some("failure" | "timed_out"))
                        })
                        .map(|s| {
                            format!(
                                "{}. {}",
                                s["number"].as_u64().unwrap_or_default(),
                                s["name"].as_str().unwrap_or_default()
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(Job {
                id: j["id"].as_u64()?,
                name: j["name"].as_str().unwrap_or_default().to_string(),
                status: j["status"].as_str().unwrap_or_default().to_string(),
                conclusion: j["conclusion"].as_str().map(str::to_string),
                started_at: j["started_at"].as_str().map(str::to_string),
                completed_at: j["completed_at"].as_str().map(str::to_string),
                url: j["html_url"].as_str().unwrap_or_default().to_string(),
                failed_steps,
                steps: step_times(j),
            })
        })
        .collect()
}

/// The jobs whose logs a `/log` call reads: failed ones, at most
/// [`MAX_LOG_JOBS`].
pub fn log_jobs(jobs: &[Job]) -> Vec<&Job> {
    jobs.iter()
        .filter(|j| j.failed())
        .take(MAX_LOG_JOBS)
        .collect()
}

/// The last `lines` lines of a job log up to its last `##[error]` line
/// (and the few after it), so the post-job cleanup GitHub logs after a
/// failure doesn't push the error out. Each line is cut to
/// [`MAX_LINE_CHARS`], with GitHub's leading timestamps dropped and blank
/// trailing lines gone. A log with no error line gives its last lines.
pub fn tail(log: &str, lines: u32) -> Vec<String> {
    let all: Vec<&str> = log.trim_end().lines().collect();
    let keep = usize::try_from(lines).unwrap_or(usize::MAX);
    let end = all
        .iter()
        .rposition(|l| l.contains("##[error]"))
        .map_or(all.len(), |i| (i + 1 + ERROR_AFTER).min(all.len()));
    let start = end.saturating_sub(keep);
    all[start..end]
        .iter()
        .map(|line| {
            let line = strip_timestamp(line);
            if line.chars().count() > MAX_LINE_CHARS {
                let cut: String = line.chars().take(MAX_LINE_CHARS).collect();
                format!("{cut} [cut]")
            } else {
                line.to_string()
            }
        })
        .collect()
}

/// Drops GitHub's `2026-12-22T10:00:00.1234567Z ` line prefix.
pub(crate) fn strip_timestamp(line: &str) -> &str {
    let b = line.as_bytes();
    let stamped = b.len() > 20
        && b[4] == b'-'
        && b[7] == b'-'
        && b[10] == b'T'
        && b[..4].iter().all(u8::is_ascii_digit);
    if !stamped {
        return line;
    }
    match line.split_once(' ') {
        Some((stamp, rest)) if stamp.ends_with('Z') => rest,
        _ => line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_list_requests() {
        assert_eq!(
            parse("GET", "/runs", None),
            Ok(Op::List {
                branch: "main".into(),
                workflow: None,
                limit: DEFAULT_LIMIT,
                failed_only: false
            })
        );
        assert_eq!(
            parse(
                "GET",
                "/runs",
                Some("branch=main&workflow=push-main.yml&limit=5&failed=1")
            ),
            Ok(Op::List {
                branch: "main".into(),
                workflow: Some("push-main.yml".into()),
                limit: 5,
                failed_only: true
            })
        );
        for bad in [
            "branch=feature",
            "workflow=../x.yml",
            "workflow=push-main",
            "limit=0",
            "limit=51",
            "limit=x",
        ] {
            assert!(parse("GET", "/runs", Some(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn serves_main_and_agent_branches_only() {
        for good in ["main", "claude/runs-log-fix", "claude/a/b.c_d"] {
            assert!(is_served_branch(good), "{good}");
        }
        for bad in [
            "",
            "feature",
            "claude/",
            "claude/../main",
            "claude/a b",
            "mainx",
            "claude/a?x",
        ] {
            assert!(!is_served_branch(bad), "{bad}");
        }
        assert_eq!(
            parse("GET", "/runs", Some("branch=claude%2Fx&limit=3")),
            Ok(Op::List {
                branch: "claude/x".into(),
                workflow: None,
                limit: 3,
                failed_only: false
            })
        );
        assert_eq!(
            list_path("claude/x", None, 3, false),
            "/repos/jimhillr/monorepo/actions/runs?branch=claude/x&exclude_pull_requests=true&per_page=3"
        );
        let v = json!({"workflow_runs": [
            {"id": 1, "head_branch": "claude/x", "status": "completed"},
            {"id": 2, "head_branch": "main", "status": "completed"},
            {"id": 3, "head_branch": "feature", "status": "completed"}
        ]});
        let runs = read_runs(&v, "claude/x");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].branch, "claude/x");
        assert_eq!(read_run(&json!({"id": 3, "head_branch": "feature"})), None);
    }
    #[test]
    fn parses_run_and_log_requests() {
        assert_eq!(parse("GET", "/runs/42", None), Ok(Op::Run(42)));
        assert_eq!(parse("GET", "/runs/42/plan", None), Ok(Op::Plan(42)));
        assert_eq!(
            parse("GET", "/runs/42/log", Some("lines=10")),
            Ok(Op::Log { run: 42, lines: 10 })
        );
        assert_eq!(
            parse("GET", "/runs/42/log", None),
            Ok(Op::Log {
                run: 42,
                lines: DEFAULT_LINES
            })
        );
        for bad in ["/runs/0", "/runs/abc", "/runs/42/jobs", "/runs/42/log/x"] {
            assert!(parse("GET", bad, None).is_err(), "{bad}");
        }
        assert!(parse("GET", "/runs/42/log", Some("lines=401")).is_err());
    }

    #[test]
    fn is_read_only() {
        for method in ["POST", "PUT", "PATCH", "DELETE"] {
            assert!(parse(method, "/runs", None).is_err(), "{method}");
            assert!(parse(method, "/runs/42", None).is_err(), "{method}");
        }
    }

    #[test]
    fn paths_stay_on_main_of_the_monorepo() {
        assert_eq!(
            list_path("main", None, 20, false),
            "/repos/jimhillr/monorepo/actions/runs?branch=main&exclude_pull_requests=true&per_page=20"
        );
        assert_eq!(
            list_path("main", Some("push-main.yml"), 5, true),
            "/repos/jimhillr/monorepo/actions/workflows/push-main.yml/runs?branch=main&exclude_pull_requests=true&per_page=5&status=failure"
        );
        assert_eq!(run_path(7), "/repos/jimhillr/monorepo/actions/runs/7");
        assert_eq!(
            jobs_path(7),
            "/repos/jimhillr/monorepo/actions/runs/7/jobs?per_page=100"
        );
        assert_eq!(
            job_log_path(9),
            "/repos/jimhillr/monorepo/actions/jobs/9/logs"
        );
    }

    #[test]
    fn reads_runs_on_main_only() {
        let v = json!({"workflow_runs": [
            {"id": 1, "name": "Push Main CI/CD", "path": ".github/workflows/push-main.yml",
             "event": "push", "status": "completed", "conclusion": "failure",
             "head_branch": "main", "head_sha": "abc", "created_at": "t0",
             "updated_at": "t1", "html_url": "https://github.com/x/1"},
            {"id": 2, "name": "PR", "head_branch": "claude/x", "status": "completed"},
            {"id": 3, "name": "Nightly CI", "head_branch": "main", "status": "in_progress",
             "conclusion": null}
        ]});
        let runs = read_runs(&v, "main");
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].workflow, "Push Main CI/CD");
        assert_eq!(runs[0].conclusion.as_deref(), Some("failure"));
        assert_eq!(runs[0].url, "https://github.com/x/1");
        assert_eq!(runs[1].conclusion, None);
        assert_eq!(read_run(&json!({"id": 2, "head_branch": "feature"})), None);
    }

    #[test]
    fn reads_jobs_and_their_failed_steps() {
        let v = json!({"jobs": [
            {"id": 10, "name": "audit", "status": "completed", "conclusion": "failure",
             "started_at": "2026-12-22T10:00:00Z", "completed_at": "2026-12-22T10:03:20Z",
             "html_url": "u10", "steps": [
                {"number": 1, "name": "Set up", "conclusion": "success",
                 "started_at": "2026-12-22T10:00:00Z", "completed_at": "2026-12-22T10:00:00Z"},
                {"number": 4, "name": "mise run //:audit", "conclusion": "failure",
                 "started_at": "2026-12-22T10:00:01Z", "completed_at": "2026-12-22T10:03:19Z"},
                {"number": 5, "name": "Post", "conclusion": "skipped"}]},
            {"id": 11, "name": "deploy", "status": "completed", "conclusion": "skipped",
             "html_url": "u11", "steps": []}
        ]});
        let jobs = read_jobs(&v);
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].failed_steps, ["4. mise run //:audit"]);
        assert!(jobs[0].failed());
        assert_eq!(jobs[0].started_at.as_deref(), Some("2026-12-22T10:00:00Z"));
        assert_eq!(
            jobs[0].completed_at.as_deref(),
            Some("2026-12-22T10:03:20Z")
        );
        assert_eq!(jobs[1].started_at, None);
        // Neither the step under a second nor the skipped one.
        assert_eq!(jobs[0].steps.len(), 1);
        assert_eq!(jobs[0].steps[0].name, "mise run //:audit");
        assert_eq!(jobs[0].steps[0].completed_at, "2026-12-22T10:03:19Z");
        assert!(!jobs[1].failed());
        assert_eq!(log_jobs(&jobs).len(), 1);
        let many: Vec<Job> = (0..5).map(|_| jobs[0].clone()).collect();
        assert_eq!(log_jobs(&many).len(), MAX_LOG_JOBS);
    }

    #[test]
    fn tails_end_at_the_last_error_not_the_cleanup() {
        let mut log = String::from("setup\n");
        for i in 0..5 {
            log.push_str(&format!("build {i}\n"));
        }
        log.push_str("2026-12-22T10:00:00.1Z ##[error]Process completed with exit code 1.\n");
        for i in 0..30 {
            log.push_str(&format!("Post job cleanup {i}\n"));
        }
        let got = tail(&log, 4);
        assert_eq!(
            got,
            [
                "build 4",
                "##[error]Process completed with exit code 1.",
                "Post job cleanup 0",
                "Post job cleanup 1"
            ]
        );
    }
    #[test]
    fn tails_logs_without_timestamps() {
        let log = "2026-12-22T10:00:00.1234567Z first\n2026-12-22T10:00:01.0000000Z second\nplain third\n\n";
        assert_eq!(tail(log, 2), ["second", "plain third"]);
        assert_eq!(tail(log, 10), ["first", "second", "plain third"]);
        let long = format!("2026-12-22T10:00:00.1Z {}", "x".repeat(MAX_LINE_CHARS + 5));
        let cut = tail(&long, 1);
        assert!(cut[0].ends_with(" [cut]"));
        assert_eq!(cut[0].chars().count(), MAX_LINE_CHARS + 6);
        assert_eq!(tail("", 5), Vec::<String>::new());
    }
}
