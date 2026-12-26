//! The weekly infra drift check: a refresh-only `OpenTofu` plan of every stack
//! under `infra/out/`, and the report pane's "Infra drift" light reads
//! (`pane_model::job_lights`).
//!
//! Drift is a live setting that differs from the last apply, usually a change
//! made by hand. The report names the resources, never a value. Every run
//! writes a report, one that couldn't check a stack too, so a broken check
//! never looks like a quiet one.

use serde::{Deserialize, Serialize};

use crate::run::RunResult;
use crate::tofu::Stack;

/// Where the latest report is kept.
pub const REPORT_KEY: &str = "reports/infra-drift.json";

/// The step's exit code when a live setting differs: `tofu plan
/// -detailed-exitcode`'s own. 0 is no drift, and any other means it couldn't
/// tell.
pub const DRIFTED: i32 = 2;

/// `reports/infra-drift.json`, version 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfraDrift {
    pub version: u32,
    /// When the last stack's check ended, RFC 3339 UTC.
    pub taken_at: String,
    pub stacks: Vec<StackDrift>,
}

/// One stack's check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackDrift {
    pub stack: String,
    /// The commit whose code was compared, or empty when none was.
    pub commit: String,
    /// The addresses of the resources that differ.
    pub drifted: Vec<String>,
    /// Why the check didn't finish, if it didn't.
    pub error: Option<String>,
    /// Where the log is in R2, or empty when nothing ran.
    pub log_key: String,
}

impl StackDrift {
    /// What one stack's run says, or why there was no run.
    #[must_use]
    pub fn from_run(stack: Stack, run: Result<&RunResult, String>) -> Self {
        let mut said = Self {
            stack: stack.name().to_string(),
            commit: String::new(),
            drifted: Vec::new(),
            error: None,
            log_key: String::new(),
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
        } else if run.exit_code == DRIFTED && !run.found.is_empty() {
            said.drifted.clone_from(&run.found);
            None
        } else if run.exit_code == 0 {
            None
        } else {
            Some(format!("OpenTofu didn't finish: exit {}", run.exit_code))
        };
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{NOT_RUN, TIMED_OUT, log_key};

    fn run(exit_code: i32, found: &[&str]) -> RunResult {
        RunResult {
            id: "x".into(),
            step: "infra-drift".into(),
            sha: "main".into(),
            commit: "abc".into(),
            exit_code,
            timed_out: exit_code == TIMED_OUT,
            found: found.iter().map(ToString::to_string).collect(),
            log_key: log_key("x"),
            log_bytes: 0,
            started_at: "2026-12-28T15:43:00.000Z".into(),
            finished_at: "2026-12-28T15:44:00.000Z".into(),
            error: None,
        }
    }

    #[test]
    fn a_stack_is_quiet_drifted_or_not_known() {
        let quiet = StackDrift::from_run(Stack::Auth0, Ok(&run(0, &[])));
        assert_eq!((quiet.drifted.len(), &quiet.error), (0, &None));
        assert_eq!(
            (quiet.stack.as_str(), quiet.commit.as_str()),
            ("auth0", "abc")
        );

        let hand = ["github_repository_ruleset.main"];
        let drifted = StackDrift::from_run(Stack::Github, Ok(&run(DRIFTED, &hand)));
        assert_eq!(
            (drifted.drifted, drifted.error),
            (vec![hand[0].into()], None)
        );
        assert_eq!(drifted.log_key, "runs/x/log.txt");
    }

    #[test]
    fn a_check_that_did_not_finish_is_never_quiet() {
        // Drift with nothing named is a check that broke, not a finding.
        for code in [1, DRIFTED, NOT_RUN, TIMED_OUT] {
            let said = StackDrift::from_run(Stack::Auth0, Ok(&run(code, &[])));
            assert!(said.error.is_some() && said.drifted.is_empty(), "{code}");
        }
        let mut lost = run(0, &[]);
        lost.error = Some("AUTH0_INFRA_READ_DOMAIN isn't set yet".into());
        assert_eq!(
            StackDrift::from_run(Stack::Auth0, Ok(&lost)).error,
            lost.error
        );
        let busy = StackDrift::from_run(Stack::Auth0, Err("busy".into()));
        assert_eq!(busy.error.as_deref(), Some("busy"));
    }
}
