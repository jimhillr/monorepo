//! The daily license audit (LIC-001 to LIC-007): every crate, npm package
//! and font in the repo against `standards/licenses.toml`, and the report
//! pane's "Licenses" light reads (`pane_model::job_lights`).
//!
//! The rules are `chores/license_rules`, which `chores licenses` runs on
//! pull requests too. Every run writes a report, one that couldn't finish
//! too, so a broken audit never looks like a quiet one.

use serde::{Deserialize, Serialize};

use crate::run::RunResult;

/// Where the latest report is kept.
pub const REPORT_KEY: &str = "reports/licenses.json";

/// The step's exit code when it finished and something breaks the policy. 0
/// is nothing, and any other means it couldn't tell.
pub const FOUND: i32 = 2;

/// `reports/licenses.json`, version 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Licenses {
    pub version: u32,
    /// When the run finished, RFC 3339 UTC.
    pub taken_at: String,
    /// The commit audited, or empty when none was checked out.
    pub commit: String,
    /// The rule and the package, file or lockfile that breaks it, such as
    /// `LIC-001 chores/Cargo.lock: foo@1.0.0`. The log says why.
    pub problems: Vec<String>,
    /// Where the log is in R2, or empty when nothing ran.
    pub log_key: String,
    /// Why the audit didn't finish, if it didn't.
    pub error: Option<String>,
}

impl Licenses {
    /// The report for one run of the step, or for why there was no run.
    #[must_use]
    pub fn from_run(now: String, run: Result<&RunResult, String>) -> Self {
        let mut said = Self {
            version: 1,
            taken_at: now,
            commit: String::new(),
            problems: Vec::new(),
            log_key: String::new(),
            error: None,
        };
        let run = match run {
            Ok(run) => run,
            Err(why) => {
                said.error = Some(why);
                return said;
            }
        };
        said.commit.clone_from(&run.commit);
        said.log_key.clone_from(&run.log_key);
        said.error = if let Some(why) = &run.error {
            Some(why.clone())
        } else if run.timed_out {
            Some("it ran past its timeout".to_string())
        } else if run.exit_code == FOUND && !run.found.is_empty() {
            said.problems.clone_from(&run.found);
            None
        } else if run.exit_code == 0 {
            None
        } else {
            Some(format!("the audit didn't finish: exit {}", run.exit_code))
        };
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{NOT_RUN, TIMED_OUT, log_key};

    const AT: &str = "2026-12-29T10:50:40.000Z";

    fn said(exit_code: i32, found: &[&str], error: Option<&str>) -> Licenses {
        let run = RunResult {
            id: "x".into(),
            step: "licenses".into(),
            sha: "main".into(),
            commit: "abc".into(),
            exit_code,
            timed_out: exit_code == TIMED_OUT,
            found: found.iter().map(|f| (*f).to_string()).collect(),
            log_key: log_key("x"),
            log_bytes: 0,
            started_at: "2026-12-29T10:50:00.000Z".into(),
            finished_at: AT.into(),
            error: error.map(str::to_string),
        };
        Licenses::from_run(AT.into(), Ok(&run))
    }

    #[test]
    fn a_clean_audit_and_one_that_found_something() {
        let clean = said(0, &[], None);
        assert_eq!((clean.problems.len(), clean.error), (0, None));
        assert_eq!(
            (clean.commit.as_str(), clean.taken_at.as_str()),
            ("abc", AT)
        );
        let found = said(FOUND, &["LIC-001 a/Cargo.lock: b@1.0.0"], None);
        assert_eq!(found.problems, ["LIC-001 a/Cargo.lock: b@1.0.0"]);
        assert_eq!(found.error, None);
    }

    #[test]
    fn an_audit_that_did_not_finish_says_so() {
        for code in [1, FOUND, NOT_RUN, TIMED_OUT] {
            let report = said(code, &[], None);
            assert!(
                report.error.is_some() && report.problems.is_empty(),
                "{code}"
            );
        }
        assert_eq!(said(0, &[], Some("gone")).error.as_deref(), Some("gone"));
        let busy = Licenses::from_run(AT.into(), Err("busy".into()));
        assert_eq!(busy.error.as_deref(), Some("busy"));
        assert_eq!(busy.log_key, "");
    }
}
