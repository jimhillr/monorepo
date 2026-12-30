//! Which side of a game gives a team the better chance of winning the Super
//! Bowl, proven from the axioms of
//! [decision 0027](../../../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md)
//! by adding up every finish. It works in any week and stops on how much work
//! it takes, never on the week. A game still to play ends in a win or a loss,
//! never a tie; ties already played count in the records. No ratings, no betting lines and no simulation.
//!
//! - [`worth`]: what each seed is worth.
//! - [`odds`]: that and each game's chance, from the yearly curve.
//! - [`sum`]: one step of the sum, rounded against the pick.
//! - [`total`]: what a set of finishes comes to.
//! - `position`: the seeds the results so far leave.
//! - `level`: the sum once only strength of victory and of schedule are open.
//! - [`check`]: the checker, which adds a proof up again. No search.
//! - `merge`: the same sum with equal positions added up once, for the
//!   games the tree is too much work for. An end it doesn't add up has the
//!   limit of theorem 5: how often the game can turn a tie on strength.
//! - `search`: finds the proof. Not trusted.

use bear_down_core::{Outcome, Team};

use crate::field::Field;
use crate::tally;

pub mod check;
mod level;
mod merge;
pub mod odds;
mod position;
mod search;
mod spread;
pub mod sum;
#[cfg(test)]
mod tests;
pub mod total;
pub mod worth;

pub use check::{Refusal, Step, check};
pub use odds::Odds;

/// What is proven of a game for a team.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// In every finish the team's seed is the same whoever wins.
    CannotMatter,
    /// Root for this team.
    RootFor(Side),
    /// The axioms don't settle a side. More time wouldn't either.
    NotProven,
    /// The search stopped before it knew.
    OutOfTime,
}

/// A proven side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Side {
    pub team: Team,
    /// Its win never gives the worse seed, in any finish, and in some finish
    /// the better one (theorem 2). Otherwise it rests on the curve (theorems
    /// 3 and 4).
    pub every_finish: bool,
    /// At least how much its win adds to the chance of winning the Super
    /// Bowl, on the curve, in parts of [`sum::WORTH`]. It can be zero or
    /// below when branches ended early on a side right in every finish.
    pub swing: i64,
}

/// Where a branch ends early: at less than this chance, one search after the
/// other. The first is quick and settles most games. What a branch leaves out
/// counts against the side, so a close game needs the later ones, and the
/// last leaves nothing out.
const CUTS: [f64; 6] = [1e-4, 1e-5, 1e-6, 1e-8, 1e-10, 0.0];

/// How far to go for a side that is proven already, for a closer swing: the
/// order of the games on a page reads it.
const CLOSE: f64 = 1e-6;

/// A search that leaves out more than this chance is far from an answer: the
/// next one, which costs several times as much, isn't tried. Early in a season
/// that is every game. It can lose an answer and never makes a wrong one.
const HOPELESS: f64 = 0.5;

/// Enough work for one search, counted in steps and sets of margins.
pub const MOST_WORK: usize = 250_000;

/// How far a search may go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Work {
    /// The most work one search may do.
    pub most: usize,
    /// Whether the merged sum may use the limit of theorem 5 where it
    /// doesn't add an end up.
    pub limit: bool,
}

impl Work {
    /// `most` work with every lemma there is.
    #[must_use]
    pub fn up_to(most: usize) -> Work {
        Work { most, limit: true }
    }
}

/// What is proven of the game at `game` in [`Field::left`] for `team`, with
/// the proof. The answer is the checker's. Each search does at most
/// `work.most` work, and a game they don't settle ends as
/// [`Answer::OutOfTime`]; [`MOST_WORK`] takes up to a few seconds.
#[must_use]
pub fn side(
    field: &Field,
    odds: &Odds,
    team: Team,
    game: usize,
    work: Work,
) -> (Answer, Vec<Step>) {
    let most = work.most;
    let ask = |cut: f64| {
        let found = search::search(field, odds, team, game, cut, most)?;
        let total = check(field, odds, team, game, &found.proof)
            .inspect_err(|refusal| tally::drop_side(team, &field.left[game].id, refusal))
            .ok()?;
        Some((found, total))
    };
    let mut best = (Answer::OutOfTime, Vec::new());
    for cut in CUTS {
        let Some((found, total)) = ask(cut) else {
            break;
        };
        let answer = read(field, game, &total, found.cut);
        // Going on can still show that a side is right in every finish or
        // that the game can't matter, unless some finish says otherwise.
        let could_be_more = match answer {
            Answer::RootFor(side) if side.team == field.left[game].home => {
                !total.away.can_be_better
            }
            Answer::RootFor(_) => !total.home.can_be_better,
            _ => false,
        };
        let go_on = match answer {
            Answer::CannotMatter | Answer::NotProven => false,
            Answer::OutOfTime => found.left_out < HOPELESS,
            Answer::RootFor(_) => cut > CLOSE || could_be_more && found.work <= most / 8,
        };
        best = (answer, found.proof);
        if !(found.cut && go_on) {
            break;
        }
    }
    // The tree goes through every order of results by itself. Where that is
    // too much, equal positions are added up once.
    let allowed = u32::try_from(most).unwrap_or(u32::MAX);
    if best.0 == Answer::OutOfTime
        && let Some(merged) = merge::total(field, odds, team, game, work)
    {
        let answer = read(field, game, &merged.total, !merged.exact);
        if answer != Answer::OutOfTime {
            let step = if work.limit {
                Step::Limited(allowed)
            } else {
                Step::Merged(allowed)
            };
            return (answer, vec![step]);
        }
    }
    best
}

/// What a total says. `cut` is whether a branch of its proof ended early.
fn read(field: &Field, game: usize, total: &total::Total, cut: bool) -> Answer {
    if total.cannot_matter() {
        return Answer::CannotMatter;
    }
    if let Some((outcome, case)) = total.side() {
        let left = &field.left[game];
        return Answer::RootFor(Side {
            team: if outcome == Outcome::HomeWin {
                left.home
            } else {
                left.away
            },
            every_finish: case.every_finish(),
            swing: case.swing(),
        });
    }
    if !cut || total.neither() {
        Answer::NotProven
    } else {
        Answer::OutOfTime
    }
}
