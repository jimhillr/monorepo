//! What is guaranteed in a season: who has clinched, who is out and what a
//! team still needs, from the results, the games left and the NFL's
//! tiebreakers, with no ratings, odds or simulation (BEAR-024, decisions
//! 0024 and 0026).
//!
//! Every answer carries a certificate, and only a verified answer is
//! published:
//!
//! - [`field`]: the results so far and the games left.
//! - [`rules`]: the few rules every proof rests on.
//! - [`margin`]: strength of victory and of schedule while games are left,
//!   as exact ranges.
//! - [`claim`]: what each published fact means, as claims about every
//!   finish.
//! - [`certificate`]: the proof of such a claim, a tree whose steps name
//!   their lemmas.
//! - [`check`]: the checker. No search, and the only part that has to be
//!   right.
//! - [`search`], [`numbers`], [`week`]: the search for answers and their
//!   proofs. Clever, and not trusted.
//! - [`ledger`], [`moves`]: the ledgers after each result of a game, and the
//!   side that makes. Built from verified answers only.
//! - [`pair`]: claims about pairs of finishes that differ in one game, and
//!   their checker. Like [`check`], no search.
//! - [`pair_search`], [`pair_sample`]: finds their proofs and the finishes that break them.
//!   Not trusted.
//! - [`stake`]: what a game can do to a goal: nothing, help on one side, or
//!   depend on other games.
//! - [`strength`]: what a game does to strength of victory against a rival.
//! - [`level`]: whether strength of victory can end exactly level, and what
//!   strength of schedule then says.
//! - [`ways`]: every smallest list of results that clinches, each proven
//!   the same way.
//! - [`curve`]: how likely each game left is to go either way, from the
//!   records alone.
//! - [`meet`]: whether two teams can meet in the playoffs, as pairs of seeds,
//!   each with a finish the standings code checks.
//! - [`side`]: which side of a game gives the better chance of winning the
//!   Super Bowl, proven from the axioms of decision 0027, with a checker of
//!   its own.
//! - [`swing`]: what each game of an early week does to every team's seeds.
//!   An estimate, not a proof, and no published answer reads it.
//! - [`version`]: which version of the picks is in use.
//! - [`verify`]: runs the search, checks it and keeps what verified.
//! - [`tally`]: how much was verified and what was dropped.
//!
//! It depends only on `bear_down/core`, and it isn't in `core` because
//! every change there makes a new inputs key and so a new odds computation
//! (decision 0019), and nothing here moves an odd.

#[cfg(test)]
mod caps_tests;
pub mod certificate;
pub mod check;
pub mod claim;
pub mod curve;
#[cfg(test)]
mod curve_tests;
pub mod field;
pub mod ledger;
pub mod meet;
#[cfg(test)]
mod meet_tests;
pub mod moves;
#[cfg(test)]
mod moves_tests;
pub mod numbers;
pub mod pair;
pub mod pair_sample;
pub mod pair_search;
mod pair_ties;
pub mod rules;
pub mod search;
#[cfg(test)]
mod seed_range_tests;
pub mod side;
pub mod stake;
#[cfg(test)]
mod stake_tests;
pub mod strength;
pub mod strength_range;
#[cfg(test)]
mod strength_range_tests;
pub mod swing;
pub mod tally;
#[cfg(test)]
mod tests;
pub mod tight;
#[cfg(test)]
mod tight_tests;
#[cfg(kani)]
mod verification;
pub mod verify;
pub mod version;
pub mod ways;
pub mod week;

pub mod level;
#[cfg(test)]
mod level_tests;
pub mod margin;
#[cfg(test)]
mod margin_tests;

pub use field::{Field, FieldError, Goal};
pub use numbers::{Needs, State};
pub use verify::{needs, needs_and_limits, possible_seeds, state};
