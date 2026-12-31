//! The steps the job runner may run: an allow-list in code, never a
//! command string (the job engine's Linux steps, operate/docs/plans/2026-12-off-github-actions.md).
//!
//! A caller names a step; the Worker refuses any name not here before it
//! starts a Container, and the Container refuses it again before it runs
//! anything. Each step says how deep a checkout it needs, which Container
//! instance type it runs on and how long it may take.

use crate::run::MAIN;
use crate::tofu::STACK;

/// The branch CI stores eval results on (standards/docs/evals.md).
pub const EVAL_RESULTS_BRANCH: &str = "evals-results";

/// Where the [`Step::EvalResults`] file is kept in R2, for pane.
pub const EVAL_RESULTS_KEY: &str = "reports/requirements.json";

/// Where the [`Step::EvalsObserve`] results are kept in R2: one JSON line for
/// each live check of the last 8 days.
pub const OBSERVED_KEY: &str = "reports/evals-observe.jsonl";

/// How many of `main`'s newest commits [`Step::EvalsObserve`] checks out and
/// hands to `evals`, whose `landing-record` rule reads them. The busiest day
/// so far landed 131 (2026-12-24), so none goes unread.
pub const NEWEST_COMMITS: u32 = 150;

/// One step the runner can run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The dry-run step: check out the commit and print it the way
    /// `git log -1` does. It proves the runner end to end (start, checkout,
    /// log in R2) with no tool in the image.
    GitLog,
    /// SEC-005 over every GitHub Actions workflow: zizmor, offline, with
    /// the rules and severity of standards/scripts/workflows-check.sh. It
    /// exits with zizmor's own code ([`crate::workflow_audit`]).
    Zizmor,
    /// The eval results pane shows: every requirement's verdict with each
    /// eval's newest runs, from the `evals-results` branch, the live checks
    /// of [`Step::EvalsObserve`] and the requirements on `main`, kept for
    /// pane at [`EVAL_RESULTS_KEY`]. It replaces a rebuild of pane
    /// (`pane-redeploy.yml`).
    EvalResults,
    /// The daily production check: every project's `http` evals on `main`,
    /// asked of what is live now, deployed today or not, the sites' Rust live
    /// tests, and the rules its
    /// `rule` evals name, checked on `main` itself
    /// (evals/docs/decisions/0001-what-counts-as-production.md).
    EvalsObserve,
    /// The daily license audit, with the rules `chores licenses` runs on pull
    /// requests ([`crate::licenses`]).
    Licenses,
    /// The weekly secrets scan: gitleaks over every commit on every branch
    /// and tag, with `main`'s rules ([`crate::secrets_history`]).
    SecretsHistory,
    /// The weekly drift check of one `infra` stack: `OpenTofu`'s refresh-only
    /// plan, read by `infra/plan_rules` ([`crate::infra_drift`]).
    InfraDrift,
}

impl Step {
    /// Every step, for the tests and `/infoz`.
    pub const ALL: &[Step] = &[
        Step::GitLog,
        Step::Zizmor,
        Step::EvalResults,
        Step::EvalsObserve,
        Step::Licenses,
        Step::SecretsHistory,
        Step::InfraDrift,
    ];

    /// The step a caller named, or `None` when it isn't on the allow-list.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|step| step.name() == name)
    }

    /// The name callers use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Step::GitLog => "git-log",
            Step::Zizmor => "zizmor",
            Step::EvalResults => "eval-results",
            Step::EvalsObserve => "evals-observe",
            Step::Licenses => "licenses",
            Step::SecretsHistory => "secrets-history",
            Step::InfraDrift => "infra-drift",
        }
    }

    /// The one branch a caller may name instead of a full commit id, for its
    /// newest commit.
    #[must_use]
    pub fn branch(self) -> &'static str {
        match self {
            Step::GitLog
            | Step::Zizmor
            | Step::EvalsObserve
            | Step::Licenses
            | Step::SecretsHistory
            | Step::InfraDrift => MAIN,
            Step::EvalResults => EVAL_RESULTS_BRANCH,
        }
    }

    /// Whether the step gets credentials ([`crate::tofu`]). Such a step runs
    /// only its own branch's newest commit, never one a caller names: any
    /// commit anyone pushed to the forge can be fetched by its id, and
    /// `OpenTofu` runs whatever providers a commit's code names.
    #[must_use]
    pub fn holds_credentials(self) -> bool {
        match self {
            Step::GitLog
            | Step::Zizmor
            | Step::EvalResults
            | Step::EvalsObserve
            | Step::Licenses
            | Step::SecretsHistory => false,
            Step::InfraDrift => true,
        }
    }

    /// The R2 key of the file the step makes, if it makes one. It is
    /// replaced only by a run that passed.
    #[must_use]
    pub fn output_key(self) -> Option<&'static str> {
        match self {
            Step::GitLog
            | Step::Zizmor
            | Step::Licenses
            | Step::SecretsHistory
            | Step::InfraDrift => None,
            Step::EvalResults => Some(EVAL_RESULTS_KEY),
            Step::EvalsObserve => Some(OBSERVED_KEY),
        }
    }

    /// The R2 key of a file an earlier run made that the step reads, if any.
    /// The Worker hands it over in the ask.
    #[must_use]
    pub fn reads_key(self) -> Option<&'static str> {
        match self {
            Step::GitLog
            | Step::Zizmor
            | Step::Licenses
            | Step::SecretsHistory
            | Step::InfraDrift => None,
            Step::EvalResults | Step::EvalsObserve => Some(OBSERVED_KEY),
        }
    }

    /// How many commits of history the checkout fetches: `git log -1`
    /// needs one, the live checks read [`NEWEST_COMMITS`], and the others
    /// read only today's files. `None` is all of history, on every branch and
    /// tag, not only the step's own.
    #[must_use]
    pub fn depth(self) -> Option<u32> {
        match self {
            Step::GitLog | Step::Zizmor | Step::EvalResults | Step::Licenses | Step::InfraDrift => {
                Some(1)
            }
            Step::EvalsObserve => Some(NEWEST_COMMITS),
            Step::SecretsHistory => None,
        }
    }

    /// The Cloudflare Containers instance type the step runs on. With
    /// Durable Object scheduling it goes in the start call, not in
    /// `wrangler.toml`, so each step picks its own: `basic` is 1/4 vCPU,
    /// 1 GiB and 4 GB of disk, enough for a shallow checkout. `OpenTofu` gets
    /// `standard-1` (1/2 vCPU, 4 GiB, 8 GB): Cloudflare's provider is a
    /// 210 MB program that loads its whole schema. The secrets
    /// scan unpacks half a gigabyte of history.
    #[must_use]
    pub fn instance(self) -> &'static str {
        match self {
            Step::GitLog
            | Step::Zizmor
            | Step::EvalResults
            | Step::EvalsObserve
            | Step::Licenses => "basic",
            Step::SecretsHistory | Step::InfraDrift => "standard-1",
        }
    }

    /// The longest the step may run, in seconds, checkout included. The
    /// Container stops waiting for the step then and answers `timed_out`.
    #[must_use]
    pub fn timeout_secs(self) -> u64 {
        match self {
            Step::GitLog | Step::Zizmor => 120,
            // Two checkouts; and three stacks, one after another, inside a
            // Cron Trigger's 15 minutes.
            Step::EvalResults | Step::InfraDrift => 240,
            // About 10 seconds, most of it reading each crate's license from
            // crates.io, which can be slow or refuse for a while.
            Step::Licenses => 300,
            // About a minute with every site up. One that hangs costs about
            // two minutes before the step gives up on it, and at most three
            // more in its live tests.
            Step::EvalsObserve => 480,
            // Two and a half minutes at this size on Dec 30 2026, with 3,659
            // commits. History only grows, so this leaves room for four times that.
            Step::SecretsHistory => 600,
        }
    }

    /// The inputs the step accepts, by name.
    #[must_use]
    pub fn inputs(self) -> &'static [&'static str] {
        match self {
            Step::GitLog
            | Step::Zizmor
            | Step::EvalResults
            | Step::EvalsObserve
            | Step::Licenses
            | Step::SecretsHistory => &[],
            Step::InfraDrift => &[STACK],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_is_found_by_its_name() {
        for &step in Step::ALL {
            assert_eq!(Step::named(step.name()), Some(step));
        }
    }

    #[test]
    fn unknown_steps_and_commands_are_refused() {
        for name in [
            "",
            "git",
            "git log -1",
            "sh",
            "GIT-LOG",
            "git-log ",
            "../git-log",
            "zizmor --fix",
        ] {
            assert_eq!(Step::named(name), None, "{name:?}");
        }
    }

    #[test]
    fn every_step_has_a_timeout_and_an_instance() {
        for &step in Step::ALL {
            assert!(step.timeout_secs() > 0 && step.timeout_secs() <= 15 * 60);
            assert!(
                [
                    "lite",
                    "basic",
                    "standard-1",
                    "standard-2",
                    "standard-3",
                    "standard-4"
                ]
                .contains(&step.instance())
            );
        }
    }
}
