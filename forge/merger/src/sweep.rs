//! The reviewer bot's fallback sweep (`forge/reviewer`, its `sweep` RPC method).
//!
//! The reviewer runs on GitHub webhooks and has no cron of its own (forge
//! decision 0008), so a missed delivery left a PR unreviewed until its next
//! event. The merger's 2-minute cron calls the sweep over a service binding
//! every [`SWEEP_EVERY_MINUTES`] minutes, so a missed webhook costs at most
//! that long (Jim, 2026-12-08: reconcile in case a hook is missed).

/// How often, in minutes, the merger asks the reviewer to sweep.
pub const SWEEP_EVERY_MINUTES: u64 = 10;

/// Whether the cron run that starts at `minute` (minutes since the epoch)
/// should call the sweep.
#[must_use]
pub fn due(minute: u64) -> bool {
    minute.is_multiple_of(SWEEP_EVERY_MINUTES)
}

/// The minute since the epoch of a cron run's scheduled time (milliseconds),
/// so a slow run doesn't drift into the next minute.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn minute_of(scheduled_ms: f64) -> u64 {
    (scheduled_ms.max(0.0) / 60_000.0).floor() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_scheduled_at_minute_ten_is_minute_ten() {
        assert_eq!(minute_of(600_000.0), 10);
        assert_eq!(minute_of(659_999.0), 10);
        assert!(due(minute_of(600_000.0)));
        assert_eq!(minute_of(-5.0), 0);
    }

    #[test]
    fn sweeps_once_every_ten_minutes_of_the_two_minute_cron() {
        let runs: Vec<u64> = (0..60).step_by(2).filter(|m| due(*m)).collect();
        assert_eq!(runs, vec![0, 10, 20, 30, 40, 50]);
    }
}
