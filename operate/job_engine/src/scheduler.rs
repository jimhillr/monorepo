//! Pure Durable Object scheduler state machine (`operate/docs/decisions/0003-job-engine.md`).
//!
//! Tracks every registered job, computes the single next alarm timestamp across
//! all `live` jobs (0 Cron Triggers), detects missed schedules, retries a
//! failed start once, and emits alert intents only on state transitions or
//! failures.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::cron::Schedule;

/// Grace window before a late run is flagged as missed (15 minutes).
pub const MISSED_GRACE_MS: i64 = 15 * 60 * 1000;

/// Retry delay after a failed start (2 minutes).
pub const RETRY_DELAY_MS: i64 = 2 * 60 * 1000;

/// Maximum recent run records retained per job in Durable Object storage.
const MAX_HISTORY: usize = 20;

/// A job definition synced from `<project>/jobs/<name>.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JobDef {
    pub name: String,
    pub schedule: String,
    pub timezone: String,
    pub command: String,
    pub timeout_seconds: u64,
    #[serde(default)]
    pub credentials: Vec<String>,
    pub record: String,
    pub notify: String,
    #[serde(default = "default_state")]
    pub state: String,
}

fn default_state() -> String {
    "live".to_string()
}

/// Outcome of one job execution.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Ok,
    Changed,
    Failed,
}

/// JSON record of one completed run (decision 0003).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunRecord {
    pub job: String,
    pub started_at_ms: i64,
    pub ended_at_ms: i64,
    pub verdict: Verdict,
    pub changed: bool,
    pub summary: String,
}

/// Maximum recent alert records retained in Durable Object storage.
const MAX_ALERTS: usize = 50;

/// Alert emitted when a job changes, fails, recovers, or misses its schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Alert {
    pub job: String,
    pub notify: String,
    pub reason: String,
}

/// Persisted alert record with timestamp for `GET /v1/alerts` and watchdog delivery.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlertRecord {
    pub timestamp_ms: i64,
    pub job: String,
    pub notify: String,
    pub reason: String,
}

/// Per-job persisted runtime state inside the `Scheduler` Durable Object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSlot {
    pub def: JobDef,
    pub next_run_ms: Option<i64>,
    pub last_verdict: Option<Verdict>,
    pub consecutive_failures: u32,
    pub retry_pending: bool,
    #[serde(default)]
    pub history: Vec<RunRecord>,
}

/// Persisted state of the `Scheduler` Durable Object.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct State {
    pub jobs: BTreeMap<String, JobSlot>,
    #[serde(default)]
    pub alerts: Vec<AlertRecord>,
}

impl State {
    /// Persists an emitted [`Alert`] in `self.alerts` (bounded by [`MAX_ALERTS`]).
    pub fn record_alert(&mut self, alert: &Alert, timestamp_ms: i64) {
        self.alerts.push(AlertRecord {
            timestamp_ms,
            job: alert.job.clone(),
            notify: alert.notify.clone(),
            reason: alert.reason.clone(),
        });
        if self.alerts.len() > MAX_ALERTS {
            let excess = self.alerts.len() - MAX_ALERTS;
            self.alerts.drain(0..excess);
        }
    }
    /// Syncs the registered job definitions, computing `next_run_ms` for any
    /// new or rescheduled `live` job. Returns validation errors for invalid
    /// cron expressions.
    pub fn sync_jobs(&mut self, defs: Vec<JobDef>, now_ms: i64) -> Vec<String> {
        let mut errors = Vec::new();
        let mut keep = BTreeMap::new();
        for def in defs {
            let next_run_ms = if def.state == "live" {
                match Schedule::parse(&def.schedule) {
                    Ok(sched) => sched.next_after_ms(now_ms),
                    Err(e) => {
                        errors.push(format!("{}: {e}", def.name));
                        continue;
                    }
                }
            } else {
                None
            };
            let name = def.name.clone();
            let slot = match self.jobs.remove(&name) {
                Some(mut existing) => {
                    let schedule_changed =
                        existing.def.schedule != def.schedule || existing.def.state != def.state;
                    existing.def = def;
                    if schedule_changed || existing.next_run_ms.is_none() {
                        existing.next_run_ms = next_run_ms;
                        existing.retry_pending = false;
                    }
                    existing
                }
                None => JobSlot {
                    def,
                    next_run_ms,
                    last_verdict: None,
                    consecutive_failures: 0,
                    retry_pending: false,
                    history: Vec::new(),
                },
            };
            keep.insert(name, slot);
        }
        self.jobs = keep;
        errors
    }

    /// Returns names of all `live` jobs due at `now_ms`, plus any missed-run
    /// alerts when a job is overdue past [`MISSED_GRACE_MS`].
    #[must_use]
    pub fn due_jobs(&self, now_ms: i64) -> (Vec<String>, Vec<Alert>) {
        let mut due = Vec::new();
        let mut alerts = Vec::new();
        for (name, slot) in &self.jobs {
            if slot.def.state != "live" {
                continue;
            }
            if let Some(target) = slot.next_run_ms
                && now_ms >= target
            {
                due.push(name.clone());
                if !slot.retry_pending && now_ms - target > MISSED_GRACE_MS {
                    alerts.push(Alert {
                        job: name.clone(),
                        notify: slot.def.notify.clone(),
                        reason: format!(
                            "missed schedule by {} minute(s)",
                            (now_ms - target) / 60_000
                        ),
                    });
                }
            }
        }
        (due, alerts)
    }

    /// Records the result of running `job_name`, advances `next_run_ms` (or
    /// schedules one retry on first failure), and returns an [`Alert`] if the
    /// outcome changed, failed, or recovered.
    pub fn record_outcome(&mut self, record: RunRecord) -> Option<Alert> {
        let slot = self.jobs.get_mut(&record.job)?;
        let prev = slot.last_verdict;
        let alert = match record.verdict {
            Verdict::Failed => {
                slot.consecutive_failures = slot.consecutive_failures.saturating_add(1);
                Some(Alert {
                    job: record.job.clone(),
                    notify: slot.def.notify.clone(),
                    reason: format!(
                        "failed (attempt {}): {}",
                        slot.consecutive_failures, record.summary
                    ),
                })
            }
            Verdict::Changed => {
                slot.consecutive_failures = 0;
                Some(Alert {
                    job: record.job.clone(),
                    notify: slot.def.notify.clone(),
                    reason: format!("changed: {}", record.summary),
                })
            }
            Verdict::Ok => {
                let recovered = prev == Some(Verdict::Failed);
                slot.consecutive_failures = 0;
                recovered.then(|| Alert {
                    job: record.job.clone(),
                    notify: slot.def.notify.clone(),
                    reason: format!("recovered: {}", record.summary),
                })
            }
        };

        // Retry a failed start once after RETRY_DELAY_MS; otherwise advance to
        // the next cron tick.
        if record.verdict == Verdict::Failed && !slot.retry_pending {
            slot.retry_pending = true;
            slot.next_run_ms = Some(record.ended_at_ms + RETRY_DELAY_MS);
        } else {
            slot.retry_pending = false;
            slot.next_run_ms = if slot.def.state == "live" {
                Schedule::parse(&slot.def.schedule)
                    .ok()
                    .and_then(|s| s.next_after_ms(record.ended_at_ms))
            } else {
                None
            };
        }

        slot.last_verdict = Some(record.verdict);
        slot.history.push(record);
        if slot.history.len() > MAX_HISTORY {
            let excess = slot.history.len() - MAX_HISTORY;
            slot.history.drain(0..excess);
        }
        alert
    }

    /// Earliest `next_run_ms` across all `live` jobs, for `storage.set_alarm`.
    #[must_use]
    pub fn next_alarm_ms(&self) -> Option<i64> {
        self.jobs
            .values()
            .filter(|s| s.def.state == "live")
            .filter_map(|s| s.next_run_ms)
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_def(name: &str, schedule: &str) -> JobDef {
        JobDef {
            name: name.to_string(),
            schedule: schedule.to_string(),
            timezone: "UTC".to_string(),
            command: "health-ping".to_string(),
            timeout_seconds: 60,
            credentials: vec![],
            record: format!("evals-results:jobs/{name}.json"),
            notify: "operate/watchdog".to_string(),
            state: "live".to_string(),
        }
    }

    #[test]
    fn schedules_due_jobs_retries_once_and_alerts_only_on_change_or_failure() {
        let mut st = State::default();
        // 2026-12-16T08:00:00Z
        let t0 = 1_797_408_000_000_i64;
        let errs = st.sync_jobs(vec![sample_def("ping", "0 9 * * *")], t0);
        assert!(errs.is_empty());
        let alarm = st.next_alarm_ms().unwrap();
        assert_eq!(alarm, t0 + 3_600_000);

        // Not due yet at 08:30.
        assert!(st.due_jobs(t0 + 1_800_000).0.is_empty());

        // Due at 09:00 with no missed alert.
        let (due, missed) = st.due_jobs(alarm);
        assert_eq!(due, vec!["ping"]);
        assert!(missed.is_empty());

        // First OK run emits no alert.
        let a1 = st.record_outcome(RunRecord {
            job: "ping".into(),
            started_at_ms: alarm,
            ended_at_ms: alarm + 50,
            verdict: Verdict::Ok,
            changed: false,
            summary: "ok".into(),
        });
        assert!(a1.is_none());

        // Failure emits alert and schedules one retry 2 minutes later.
        let t_fail = st.next_alarm_ms().unwrap();
        let a2 = st.record_outcome(RunRecord {
            job: "ping".into(),
            started_at_ms: t_fail,
            ended_at_ms: t_fail + 50,
            verdict: Verdict::Failed,
            changed: false,
            summary: "HTTP 500".into(),
        });
        assert!(a2.is_some());
        assert_eq!(st.next_alarm_ms(), Some(t_fail + 50 + RETRY_DELAY_MS));

        // Recovery emits alert and advances to next daily tick.
        let t_retry = st.next_alarm_ms().unwrap();
        let a3 = st.record_outcome(RunRecord {
            job: "ping".into(),
            started_at_ms: t_retry,
            ended_at_ms: t_retry + 50,
            verdict: Verdict::Ok,
            changed: false,
            summary: "back online".into(),
        });
        assert!(a3.unwrap().reason.contains("recovered"));
        assert!(st.next_alarm_ms().unwrap() > t_retry + 3_600_000);
    }

    #[test]
    fn flags_missed_schedule_after_grace_window() {
        let mut st = State::default();
        let t0 = 1_797_408_000_000_i64;
        st.sync_jobs(vec![sample_def("ping", "0 9 * * *")], t0);
        let alarm = st.next_alarm_ms().unwrap();
        let late = alarm + MISSED_GRACE_MS + 60_000;
        let (due, missed) = st.due_jobs(late);
        assert_eq!(due, vec!["ping"]);
        assert_eq!(missed.len(), 1);
        assert!(missed[0].reason.contains("missed schedule"));
        st.record_alert(&missed[0], late);
        assert_eq!(st.alerts.len(), 1);
        assert_eq!(st.alerts[0].notify, "operate/watchdog");
        assert_eq!(st.alerts[0].timestamp_ms, late);
    }
}
