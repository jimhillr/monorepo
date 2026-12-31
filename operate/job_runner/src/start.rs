//! Starting a scheduled check by hand (pane decision 0006): which checks
//! another Worker may start, how often, and what it is told. A check here
//! takes minutes, longer than a caller can wait, so `POST /start/<job>`
//! answers at once and `GET /start/<job>` says whether it is still going.
//! The daily workflow audit starts the same way (`POST /scheduled/<job>`, from
//! its cron only), so a start that breaks turns pane's light red without
//! anybody pressing it.
//!
//! The one starter (a second instance of the `Runner` Durable Object) keeps
//! a [`Ledger`] in its storage and runs the check from its alarm, with the
//! code the cron runs. The runtime half is in `glue.rs`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{infra_drift, licenses, secrets_history, workflow_audit};

/// `/start/<job>`.
pub const START_PREFIX: &str = "/start/";

/// `/scheduled/<job>`: the starter's path for a cron. The Worker's own routes
/// don't have it, so no caller can start a check uncounted.
pub const SCHEDULED_PREFIX: &str = "/scheduled/";

/// How many times a day (UTC) a person may start a check. Container
/// time past the included allowance costs money (`docs/cost.toml`).
pub const MOST_A_DAY: u32 = 3;

/// A check still marked as going after this long has died: its alarm gets
/// 15 minutes.
pub const DEAD_AFTER_MS: u64 = 20 * 60 * 1000;

/// Who asks for a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// Somebody pressing Run now: at most [`MOST_A_DAY`].
    Person,
    /// The check's own cron, which doesn't use up a person's starts.
    Schedule,
}

impl By {
    #[must_use]
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Person => START_PREFIX,
            Self::Schedule => SCHEDULED_PREFIX,
        }
    }
}

/// A check that may be started by hand: only those that change nothing but
/// their own report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Startable {
    WorkflowAudit,
    InfraDrift,
    Licenses,
    SecretsHistory,
}

impl Startable {
    pub const ALL: &[Self] = &[
        Self::WorkflowAudit,
        Self::InfraDrift,
        Self::Licenses,
        Self::SecretsHistory,
    ];

    /// The name of its report, which callers use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::WorkflowAudit => "workflow-audit",
            Self::InfraDrift => "infra-drift",
            Self::Licenses => "licenses",
            Self::SecretsHistory => "secrets-history",
        }
    }

    /// Where its report is in R2.
    #[must_use]
    pub fn report_key(self) -> &'static str {
        match self {
            Self::WorkflowAudit => workflow_audit::REPORT_KEY,
            Self::InfraDrift => infra_drift::REPORT_KEY,
            Self::Licenses => licenses::REPORT_KEY,
            Self::SecretsHistory => secrets_history::REPORT_KEY,
        }
    }

    /// The check a `/start/<job>` path names.
    #[must_use]
    pub fn at(path: &str) -> Option<Self> {
        Self::under(START_PREFIX, path)
    }

    /// The check the starter is asked for, and by whom.
    #[must_use]
    pub fn asked(path: &str) -> Option<(Self, By)> {
        [By::Person, By::Schedule]
            .into_iter()
            .find_map(|by| Some((Self::under(by.prefix(), path)?, by)))
    }

    fn under(prefix: &str, path: &str) -> Option<Self> {
        let name = path.strip_prefix(prefix)?;
        Self::ALL.iter().copied().find(|job| job.name() == name)
    }
}

/// The run going now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Going {
    job: Startable,
    since_ms: u64,
    /// Whether an alarm took it. An alarm that finds it taken is a retry of
    /// one that died, so the check isn't run twice.
    taken: bool,
}

/// What the starter remembers: the run going, how the last one of each
/// check ended, and today's count.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    going: Option<Going>,
    /// Why the starter's last run failed; `None` when it reported.
    #[serde(default)]
    ended: BTreeMap<Startable, Option<String>>,
    /// The day `started` counts people's starts of, in days since 1970.
    #[serde(default)]
    day: u64,
    #[serde(default)]
    started: BTreeMap<Startable, u32>,
}

/// The answer to `/start/<job>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Said {
    pub job: String,
    pub running: bool,
    /// Why it didn't start, or how its last run failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

const DIED: &str = "it stopped before it finished; the last report stays";

impl Ledger {
    fn going(&self, now_ms: u64) -> Option<&Going> {
        self.going
            .as_ref()
            .filter(|g| now_ms.saturating_sub(g.since_ms) < DEAD_AFTER_MS)
    }

    /// Asks to start `job`: the status and answer, and whether an alarm must
    /// run it now. Asking again while it runs only says it is running.
    pub fn start(&mut self, job: Startable, by: By, now_ms: u64) -> (u16, Said, bool) {
        let refused = |status, why: String| {
            let said = Said {
                job: job.name().to_string(),
                running: false,
                error: Some(why),
            };
            (status, said, false)
        };
        if let Some(going) = self.going(now_ms) {
            if going.job != job {
                return refused(
                    409,
                    "another check is running; try again in a few minutes".into(),
                );
            }
            return (202, self.said(job, now_ms), false);
        }
        if by == By::Person
            && let Err(why) = self.count(job, now_ms / 86_400_000)
        {
            return refused(429, why);
        }
        self.going = Some(Going {
            job,
            since_ms: now_ms,
            taken: false,
        });
        (202, self.said(job, now_ms), true)
    }

    /// Counts one start of `job` by a person, or says why it is one too many.
    fn count(&mut self, job: Startable, today: u64) -> Result<(), String> {
        if self.day != today {
            self.day = today;
            self.started.clear();
        }
        let count = self.started.entry(job).or_default();
        if *count >= MOST_A_DAY {
            return Err(format!(
                "it was already started {MOST_A_DAY} times today; it can start again after midnight UTC"
            ));
        }
        *count += 1;
        Ok(())
    }

    /// The alarm takes the run to do and when it was asked for; `None` when
    /// there is none, or when the alarm that took it died.
    pub fn take(&mut self) -> Option<(Startable, u64)> {
        let going = self.going.as_mut()?;
        if going.taken {
            let job = going.job;
            self.finish(job, Some(DIED.to_string()));
            return None;
        }
        going.taken = true;
        Some((going.job, going.since_ms))
    }

    /// Marks `job` ended, with why it failed if it did.
    pub fn finish(&mut self, job: Startable, error: Option<String>) {
        self.going = None;
        self.ended.insert(job, error);
    }

    /// Whether `job` is running and, if not, how its last run failed.
    #[must_use]
    pub fn said(&self, job: Startable, now_ms: u64) -> Said {
        let running = self.going(now_ms).is_some_and(|g| g.job == job);
        let died = !running && self.going.as_ref().is_some_and(|g| g.job == job);
        let error = if running {
            None
        } else if died {
            Some(DIED.to_string())
        } else {
            self.ended.get(&job).cloned().flatten()
        };
        Said {
            job: job.name().to_string(),
            running,
            error,
        }
    }
}

/// Why a run failed, from when its report was last written: a check logs a
/// failed write, so only a report newer than the ask counts.
#[must_use]
pub fn unreported(asked_ms: u64, written_ms: Option<u64>) -> Option<String> {
    (written_ms.is_none_or(|at| at < asked_ms))
        .then(|| "it ran but wrote no report; the job runner's log says why".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use By::{Person, Schedule};
    use Startable::{InfraDrift, WorkflowAudit};

    const NOW: u64 = 1_798_350_000_000;

    #[test]
    fn only_checks_that_change_nothing_can_be_started() {
        for &job in Startable::ALL {
            assert_eq!(Startable::at(&format!("/start/{}", job.name())), Some(job));
            assert!(job.report_key().ends_with(&format!("/{}.json", job.name())));
        }
        for bad in [
            "/start",
            "/start/",
            "/start/git-log",
            "/start/infra-drift/x",
        ] {
            assert_eq!(Startable::at(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_run_starts_once_and_says_when_it_is_done() {
        let mut ledger = Ledger::default();
        assert!(!ledger.said(InfraDrift, NOW).running);
        let (status, said, run) = ledger.start(InfraDrift, Person, NOW);
        assert_eq!((status, said.running, run), (202, true, true));
        // A second tap follows the same run.
        let (status, said, run) = ledger.start(InfraDrift, Person, NOW + 1);
        assert_eq!((status, said.running, run), (202, true, false));
        // The other check waits its turn.
        let (status, said, run) = ledger.start(WorkflowAudit, Person, NOW + 1);
        assert_eq!((status, said.running, run), (409, false, false));
        assert_eq!(ledger.take(), Some((InfraDrift, NOW)));
        ledger.finish(InfraDrift, None);
        assert_eq!(ledger.said(InfraDrift, NOW + 2).error, None);
        assert!(!ledger.said(InfraDrift, NOW + 2).running);
        assert!(ledger.start(WorkflowAudit, Person, NOW + 2).2);
    }

    #[test]
    fn a_check_starts_three_times_a_day() {
        let mut ledger = Ledger::default();
        for _ in 0..MOST_A_DAY {
            assert!(ledger.start(InfraDrift, Person, NOW).2);
            ledger.finish(InfraDrift, None);
        }
        let (status, said, run) = ledger.start(InfraDrift, Person, NOW);
        assert_eq!((status, run), (429, false));
        assert!(said.error.is_some());
        assert!(
            ledger.start(WorkflowAudit, Person, NOW).2,
            "each has its own count"
        );
        ledger.finish(WorkflowAudit, None);
        assert!(ledger.start(InfraDrift, Person, NOW + 86_400_000).2);
    }

    #[test]
    fn a_schedule_leaves_a_person_all_three_starts() {
        let mut ledger = Ledger::default();
        for by in [Schedule, Person, Schedule, Person, Person, Schedule] {
            assert!(ledger.start(WorkflowAudit, by, NOW).2, "{by:?}");
            assert_eq!(ledger.take(), Some((WorkflowAudit, NOW)));
            ledger.finish(WorkflowAudit, None);
        }
        assert_eq!(ledger.start(WorkflowAudit, Person, NOW).0, 429);
    }

    #[test]
    fn a_schedule_waits_for_a_check_a_person_started() {
        let mut ledger = Ledger::default();
        ledger.start(InfraDrift, Person, NOW);
        assert_eq!(ledger.start(WorkflowAudit, Schedule, NOW).0, 409);
        ledger.finish(InfraDrift, None);
        // The same check pressed just before its cron: one run does for both.
        ledger.start(WorkflowAudit, Person, NOW);
        let (status, _, run) = ledger.start(WorkflowAudit, Schedule, NOW);
        assert_eq!((status, run), (202, false));
    }

    #[test]
    fn only_the_starter_knows_the_schedules_path() {
        for &job in Startable::ALL {
            for by in [Person, Schedule] {
                let path = format!("{}{}", by.prefix(), job.name());
                assert_eq!(Startable::asked(&path), Some((job, by)));
            }
            let path = format!("/scheduled/{}", job.name());
            assert_eq!(Startable::at(&path), None);
            assert_eq!(crate::route("POST", &path), crate::Route::NotFound);
        }
        assert_eq!(Startable::asked("/run"), None);
    }

    #[test]
    fn a_run_that_died_says_so_and_is_not_run_again() {
        let mut ledger = Ledger::default();
        ledger.start(InfraDrift, Person, NOW);
        assert!(ledger.take().is_some());
        // Its alarm never came back, and isn't retried.
        let later = NOW + DEAD_AFTER_MS;
        let said = ledger.said(InfraDrift, later);
        assert!(!said.running && said.error.is_some());
        assert!(ledger.start(InfraDrift, Person, later).2);
        // Cloudflare retries an alarm that died.
        assert!(ledger.take().is_some());
        assert_eq!(ledger.take(), None);
        assert!(ledger.said(InfraDrift, later).error.is_some());
        assert_eq!(ledger.take(), None);
    }

    #[test]
    fn a_failure_is_kept_until_the_next_run() {
        let mut ledger = Ledger::default();
        ledger.start(InfraDrift, Person, NOW);
        ledger.finish(InfraDrift, unreported(NOW, Some(NOW - 1)));
        assert!(ledger.said(InfraDrift, NOW).error.is_some());
        assert_eq!(ledger.start(InfraDrift, Person, NOW).1.error, None);
        assert_eq!(unreported(NOW, Some(NOW)), None);
        assert!(unreported(NOW, None).is_some());
    }

    #[test]
    fn the_ledger_round_trips_through_storage() -> Result<(), serde_json::Error> {
        let mut ledger = Ledger::default();
        ledger.start(InfraDrift, Person, NOW);
        ledger.finish(InfraDrift, Some("x".into()));
        ledger.start(WorkflowAudit, Person, NOW);
        let text = serde_json::to_string(&ledger)?;
        assert_eq!(serde_json::from_str::<Ledger>(&text)?, ledger);
        Ok(())
    }
}
