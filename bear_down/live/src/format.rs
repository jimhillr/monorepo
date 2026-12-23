//! `bear-down-live/1`, the only shape the page ever sees
//! ([docs/live-format.md](../../docs/live-format.md)). A source adapter
//! turns a vendor's reply into [`Game`]s; the Durable Object wraps them in a
//! [`Scoreboard`].

use serde::{Deserialize, Serialize};

/// The format's name, written into every file.
pub const FORMAT: &str = "bear-down-live/1";

/// Where a game stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameState {
    Scheduled,
    InProgress,
    Halftime,
    /// Final only when the source says so (decision 0015, point 6).
    Final,
    /// Postponed, suspended or cancelled: no score to show.
    Off,
}

impl GameState {
    /// The game is being played (or is at halftime).
    #[must_use]
    pub fn is_on(self) -> bool {
        matches!(self, Self::InProgress | Self::Halftime)
    }
}

/// What the second source says about a final.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FinalCheck {
    /// Not final, or no second source has answered yet.
    #[default]
    Unchecked,
    /// Both sources say final with the same score.
    Confirmed,
    /// The second source disagrees: the page says "Final, being checked"
    /// and the simulation waits.
    Disputed,
}

/// One game, in our words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    /// The nflverse `game_id` (`2026_14_CHI_GB`), so the page can join it
    /// to the guide.
    pub id: String,
    pub state: GameState,
    /// Kickoff, RFC 3339 UTC.
    pub kickoff: String,
    pub away: String,
    pub home: String,
    pub away_score: u16,
    pub home_score: u16,
    /// 1 to 4, 5 and up for overtime; 0 before kickoff.
    pub period: u8,
    /// Game clock in the period (`"4:12"`), empty when it isn't running.
    #[serde(default)]
    pub clock: String,
    /// Team with the ball, empty when unknown.
    #[serde(default)]
    pub possession: String,
    /// When the source last changed this game, RFC 3339 UTC.
    pub changed_at: String,
    #[serde(default)]
    pub final_check: FinalCheck,
}

/// What the file as a whole is saying.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedState {
    /// A game is on and the scores are current.
    Live,
    /// No game is on; scores are the last ones fetched.
    Idle,
    /// The day's request cap is spent: the page falls back to the kickoff
    /// clock until `next_poll_seconds` (midnight UTC).
    Paused,
    /// No source is switched on (the self-hosted seat: the page keeps its
    /// kickoff clock).
    NoSource,
    /// The last fetch failed; scores are as old as `fetched_at` says.
    Stale,
}

/// The whole file at `/live/scoreboard.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scoreboard {
    pub format: String,
    pub state: FeedState,
    /// Which seat the scores came from, named on the page.
    pub source: String,
    /// When we last fetched from it successfully, RFC 3339 UTC; empty if
    /// never.
    pub fetched_at: String,
    /// When the page should ask again.
    pub next_poll_seconds: u64,
    /// Whether the page may have the file pushed (`src/push.rs`); set as it
    /// is served, never stored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push: Option<crate::push::Offer>,
    pub games: Vec<Game>,
}

impl Scoreboard {
    /// An empty file for a feed with nothing to show yet.
    #[must_use]
    pub fn empty(state: FeedState, source: &str) -> Self {
        Self {
            format: FORMAT.into(),
            state,
            source: source.into(),
            fetched_at: String::new(),
            next_poll_seconds: crate::budget::DEFAULT_PAGE_POLL,
            push: None,
            games: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fixture_is_the_format() {
        let board: Scoreboard =
            serde_json::from_str(include_str!("../fixtures/sunday-in-progress.json"))
                .unwrap_or_else(|e| panic!("fixture: {e}"));
        assert_eq!(board.format, FORMAT);
        assert!(board.games.iter().any(|g| g.state.is_on()));
        assert!(board.games.iter().any(|g| g.state == GameState::Final));
    }

    #[test]
    fn states_are_snake_case() {
        let json = serde_json::to_string(&FeedState::NoSource).unwrap_or_default();
        assert_eq!(json, "\"no_source\"");
        let json = serde_json::to_string(&GameState::InProgress).unwrap_or_default();
        assert_eq!(json, "\"in_progress\"");
    }
}
