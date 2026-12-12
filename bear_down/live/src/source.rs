//! Score sources, one adapter per seat behind one trait (the
//! [vendor standard](../../../reliability/docs/vendor-redundancy.md)). An
//! adapter says where to fetch and how to turn the reply into our
//! [`Game`]s; the Durable Object does the fetching, so adapters stay plain
//! Rust that `cargo test` checks against recorded replies.
//!
//! Only the fixture seat exists so far. A vendor seat is added only once
//! Jim signs off that vendor (`bear_down` decision 0015,
//! `issues/live-scores-service.md`).

use std::fmt;

use crate::format::{Game, Scoreboard};

/// Why an adapter couldn't read a reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceError(pub String);

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One score source.
pub trait Source {
    /// The name the page shows ("from ...").
    fn seat(&self) -> &'static str;
    /// The URL to GET, or `None` when the reply is built in (fixtures).
    fn url(&self) -> Option<String>;
    /// The reply to use when [`Source::url`] is `None`.
    fn built_in(&self) -> &'static str {
        ""
    }
    /// Seconds between polls while a game is on: at least what the
    /// source's free plan allows, with room for a retry.
    fn poll_seconds(&self) -> u64 {
        crate::schedule::POLL_SECONDS
    }
    /// Turns the source's reply into our games.
    ///
    /// # Errors
    ///
    /// When the reply isn't in the shape the adapter knows, so the feed
    /// goes `stale` instead of showing a wrong score.
    fn parse(&self, body: &str) -> Result<Vec<Game>, SourceError>;
}

/// The recorded Sunday in `fixtures/`, already in our format. For
/// `wrangler dev`, the load eval and tests; never a production seat.
pub struct Fixture;

impl Source for Fixture {
    fn seat(&self) -> &'static str {
        "fixture"
    }

    fn url(&self) -> Option<String> {
        None
    }

    fn built_in(&self) -> &'static str {
        include_str!("../fixtures/sunday-in-progress.json")
    }

    fn parse(&self, body: &str) -> Result<Vec<Game>, SourceError> {
        serde_json::from_str::<Scoreboard>(body)
            .map(|board| board.games)
            .map_err(|e| SourceError(format!("fixture: {e}")))
    }
}

/// The seat the `SOURCE` var names, or `None` for `"none"` or anything
/// unknown (the self-hosted seat: no live scores).
#[must_use]
pub fn named(name: &str) -> Option<Box<dyn Source>> {
    match name {
        "fixture" => Some(Box::new(Fixture)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fixture_seat_reads_its_own_reply() {
        let seat = named("fixture").unwrap_or_else(|| panic!("fixture seat"));
        assert_eq!(seat.url(), None);
        let games = seat
            .parse(seat.built_in())
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(games.len(), 4);
    }

    #[test]
    fn a_bad_reply_is_an_error_not_a_score() {
        assert!(Fixture.parse("<html>blocked</html>").is_err());
    }

    #[test]
    fn unknown_and_none_mean_no_source() {
        assert!(named("none").is_none());
        assert!(named("espn").is_none());
    }
}
