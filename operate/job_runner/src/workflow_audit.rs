//! The daily workflow audit (SEC-005): zizmor over every GitHub Actions
//! workflow on `main`, and the report pane's "Threats: workflows" light
//! reads (`pane_model::job_lights`), beside the job engine's reports.
//!
//! The report says how bad the worst finding is, from zizmor's exit code.
//! The findings themselves are in the run's log. Every run writes a report,
//! one that couldn't finish too, so a broken audit never looks like a quiet
//! one.

use serde::{Deserialize, Serialize};

use crate::run::RunResult;

/// Where the latest report is kept.
pub const REPORT_KEY: &str = "reports/workflow-audit.json";

/// `reports/workflow-audit.json`, version 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowAudit {
    pub version: u32,
    /// When the run finished, RFC 3339 UTC.
    pub taken_at: String,
    /// The commit audited, or empty when none was checked out.
    pub commit: String,
    /// The worst finding's severity, or `None` when there are none (or the
    /// audit didn't finish: see `errors`).
    pub worst: Option<String>,
    /// Where the findings are in R2, or empty when nothing ran.
    pub log_key: String,
    /// Why the audit didn't finish.
    pub errors: Vec<String>,
}

impl WorkflowAudit {
    /// The report for one finished run of the zizmor step.
    #[must_use]
    pub fn from_run(run: &RunResult) -> Self {
        let finished = if let Some(error) = &run.error {
            Err(error.clone())
        } else if run.timed_out {
            Err("zizmor ran past its timeout".to_string())
        } else {
            severity(run.exit_code)
        };
        let (worst, errors) = match finished {
            Ok(worst) => (worst.map(str::to_string), Vec::new()),
            Err(e) => (None, vec![e]),
        };
        Self {
            version: 1,
            taken_at: run.finished_at.clone(),
            commit: run.commit.clone(),
            worst,
            log_key: run.log_key.clone(),
            errors,
        }
    }

    /// The report when the Runner gave no result at all.
    #[must_use]
    pub fn not_run(taken_at: String, why: String) -> Self {
        Self {
            version: 1,
            taken_at,
            commit: String::new(),
            worst: None,
            log_key: String::new(),
            errors: vec![why],
        }
    }
}

/// The worst finding for a zizmor exit code
/// (<https://docs.zizmor.sh/usage/#exit-codes>): 0 is none, 11 to 14 are the
/// severities, and anything else means it didn't audit.
fn severity(exit_code: i32) -> Result<Option<&'static str>, String> {
    match exit_code {
        0 => Ok(None),
        11 => Ok(Some("informational")),
        12 => Ok(Some("low")),
        13 => Ok(Some("medium")),
        14 => Ok(Some("high")),
        other => Err(format!("zizmor didn't finish: exit {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{NOT_RUN, TIMED_OUT, log_key};

    fn run(exit_code: i32) -> RunResult {
        RunResult {
            id: "x".into(),
            step: "zizmor".into(),
            sha: "main".into(),
            commit: "abc".into(),
            exit_code,
            timed_out: exit_code == TIMED_OUT,
            found: Vec::new(),
            log_key: log_key("x"),
            log_bytes: 0,
            started_at: "2026-12-24T10:35:00.000Z".into(),
            finished_at: "2026-12-24T10:35:20.000Z".into(),
            error: None,
        }
    }

    #[test]
    fn the_exit_code_says_how_bad_the_worst_finding_is() {
        let clean = WorkflowAudit::from_run(&run(0));
        assert_eq!((clean.worst, clean.errors.len()), (None, 0));
        assert_eq!(clean.taken_at, "2026-12-24T10:35:20.000Z");
        let high = WorkflowAudit::from_run(&run(14));
        assert_eq!(
            (high.worst.as_deref(), high.errors.len()),
            (Some("high"), 0)
        );
    }

    #[test]
    fn an_audit_that_did_not_finish_says_so() {
        for code in [1, 2, 3, NOT_RUN, TIMED_OUT] {
            let report = WorkflowAudit::from_run(&run(code));
            assert_eq!((report.worst, report.errors.len()), (None, 1), "{code}");
        }
        let mut lost = run(0);
        lost.error = Some("the Container didn't answer".into());
        let report = WorkflowAudit::from_run(&lost);
        assert_eq!(report.errors, ["the Container didn't answer"]);
        let busy = WorkflowAudit::not_run("t".into(), "busy".into());
        assert_eq!(busy.errors, ["busy"]);
    }
}
