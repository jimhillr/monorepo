//! Staying inside each source's limits, and stopping when one asks us to.

use serde::{Deserialize, Serialize};

use crate::Source;

/// How long to stay away when a source says "too many" without saying how
/// long.
const DEFAULT_PAUSE: u64 = 60;

/// The longest pause taken from an answer, so one bad header can't switch a
/// source off for good.
const LONGEST_PAUSE: u64 = 24 * 60 * 60;

/// What was asked of each source lately. The caller keeps it between
/// searches and shares it across every copy of the app, since the sources
/// count per address. Times are seconds since 1970.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paces {
    tvmaze: Pace,
    wikidata: Pace,
}

impl Paces {
    pub(crate) fn of(&mut self, source: Source) -> &mut Pace {
        match source {
            Source::Tvmaze => &mut self.tvmaze,
            Source::Wikidata => &mut self.wikidata,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pace {
    /// Ask nothing before this time.
    paused_until: u64,
    /// When each recent request was sent, oldest first.
    sent: Vec<u64>,
}

/// At most `requests` in any `seconds`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limit {
    pub requests: usize,
    pub seconds: u64,
}

impl Pace {
    /// Counts a request about to be sent, or says how many seconds to wait
    /// before asking again.
    pub fn take(&mut self, limit: Limit, now: u64) -> Result<(), u64> {
        if now < self.paused_until {
            return Err(self.paused_until - now);
        }
        self.sent.retain(|sent| now < sent + limit.seconds);
        if self.sent.len() >= limit.requests {
            let oldest = self.sent.first().copied().unwrap_or(now);
            return Err((oldest + limit.seconds).saturating_sub(now).max(1));
        }
        self.sent.push(now);
        Ok(())
    }

    /// The source asked us to stop. Gives the seconds to stay away.
    pub fn pause(&mut self, retry_after: Option<&str>, now: u64) -> u64 {
        // `Retry-After` may also be a date. Neither source sends one, and
        // the default pause covers it.
        let seconds = retry_after
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(DEFAULT_PAUSE)
            .clamp(1, LONGEST_PAUSE);
        self.paused_until = self.paused_until.max(now + seconds);
        self.paused_until - now
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: Limit = Limit {
        requests: 2,
        seconds: 10,
    };

    #[test]
    fn requests_past_the_limit_wait_for_the_oldest_to_age_out() {
        let mut pace = Pace::default();
        assert_eq!(pace.take(LIMIT, 100), Ok(()));
        assert_eq!(pace.take(LIMIT, 104), Ok(()));
        assert_eq!(pace.take(LIMIT, 105), Err(5));
        assert_eq!(pace.take(LIMIT, 110), Ok(()));
        assert_eq!(pace.take(LIMIT, 110), Err(4));
    }

    #[test]
    fn a_pause_lasts_as_long_as_the_source_asked() {
        let mut pace = Pace::default();
        assert_eq!(pace.pause(Some("9"), 100), 9);
        assert_eq!(pace.take(LIMIT, 108), Err(1));
        assert_eq!(pace.take(LIMIT, 109), Ok(()));
    }

    #[test]
    fn a_pause_with_no_usable_time_lasts_a_minute_and_none_lasts_for_good() {
        for unclear in [None, Some("soon"), Some("-4")] {
            assert_eq!(Pace::default().pause(unclear, 100), DEFAULT_PAUSE);
        }
        let far = Some("99999999999999");
        assert_eq!(Pace::default().pause(far, 100), LONGEST_PAUSE);
    }

    #[test]
    fn a_shorter_pause_never_cuts_a_longer_one() {
        let mut pace = Pace::default();
        pace.pause(Some("60"), 100);
        assert_eq!(pace.pause(Some("5"), 110), 50);
    }
}
