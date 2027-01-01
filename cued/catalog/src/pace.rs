//! Staying inside each source's limits, and stopping when one asks us to.

use serde::{Deserialize, Serialize};

use crate::Source;

/// How long to stay away when a source says "too many" without saying how
/// long.
const DEFAULT_PAUSE: u64 = 60;

/// The longest pause taken from an answer, so one bad header can't switch a
/// source off for good.
const LONGEST_PAUSE: u64 = 24 * 60 * 60;

/// At most `requests` in any `seconds`. The sources count per address, so
/// the caller holds every copy of the app to it together
/// ([`crate::Transport::turn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    pub requests: u32,
    pub seconds: u64,
}

/// Which sources asked us to stay away, and until when, in seconds since
/// 1970. The caller keeps it between requests.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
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
#[serde(default)]
pub(crate) struct Pace {
    /// Ask nothing before this time.
    paused_until: u64,
}

impl Pace {
    /// Says how many seconds to wait before asking again, if any.
    pub fn check(&self, now: u64) -> Result<(), u64> {
        match self.paused_until.checked_sub(now) {
            None | Some(0) => Ok(()),
            Some(seconds) => Err(seconds),
        }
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

    #[test]
    fn a_pause_lasts_as_long_as_the_source_asked() {
        let mut pace = Pace::default();
        assert_eq!(pace.check(100), Ok(()));
        assert_eq!(pace.pause(Some("9"), 100), 9);
        assert_eq!(pace.check(108), Err(1));
        assert_eq!(pace.check(109), Ok(()));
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
