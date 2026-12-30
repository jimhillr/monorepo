//! Starting a job by hand: which jobs another Worker may start, and what it
//! is told (pane decision 0006). Reached only over a service binding; the
//! Worker still has no public address. The runtime half is in `glue.rs`.

use serde::{Deserialize, Serialize};

/// `POST <RUN_PREFIX>/<job>` starts a job and answers when it is done.
pub const RUN_PREFIX: &str = "/run";

/// The jobs that may be started by hand: those that only read and write
/// their own report, and are switched on. `retire-resources` deletes things,
/// so it is never here.
pub const STARTABLE: &[&str] = &[
    "dependency-audit",
    "free-tier-usage",
    "billing-check",
    "public-surfaces",
];

/// How long after a report before the job may be started again, so repeated
/// taps don't spend the vendors' API limits.
pub const COOLDOWN_SECS: u64 = 60;

/// What a request to this Worker asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Start this job.
    Run(&'static str),
    /// The path is a run, but the method isn't `POST`.
    WrongMethod,
    /// No such route, or a job that can't be started by hand.
    NotFound,
}

/// Reads a request's method and path.
#[must_use]
pub fn ask(method: &str, path: &str) -> Ask {
    let Some(name) = path
        .strip_prefix(RUN_PREFIX)
        .and_then(|p| p.strip_prefix('/'))
    else {
        return Ask::NotFound;
    };
    match STARTABLE.iter().copied().find(|job| *job == name) {
        None => Ask::NotFound,
        Some(_) if method != "POST" => Ask::WrongMethod,
        Some(job) => Ask::Run(job),
    }
}

/// A job's stored report, as R2 describes it: which version, and when it was
/// written (milliseconds).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub version: String,
    pub at_ms: u64,
}

/// How many seconds to wait before starting the job again; `None` when it
/// may start now.
#[must_use]
pub fn wait_secs(last: Option<&Stored>, now_ms: u64) -> Option<u64> {
    let age = now_ms.saturating_sub(last?.at_ms) / 1000;
    (age < COOLDOWN_SECS).then(|| COOLDOWN_SECS - age)
}

/// The answer to a run: its status and body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub job: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// What to say once the job has returned. A job logs a failed write rather
/// than returning it, so a run counts as done only when the stored report
/// is a new one.
#[must_use]
pub fn finished(job: &str, before: Option<&Stored>, after: Option<&Stored>) -> (u16, Answer) {
    let wrote = after.is_some_and(|a| before.is_none_or(|b| b.version != a.version));
    let error = (!wrote).then(|| "the job ran but wrote no report; its log says why".to_owned());
    (
        if wrote { 200 } else { 500 },
        Answer {
            job: job.to_owned(),
            error,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored(version: &str, at_ms: u64) -> Stored {
        Stored {
            version: version.to_owned(),
            at_ms,
        }
    }

    #[test]
    fn only_switched_on_jobs_that_change_nothing_can_be_started() {
        assert_eq!(ask("POST", "/run/billing-check"), Ask::Run("billing-check"));
        assert_eq!(ask("GET", "/run/billing-check"), Ask::WrongMethod);
        for bad in [
            "/run/retire-resources",
            "/run/database-backup",
            "/run/",
            "/run",
            "/running/billing-check",
            "/run/billing-check/x",
            "/",
        ] {
            assert_eq!(ask("POST", bad), Ask::NotFound, "{bad}");
        }
        // Each one also runs on its own schedule.
        let config = include_str!("../wrangler.toml");
        let crons = config
            .lines()
            .find(|l| l.starts_with("crons = "))
            .unwrap_or_default();
        let live: Vec<_> = crons.split('"').filter_map(crate::job_for_cron).collect();
        for &job in STARTABLE {
            assert!(live.contains(&job), "{job} is not switched on");
        }
    }

    #[test]
    fn a_job_waits_a_minute_between_runs() {
        assert_eq!(wait_secs(None, 5), None);
        let last = stored("a", 1_000_000);
        assert_eq!(wait_secs(Some(&last), 1_000_000), Some(60));
        assert_eq!(wait_secs(Some(&last), 1_045_000), Some(15));
        assert_eq!(wait_secs(Some(&last), 1_060_000), None);
        // R2's clock may be a little ahead of ours.
        assert_eq!(wait_secs(Some(&last), 999_000), Some(60));
    }

    #[test]
    fn a_run_is_done_only_when_it_wrote_a_new_report() {
        let (a, b) = (stored("a", 1), stored("b", 2));
        assert_eq!(finished("j", None, Some(&a)).0, 200);
        assert_eq!(finished("j", Some(&a), Some(&b)).0, 200);
        for (before, after) in [(None, None), (Some(&a), Some(&a)), (Some(&a), None)] {
            let (status, answer) = finished("j", before, after);
            assert_eq!(status, 500);
            assert!(answer.error.is_some());
        }
    }
}
