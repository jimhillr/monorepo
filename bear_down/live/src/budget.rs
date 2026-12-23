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

/// Requests served so far today. Kept in the Durable Object's storage.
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
}
