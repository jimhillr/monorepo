//! The checker: walks a proof and adds it up again. It takes nothing from
//! the search but the proof: which game to go through next, and what to say
//! where a branch ends (theorems 2 to 4 of
//! [the proof](../../../docs/user/how-we-pick-proof.md)).

use bear_down_core::Team;

use crate::field::Field;
use crate::side::Work;
use crate::side::level;
use crate::side::merge;
use crate::side::odds::Odds;
use crate::side::position::{Position, RESULTS};
use crate::side::total::Total;

/// One step of a proof about one game. The steps of a tree follow each other
/// from its top: after a [`Step::Split`] come the steps below a home win,
/// then those below an away win. No game still to play is a tie (axiom 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Go through both results of this game, by its place in
    /// [`Field::left`].
    Split(u16),
    /// Records alone: the best and the worst seed they leave. True of any
    /// position, so it is also where a proof that stops early ends.
    Records,
    /// The game can't change the seed any more.
    OutOfReach,
    /// Only strength of victory and of schedule are open: add them up.
    Level,
    /// The whole proof in one step: the sum of [`crate::side::merge`] with
    /// at most this much work.
    Merged(u32),
    /// The same, with the limit of theorem 5 for each end that isn't added
    /// up: how often the game can turn its ties on strength around.
    Limited(u32),
}

/// Why a proof proves nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The odds aren't for the games left, or the game isn't one of them.
    WrongGames,
    /// It is the team's own game, which these proofs aren't about.
    OwnGame,
    /// The steps end before every branch does.
    TooShort,
    /// There are steps after the last branch.
    TooLong,
    /// A split on a game that isn't left, already has a result, or is the
    /// one the proof is about.
    CannotSplit(u16),
    /// The game can still change the seed there.
    WithinReach,
    /// A team that can finish level still has a game open there, or there is
    /// too much to add up.
    NotLevel,
    /// The merged sum has more positions than it allows, or isn't the
    /// whole proof.
    TooMuch,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::WrongGames => write!(f, "it is not about a game left"),
            Refusal::OwnGame => write!(f, "it is about the team's own game"),
            Refusal::TooShort => write!(f, "a branch has no end"),
            Refusal::TooLong => write!(f, "it goes on after its last branch"),
            Refusal::CannotSplit(game) => write!(f, "it can't split on game {game}"),
            Refusal::WithinReach => write!(f, "the game can still change the seed"),
            Refusal::NotLevel => write!(f, "more than strength is still open"),
            Refusal::TooMuch => write!(f, "the merged sum is too much work or not alone"),
        }
    }
}

/// What `proof` proves of the game at `game` in [`Field::left`] for `team`.
///
/// # Errors
///
/// When a step isn't allowed where it stands.
pub fn check(
    field: &Field,
    odds: &Odds,
    team: Team,
    game: usize,
    proof: &[Step],
) -> Result<Total, Refusal> {
    if game >= field.left.len() || odds.home.len() != field.left.len() {
        return Err(Refusal::WrongGames);
    }
    if field.left[game].has(team) {
        return Err(Refusal::OwnGame);
    }
    if let &[Step::Merged(most) | Step::Limited(most)] = proof {
        let work = Work {
            most: usize::try_from(most).unwrap_or(usize::MAX),
            limit: matches!(proof, [Step::Limited(_)]),
        };
        let merged = merge::total(field, odds, team, game, work);
        return merged.map(|merged| merged.total).ok_or(Refusal::TooMuch);
    }
    let mut steps = proof.iter();
    let mut position = Position::new(field, team, game);
    let total = walk(&mut steps, &mut position, odds)?;
    match steps.next() {
        None => Ok(total),
        Some(_) => Err(Refusal::TooLong),
    }
}

/// The total below `position`. No branch is longer than the games left,
/// since each split takes one.
fn walk(
    steps: &mut std::slice::Iter<'_, Step>,
    position: &mut Position<'_>,
    odds: &Odds,
) -> Result<Total, Refusal> {
    let races = || RESULTS.map(|outcome| position.race(outcome));
    match steps.next().ok_or(Refusal::TooShort)? {
        Step::Records => {
            let [home, away] = races().map(|race| race.seeds);
            Ok(Total::of(&odds.worth, home, away))
        }
        Step::OutOfReach if position.is_out_of_reach(races()) => Ok(Total::same(&odds.worth)),
        Step::OutOfReach => Err(Refusal::WithinReach),
        Step::Merged(_) | Step::Limited(_) => Err(Refusal::TooMuch),
        Step::Level => level::total(position, odds, level::MOST_SETS, true)
            .map(|(total, _)| total)
            .ok_or(Refusal::NotLevel),
        &Step::Split(place) => {
            let game = usize::from(place);
            if !position.is_open(game) {
                return Err(Refusal::CannotSplit(place));
            }
            let mut below = |outcome| {
                position.give(game, outcome);
                let total = walk(steps, position, odds);
                position.take_back(game);
                total
            };
            let [home, away] = RESULTS;
            let after = [below(home)?, below(away)?];
            Ok(Total::over(&after, odds.home[game]))
        }
    }
}
