//! The steps the job runner may run: an allow-list in code, never a
//! command string (the job engine's Linux steps, operate/docs/plans/2026-12-off-github-actions.md).
//!
//! A caller names a step; the Worker refuses any name not here before it
//! starts a Container, and the Container refuses it again before it runs
//! anything. Each step says how deep a checkout it needs, which Container
//! instance type it runs on and how long it may take.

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
}

impl Step {
    /// Every step, for the tests and `/infoz`.
    pub const ALL: [Step; 2] = [Step::GitLog, Step::Zizmor];

    /// The step a caller named, or `None` when it isn't on the allow-list.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|step| step.name() == name)
    }

    /// The name callers use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Step::GitLog => "git-log",
            Step::Zizmor => "zizmor",
        }
    }

    /// How many commits of history the checkout fetches: `git log -1`
    /// needs one, and zizmor reads only today's files. A step that reads all of history (gitleaks) will say `None`.
    #[must_use]
    pub fn depth(self) -> Option<u32> {
        match self {
            Step::GitLog | Step::Zizmor => Some(1),
        }
    }

    /// The Cloudflare Containers instance type the step runs on. With
    /// Durable Object scheduling it goes in the start call, not in
    /// `wrangler.toml`, so each step picks its own: `basic` is 1/4 vCPU,
    /// 1 GiB and 4 GB of disk, enough for a shallow checkout.
    #[must_use]
    pub fn instance(self) -> &'static str {
        match self {
            Step::GitLog | Step::Zizmor => "basic",
        }
    }

    /// The longest the step may run, in seconds, checkout included. The
    /// Container stops waiting for the step then and answers `timed_out`.
    #[must_use]
    pub fn timeout_secs(self) -> u64 {
        match self {
            Step::GitLog | Step::Zizmor => 120,
        }
    }

    /// The inputs the step accepts, by name. Neither takes any.
    #[must_use]
    pub fn inputs(self) -> &'static [&'static str] {
        match self {
            Step::GitLog | Step::Zizmor => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_is_found_by_its_name() {
        for step in Step::ALL {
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
        for step in Step::ALL {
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
