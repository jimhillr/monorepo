//! A trial, not a proof and not part of the picks: can a team's seed
//! chances over **every finish of a whole season** be added up exactly, in
//! parts that share nothing and so can run on many machines at once?
//! ([The plan](../../docs/plans/2026-12-whole-season-in-parts.md) has what
//! it found.) Nothing here plays a season out at random.
//!
//! The split follows the schedule:
//!
//! 1. [`part`]: one part for each way the 16 single games between the two
//!    pairs of divisions can go, and each number of wins our team can end
//!    on. The two pairs are then independent.
//! 2. [`pair`]: a pair is added up over the 16 games between its two
//!    divisions, which are then independent.
//! 3. [`division`]: a division is added up over its own games.
//! 4. [`seed`]: across divisions the league only ever compares one team
//!    from each, so a division shows the rest of the sum a few small things
//!    ([`key`]) and not its whole finish.
//!
//! What it works out: every step inside a division up to conference
//! record, and head to head and conference record between divisions, for
//! ties of any size. What it leaves open, as a best and a worst seed:
//! common games between divisions, strength of victory and what follows,
//! and a second team of another division waiting behind one that got a
//! wild card.

pub mod division;
pub mod key;
pub mod league;
pub mod order;
pub mod pair;
pub mod part;
pub mod seed;
#[cfg(test)]
mod tests;

use bear_down_core::{Outcome, Season, Team};

pub use league::{Fixture, League, Shape};
pub use part::{Sum, Whole, Work};

/// The regular season's games. A played game has the chance 1 or 0, and
/// `chance` gives the home team's for one still to play. `None` when a team
/// isn't one or a game ended tied: the sum counts wins only.
pub fn fixtures(season: &Season<'_>, chance: impl Fn(Team, Team) -> f64) -> Option<Vec<Fixture>> {
    season
        .regular_season()
        .map(|game| {
            let home = Team::from_abbr(&game.home_team)?;
            let away = Team::from_abbr(&game.away_team)?;
            let chance = match game.outcome() {
                Some(Outcome::HomeWin) => 1.0,
                Some(Outcome::AwayWin) => 0.0,
                Some(Outcome::Tie) => return None,
                None => chance(home, away),
            };
            Some(Fixture { home, away, chance })
        })
        .collect()
}
