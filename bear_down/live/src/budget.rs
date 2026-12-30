//! The hard daily cap (decision 0015, point 7, as amended 2026-12-23). The
//! account is on Workers Paid: no daily limit, 10 million Worker requests
//! and 1 million Durable Object requests a month included, then billed. The
//! cap holds the worst month, a cap spent every day of 31, under the
//! Cloudflare budget's $5 alert; past it the scoreboard answers "paused
//! until midnight UTC". One client gets only a small share of it
//! (`src/clients.rs`), so no script can spend it for everyone.

use serde::{Deserialize, Serialize};

use crate::time;

/// Requests the live Worker serves in one UTC day.
pub const DAILY_CAP: u32 = 300_000;
/// How often the page asks while a game is on, in seconds.
pub const DEFAULT_PAGE_POLL: u64 = 15;
/// How often the page asks once most of the day's budget is spent.
pub const SLOW_PAGE_POLL: u64 = 60;
/// Share of the cap after which every page slows down, in percent.
pub const SLOW_AFTER_PERCENT: u32 = 80;
/// How often the count is written to storage, in seconds.
pub const SAVE_EVERY: u64 = 60;

/// Requests served so far today, as the Durable Object stores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Budget {
    /// Days since 1970-01-01 (UTC) the count is for.
    pub day: u64,
    pub served: u32,
}

/// What one request may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allowance {
    /// Serve the file; the page asks again in this many seconds while a
    /// game is on.
    Serve { page_poll: u64 },
    /// The cap is spent: answer "paused", ask again at midnight UTC.
    Paused { until_midnight: u64 },
}

impl Budget {
    /// Whether a page with no site pass may still have its first score at
    /// `now`: until [`SLOW_AFTER_PERCENT`] of the cap is spent (cost decision
    /// 0007 point 3), so under attack that door closes and only the checked
    /// one stays.
    #[must_use]
    pub fn open_unchecked(&self, now: u64) -> bool {
        self.day != now / time::DAY || self.served * 100 < DAILY_CAP * SLOW_AFTER_PERCENT
    }

    /// Counts one request at `now` (Unix seconds) and says what it may have.
    /// A paused request is not counted: it is already over the cap.
    pub fn take(&mut self, now: u64) -> Allowance {
        let today = now / time::DAY;
        if self.day != today {
            *self = Self {
                day: today,
                served: 0,
            };
        }
        if self.served >= DAILY_CAP {
            return Allowance::Paused {
                until_midnight: time::until_midnight(now),
            };
        }
        self.served += 1;
        let page_poll = if self.served * 100 >= DAILY_CAP * SLOW_AFTER_PERCENT {
            SLOW_PAGE_POLL
        } else {
            DEFAULT_PAGE_POLL
        };
        Allowance::Serve { page_poll }
    }
}

/// The day's count in the Durable Object's memory, written to storage at
/// most once every [`SAVE_EVERY`] seconds instead of on every read (cost
/// decision 0006 point 4). If the object is evicted between writes the count
/// forgets under a minute of reads, which moves a 300,000 a day ceiling on
/// the bill by next to nothing.
#[derive(Debug, Clone, Copy)]
pub struct Counter {
    budget: Budget,
    saved_at: Option<u64>,
}

impl Counter {
    /// Goes on from the stored count.
    #[must_use]
    pub fn new(stored: Budget) -> Self {
        Self {
            budget: stored,
            saved_at: None,
        }
    }

    /// [`Budget::open_unchecked`] for the count so far.
    #[must_use]
    pub fn open_unchecked(&self, now: u64) -> bool {
        self.budget.open_unchecked(now)
    }

    /// Counts one request at `now` ([`Budget::take`]), and gives the count
    /// to store when a write is due.
    pub fn take(&mut self, now: u64) -> (Allowance, Option<Budget>) {
        let before = self.budget;
        let allowance = self.budget.take(now);
        let due = self.saved_at.is_none_or(|at| now >= at + SAVE_EVERY);
        if !due || self.budget == before {
            return (allowance, None);
        }
        self.saved_at = Some(now);
        (allowance, Some(self.budget))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-06-09 18:00 UTC; any time works.
    const NOW: u64 = 1_781_028_000;

    #[test]
    fn serves_up_to_the_cap_then_pauses_until_midnight() {
        let mut b = Budget::default();
        for _ in 0..DAILY_CAP {
            assert!(matches!(b.take(NOW), Allowance::Serve { .. }));
        }
        assert_eq!(
            b.take(NOW),
            Allowance::Paused {
                until_midnight: time::until_midnight(NOW)
            }
        );
        assert_eq!(b.served, DAILY_CAP);
    }

    #[test]
    fn slows_the_page_down_near_the_cap() {
        let mut b = Budget {
            day: NOW / time::DAY,
            served: DAILY_CAP * SLOW_AFTER_PERCENT / 100 - 2,
        };
        assert_eq!(b.take(NOW), Allowance::Serve { page_poll: 15 });
        assert_eq!(b.take(NOW), Allowance::Serve { page_poll: 60 });
    }

    #[test]
    fn the_unchecked_door_closes_at_80_percent_until_the_next_day() {
        let day = NOW / time::DAY;
        let served = DAILY_CAP * SLOW_AFTER_PERCENT / 100;
        let mut b = Budget {
            day,
            served: served - 1,
        };
        assert!(b.open_unchecked(NOW));
        assert!(matches!(b.take(NOW), Allowance::Serve { .. }));
        assert!(!b.open_unchecked(NOW));
        assert!(!Counter::new(b).open_unchecked(NOW));
        assert!(b.open_unchecked(NOW + time::DAY));
        assert!(Budget::default().open_unchecked(NOW));
    }

    #[test]
    fn a_new_utc_day_starts_from_zero() {
        let mut b = Budget {
            day: NOW / time::DAY,
            served: DAILY_CAP,
        };
        assert!(matches!(b.take(NOW), Allowance::Paused { .. }));
        let tomorrow = NOW + time::until_midnight(NOW);
        assert_eq!(b.take(tomorrow), Allowance::Serve { page_poll: 15 });
        assert_eq!(b.served, 1);
    }

    #[test]
    fn the_count_is_written_at_most_once_a_minute_and_loses_nothing_in_memory() {
        let start = NOW - NOW % time::DAY;
        let mut c = Counter::new(Budget {
            day: start / time::DAY,
            served: 100,
        });
        let mut writes = Vec::new();
        // Ten reads a second for five minutes.
        for call in 0..3_000 {
            let (allowance, write) = c.take(start + call / 10);
            assert!(matches!(allowance, Allowance::Serve { .. }));
            writes.extend(write);
        }
        assert_eq!(writes.len(), 5);
        assert_eq!(writes[0].served, 101, "the first read is written at once");
        assert_eq!(c.budget.served, 3_100);
    }

    #[test]
    fn a_spent_breaker_pauses_and_writes_nothing_more() {
        let mut c = Counter::new(Budget {
            day: NOW / time::DAY,
            served: DAILY_CAP,
        });
        let (allowance, write) = c.take(NOW);
        assert!(matches!(allowance, Allowance::Paused { .. }));
        assert_eq!(write, None);
    }
}
