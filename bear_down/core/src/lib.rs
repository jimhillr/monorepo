//! The bear_down simulator: data loading, Elo ratings, standings and
//! tiebreakers, Monte Carlo simulation and rooting analysis.
//!
//! This crate does no I/O beyond parsing. The `bear_down_cli` binary downloads
//! the data and writes the results; see `docs/decisions/0001`.

pub mod backtest;
pub mod cries;
pub mod elo;
pub mod error;
pub mod gameday;
pub mod games;
pub mod kickoff;
pub mod live_chance;
pub mod market;
pub mod names;
pub mod nav;
pub mod odds;
pub mod picture;
pub mod race;
pub mod record;
pub mod relevance;
pub mod robust;
pub mod sim;
pub mod standings;
pub mod stats;
pub mod watch;
pub mod words;

pub use elo::{EloParams, Ratings};
pub use error::Error;
pub use games::{Date, Game, GameType, Kickoff, Outcome, Schedule, Score, Season, Week};
pub use race::{Race, Status};
pub use relevance::{Link, Relevance, relevance};
pub use robust::{
    SECOND_OPINION_DIVISOR, SecondOpinion, Setting, flips_under, lean_line, second_opinions,
    turns_around,
};
pub use sim::{
    Cause, Channel, ChannelImpact, Contribution, GameImpact, NEGLIGIBLE_SWING, SimConfig,
    Simulation, Swing, TeamOdds, Tier, simulate, simulate_each, spread_win_probability,
    tier_against,
};
pub use standings::{
    Conference, Division, Procedure, Record, Region, Standings, Step, Team, Tiebreak,
};

/// The Bears' team abbreviation in nflverse data.
pub const BEARS: &str = "CHI";

/// The NFC North teams' abbreviations in nflverse data, Bears first.
pub const NFC_NORTH: [&str; 4] = [BEARS, "DET", "GB", "MIN"];

/// Which version of the prediction model a guide's numbers come from: the
/// day of the last change that moves a published number (the Elo
/// parameters, the betting line's divisor, the market shift, the simulator). Every guide
/// carries it, and the published record of past predictions keeps it with
/// each one (BEAR-016), so a change of method is never hidden. Change it in
/// the PR that changes the numbers.
pub const MODEL_VERSION: &str = "2026-12-14";

/// Whether `team` (an nflverse abbreviation) plays in the NFC North.
pub fn is_nfc_north(team: &str) -> bool {
    NFC_NORTH.contains(&team)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bears_are_in_the_nfc_north() {
        assert!(is_nfc_north(BEARS));
    }

    #[test]
    fn every_division_rival_is_in_the_nfc_north() {
        for team in ["DET", "GB", "MIN"] {
            assert!(is_nfc_north(team), "{team} should be in the NFC North");
        }
    }

    #[test]
    fn other_teams_are_not_in_the_nfc_north() {
        for team in ["KC", "PHI", "chi", "", "CHI "] {
            assert!(
                !is_nfc_north(team),
                "{team:?} should not be in the NFC North"
            );
        }
    }
}
