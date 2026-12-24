//! Starting a check from pane (pane decision 0006). A signed-in person's
//! `POST /api/jobs/<job>/run` asks pane's Worker, which asks the job engine
//! over a service binding and answers when the job has written its report.
//! Not under `/api/v1`, which only reads. No I/O here.

use serde::Deserialize;

use crate::job_reports::JOBS;

/// The route prefix; `<job>/run` follows.
pub const RUNS_URL: &str = "/api/jobs";

/// The route that starts `job`.
#[must_use]
pub fn run_url(job: &str) -> String {
    format!("{RUNS_URL}/{job}/run")
}

/// The job a path starts. `None` for any other path and for a job pane
/// shows no report of, so there is nothing to start blind.
#[must_use]
pub fn target(path: &str) -> Option<&'static str> {
    let name = path
        .strip_prefix(RUNS_URL)?
        .strip_prefix('/')?
        .strip_suffix("/run")?;
    JOBS.into_iter().find(|job| *job == name)
}

/// What the job engine is asked (`operate/job_engine/src/run.rs`). The host
/// is only a name: the request goes over the service binding.
#[must_use]
pub fn engine_url(job: &str) -> String {
    format!("https://job-engine.internal/run/{job}")
}

/// Why a run failed, from its status and body; `None` when it worked.
#[must_use]
pub fn failure(status: u16, body: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Said {
        error: Option<String>,
    }
    if status == 200 {
        return None;
    }
    let said = serde_json::from_str::<Said>(body)
        .ok()
        .and_then(|s| s.error);
    Some(said.unwrap_or_else(|| format!("starting it returned {status}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job_reports::USAGE;

    #[test]
    fn only_jobs_pane_shows_can_be_started() {
        for job in JOBS {
            assert_eq!(target(&run_url(job)), Some(job));
        }
        for bad in [
            "/api/jobs",
            "/api/jobs/run",
            "/api/jobs//run",
            "/api/jobs/billing-check",
            "/api/jobs/retire-resources/run",
            "/api/jobs/billing-check/run/x",
            "/api/v1/jobs/billing-check/run",
        ] {
            assert_eq!(target(bad), None, "{bad}");
        }
    }

    /// The engine refuses a job that isn't on its own list, so a button for
    /// one would only ever fail.
    #[test]
    fn the_job_engine_lets_each_one_be_started() {
        let engine = include_str!("../../../operate/job_engine/src/run.rs");
        let list = engine
            .split_once("pub const STARTABLE")
            .and_then(|(_, rest)| rest.split_once("];"))
            .map(|(list, _)| list)
            .unwrap_or_default();
        for job in JOBS {
            assert!(list.contains(&format!("\"{job}\"")), "{job}");
        }
        assert!(engine.contains("pub const RUN_PREFIX: &str = \"/run\";"));
        assert!(engine_url(USAGE).ends_with("/run/free-tier-usage"));
    }

    #[test]
    fn a_failed_run_says_why() {
        assert_eq!(failure(200, r#"{"job":"billing-check"}"#), None);
        assert_eq!(
            failure(
                429,
                r#"{"job":"x","error":"it ran less than a minute ago"}"#
            ),
            Some("it ran less than a minute ago".into())
        );
        assert_eq!(
            failure(502, "<html>"),
            Some("starting it returned 502".into())
        );
    }
}
