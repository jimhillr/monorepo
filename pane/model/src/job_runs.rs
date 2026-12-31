//! Starting a check from pane (pane decision 0006). A signed-in person's
//! `POST /api/jobs/<job>/run` asks pane's Worker, which asks one of our two
//! private Workers over a service binding. The job engine's checks take
//! seconds, so it answers when the report is written. The job runner's take
//! minutes, so it answers at once and `GET` on the same route says whether
//! the check is still running. Not under `/api/v1`, which only reads. No I/O
//! here.
//!
//! A check still on GitHub isn't started by pane. Its row can say what a run
//! by hand does ([`crate::repo_health::Row::by_hand`]), and the Health page
//! then links to GitHub's own Run workflow page ([`github_page`]).

use serde::Deserialize;

use crate::job_lights::{
    DEPENDENCY_AUDIT, INFRA_DRIFT, LICENSES, PUBLIC_SURFACES, SECRETS_HISTORY, WORKFLOW_AUDIT,
};
use crate::job_reports::{BILLING, USAGE};
use crate::lights::workflow_file;
use crate::repo_health::Row;

/// The route prefix; `<job>/run` follows.
pub const RUNS_URL: &str = "/api/jobs";

/// The Worker that runs a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runs {
    /// `operate/job_engine`: answers when the report is written.
    Engine,
    /// `operate/job_runner`: answers at once, and again while it runs.
    Runner,
}

/// Every job **Run now** can start: only checks that change nothing.
pub const STARTABLE: &[(&str, Runs)] = &[
    (USAGE, Runs::Engine),
    (BILLING, Runs::Engine),
    (DEPENDENCY_AUDIT, Runs::Engine),
    (PUBLIC_SURFACES, Runs::Engine),
    (WORKFLOW_AUDIT, Runs::Runner),
    (INFRA_DRIFT, Runs::Runner),
    (LICENSES, Runs::Runner),
    (SECRETS_HISTORY, Runs::Runner),
];

/// The startable job called `name`, and where it runs.
#[must_use]
pub fn startable(name: &str) -> Option<(&'static str, Runs)> {
    STARTABLE.iter().copied().find(|(job, _)| *job == name)
}

/// The route that starts `job`.
#[must_use]
pub fn run_url(job: &str) -> String {
    format!("{RUNS_URL}/{job}/run")
}

/// The job a path starts, and where it runs. `None` for any other path and
/// for a job that isn't [`STARTABLE`].
#[must_use]
pub fn target(path: &str) -> Option<(&'static str, Runs)> {
    let name = path
        .strip_prefix(RUNS_URL)?
        .strip_prefix('/')?
        .strip_suffix("/run")?;
    startable(name)
}

impl Runs {
    /// Its service binding in pane's `wrangler.toml`.
    #[must_use]
    pub fn binding(self) -> &'static str {
        match self {
            Self::Engine => "JOB_ENGINE",
            Self::Runner => "JOB_RUNNER",
        }
    }

    /// What it is asked for `job` (`operate/job_engine/src/run.rs`,
    /// `operate/job_runner/src/start.rs`). The host is only a name: the
    /// request goes over the service binding.
    #[must_use]
    pub fn url(self, job: &str) -> String {
        match self {
            Self::Engine => format!("https://job-engine.internal/run/{job}"),
            Self::Runner => format!("https://job-runner.internal/start/{job}"),
        }
    }

    /// Whether it can say if a job is still running (`GET`).
    #[must_use]
    pub fn can_be_followed(self) -> bool {
        self == Self::Runner
    }

    /// How long a run takes, for the person who started it.
    #[must_use]
    pub fn takes(self) -> &'static str {
        match self {
            Self::Engine => "This can take up to a minute.",
            Self::Runner => "This can take several minutes. You can leave this page.",
        }
    }
}

/// How a run stands, from an answer to starting or following it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progress {
    /// Ask again in a while.
    Running,
    /// The new report is there.
    Done,
    /// It didn't start, or wrote no report.
    Failed(String),
}

/// Reads an answer's status and body.
#[must_use]
pub fn progress(status: u16, body: &str) -> Progress {
    #[derive(Default, Deserialize)]
    struct Said {
        #[serde(default)]
        running: bool,
        error: Option<String>,
    }
    let said = serde_json::from_str::<Said>(body).unwrap_or_default();
    match (status, said.error) {
        (200 | 202, None) if said.running => Progress::Running,
        (200, None) => Progress::Done,
        (_, Some(why)) => Progress::Failed(why),
        (_, None) => Progress::Failed(format!("starting it returned {status}")),
    }
}

/// The page on GitHub with the Run workflow button for a row that has
/// `by_hand`: its first workflow badge's link, without the query.
#[must_use]
pub fn github_page(row: &Row) -> Option<&str> {
    row.by_hand.as_ref()?;
    row.badge
        .iter()
        .find(|b| workflow_file(&b.image).is_some_and(|f| f.ends_with(".yml")))
        .map(|b| b.link.split('?').next().unwrap_or(&b.link))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_health::Badge;

    #[test]
    fn only_listed_jobs_can_be_started() {
        for &(job, runs) in STARTABLE {
            assert_eq!(target(&run_url(job)), Some((job, runs)));
        }
        for bad in [
            "/api/jobs",
            "/api/jobs/run",
            "/api/jobs//run",
            "/api/jobs/billing-check",
            "/api/jobs/retire-resources/run",
            "/api/jobs/git-log/run",
            "/api/jobs/billing-check/run/x",
            "/api/v1/jobs/billing-check/run",
        ] {
            assert_eq!(target(bad), None, "{bad}");
        }
    }

    /// Each Worker refuses a job that isn't on its own list, so a button for
    /// one would only ever fail.
    #[test]
    fn each_worker_lets_its_jobs_be_started() {
        let engine = include_str!("../../../operate/job_engine/src/run.rs");
        let list = engine
            .split_once("pub const STARTABLE")
            .and_then(|(_, rest)| rest.split_once("];"))
            .map(|(list, _)| list)
            .unwrap_or_default();
        let runner = include_str!("../../../operate/job_runner/src/start.rs");
        for &(job, runs) in STARTABLE {
            let quoted = format!("\"{job}\"");
            match runs {
                Runs::Engine => assert!(list.contains(&quoted), "{job}"),
                Runs::Runner => assert!(runner.contains(&format!("=> {quoted}")), "{job}"),
            }
        }
        assert!(engine.contains("pub const RUN_PREFIX: &str = \"/run\";"));
        assert!(runner.contains("pub const START_PREFIX: &str = \"/start/\";"));
        assert!(Runs::Engine.url(USAGE).ends_with("/run/free-tier-usage"));
        assert!(
            Runs::Runner
                .url(INFRA_DRIFT)
                .ends_with("/start/infra-drift")
        );
        let config = include_str!("../../cloudflare/wrangler.toml");
        for runs in [Runs::Engine, Runs::Runner] {
            assert!(config.contains(&format!("binding = \"{}\"", runs.binding())));
        }
    }

    #[test]
    fn an_answer_says_how_the_run_stands() {
        let failed = |why: &str| Progress::Failed(why.into());
        assert_eq!(progress(200, r#"{"job":"billing-check"}"#), Progress::Done);
        for status in [200, 202] {
            assert_eq!(
                progress(status, r#"{"job":"infra-drift","running":true}"#),
                Progress::Running
            );
        }
        assert_eq!(
            progress(200, r#"{"job":"infra-drift","running":false}"#),
            Progress::Done
        );
        assert_eq!(
            progress(200, r#"{"job":"x","running":false,"error":"it stopped"}"#),
            failed("it stopped")
        );
        assert_eq!(
            progress(
                429,
                r#"{"job":"x","error":"it ran less than a minute ago"}"#
            ),
            failed("it ran less than a minute ago")
        );
        assert_eq!(progress(502, "<html>"), failed("starting it returned 502"));
    }

    #[test]
    fn a_check_on_github_links_to_its_page_only_when_it_says_what_a_run_does() {
        let mut row = Row {
            area: "Downloads".into(),
            badge: vec![
                Badge {
                    image: "https://raw.githubusercontent.com/o/r/coverage-results/badge.svg"
                        .into(),
                    link: "https://github.com/o/r/tree/coverage-results".into(),
                    ..Badge::default()
                },
                Badge {
                    image: "https://github.com/o/r/actions/workflows/a.yml/badge.svg".into(),
                    link: "https://github.com/o/r/actions/workflows/a.yml?query=branch%3Amain"
                        .into(),
                    ..Badge::default()
                },
            ],
            ..Row::default()
        };
        assert_eq!(github_page(&row), None);
        row.by_hand = Some("It builds.".into());
        assert_eq!(
            github_page(&row),
            Some("https://github.com/o/r/actions/workflows/a.yml")
        );
        row.badge.clear();
        assert_eq!(github_page(&row), None);
    }
}
