//! Score sources, one adapter per seat behind one trait (the
//! [vendor standard](../../../reliability/docs/vendor-redundancy.md)). An
//! adapter says where to fetch and how to turn the reply into our
//! [`Game`]s; the Durable Object does the fetching, so adapters stay plain
//! Rust that `cargo test` checks against recorded replies.
//!
//! Seats: the fixture, and BALLDONTLIE (signed off by Jim on 2026-12-12,
//! decision 0015). A vendor seat is added only once Jim signs it off, and
//! only when its own terms allow our use.

use std::fmt;

pub use crate::balldontlie::BallDontLie;
use crate::format::{Game, Scoreboard};
use crate::reply_check::Reading;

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
    /// The URL to GET at `now` (Unix seconds), or `None` when the reply is
    /// built in (fixtures).
    fn url(&self, now: u64) -> Option<String>;
    /// Headers to send, such as a key. Never logged.
    fn headers(&self) -> Vec<(&'static str, String)> {
        vec![]
    }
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
    /// Each game of the reply with the seat's own words for it, to check
    /// what [`Source::parse`] made of them (`src/reply_check.rs`). Empty for
    /// a seat already in our format.
    ///
    /// # Errors
    ///
    /// As [`Source::parse`].
    fn readings(&self, _body: &str) -> Result<Vec<Reading>, SourceError> {
        Ok(vec![])
    }
}

/// The recorded Sunday in `fixtures/`, already in our format. For
/// `wrangler dev`, the load eval and tests; never a production seat.
pub struct Fixture;

impl Source for Fixture {
    fn seat(&self) -> &'static str {
        "fixture"
    }

    fn url(&self, _now: u64) -> Option<String> {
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

/// The seat the `SOURCE` var names, with its key if it needs one, or
/// `None` for `"none"`, anything unknown or a keyed seat without its key
/// (the self-hosted seat: no live scores).
#[must_use]
pub fn named(name: &str, key: Option<String>) -> Option<Box<dyn Source>> {
    match name {
        "fixture" => Some(Box::new(Fixture)),
        "balldontlie" => key
            .filter(|k| !k.is_empty())
            .map(|key| Box::new(BallDontLie { key }) as Box<dyn Source>),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fixture_seat_reads_its_own_reply() {
        let seat = named("fixture", None).unwrap_or_else(|| panic!("fixture seat"));
        assert_eq!(seat.url(0), None);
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
        assert!(named("none", None).is_none());
        assert!(named("espn", Some("k".into())).is_none());
        assert!(named("balldontlie", None).is_none());
        assert!(named("balldontlie", Some(String::new())).is_none());
        assert!(named("balldontlie", Some("k".into())).is_some());
    }
}
