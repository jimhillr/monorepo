//! Which of two ledgers is closer to a goal (decision 0025, point 2). A
//! ledger is what [`crate::needs`] says of one goal, so everything compared
//! here has been verified.

use std::cmp::Ordering;

use bear_down_core::Team;

use crate::check;
use crate::claim::{Claim, Given, Says};
use crate::field::{Allowed, DIVISION_SEEDS, Field, Goal};
use crate::numbers::{Needs, State};
use crate::search::prove;

/// How a goal's ledgers are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    /// One rival is enough, as for a playoff spot, so the numbers are
    /// choices and don't add up.
    choices: bool,
    /// It takes winning every game left. A rival that winning out puts
    /// behind is then no longer in the way, so only the losses needed on
    /// top of it count.
    pub win_out: bool,
    /// The team the goal is for. Its own game moves the number against
    /// every rival.
    team: Team,
}

impl Reading {
    pub fn of(field: &Field, team: Team, needs: &Needs) -> Reading {
        Reading {
            choices: needs.goal.seed(field.wild_cards) > DIVISION_SEEDS,
            win_out: needs.wins.is_none() && only_by_winning_out(field, team, needs.goal),
            team,
        }
    }

    /// The bigger of the two playing teams' numbers and their sum, or the
    /// smallest number where one rival is enough. In the team's own game it
    /// is the goal's magic number, the one the page shows: the result takes
    /// from the number against every rival, and those rivals aren't the two
    /// playing. `None` when the search has no numbers, which says nothing
    /// about how far the goal is.
    fn numbers(self, needs: &Needs, playing: [Team; 2]) -> Option<(u32, u32)> {
        if self.choices {
            let least = needs.rivals.iter().map(|&(_, number)| number).min();
            return least.map(|number| (number, 0));
        }
        if playing.contains(&self.team) {
            let shown = needs.rivals.iter().map(|&(_, number)| number).max();
            return shown.map(|number| (number, 0));
        }
        let list = if self.win_out && needs.wins.is_none() {
            &needs.help
        } else {
            &needs.rivals
        };
        if list.is_empty() {
            return None;
        }
        // Another rival's number can move too, but only by which of the
        // teams in a tie the search raised.
        let [a, b] = playing.map(|team| {
            let number = list.iter().find(|&&(rival, _)| rival == team);
            number.map_or(0, |&(_, number)| number)
        });
        Some((a.max(b), a + b))
    }

    /// `Less` when `a` is closer to the goal than `b` after a game between
    /// the teams in `playing`: its state, the wins needed, the bigger of
    /// their two numbers, then the sum of the two.
    pub fn compare(self, a: &Needs, b: &Needs, playing: [Team; 2]) -> Ordering {
        let certain = |needs: &Needs| match needs.state {
            State::Clinched => (0, 0),
            State::Open => (1, needs.wins.unwrap_or(u32::MAX)),
            State::Out => (2, 0),
        };
        certain(a).cmp(&certain(b)).then_with(|| {
            match (self.numbers(a, playing), self.numbers(b, playing)) {
                (Some(a), Some(b)) => a.cmp(&b),
                _ => Ordering::Equal,
            }
        })
    }

    /// Whether a tie leaves the goal as close as the `best` result does. A
    /// tie that leaves no numbers where the best result leaves some says
    /// nothing, so it doesn't.
    pub fn as_much(self, tie: &Needs, best: &Needs, playing: [Team; 2]) -> bool {
        match self.compare(tie, best, playing) {
            Ordering::Less => true,
            Ordering::Equal => {
                self.numbers(tie, playing).is_some() || self.numbers(best, playing).is_none()
            }
            Ordering::Greater => false,
        }
    }

    /// Whether `loser`'s loss is on the way to the goal in `before`, so that a
    /// smaller number against it makes a side. It isn't where one rival is
    /// enough, since each result can leave a number against another rival. Nor
    /// where the goal needs help and winning out already puts `loser` behind:
    /// its loss then matters only once the team drops a game, when its other
    /// results (strength of victory, the teams it beats) weigh as much. In
    /// random finishes those two made 16 of the 21 sides that did worse.
    pub fn on_the_way(self, before: &Needs, loser: Team) -> bool {
        !self.choices
            && (before.wins.is_some() || before.help.iter().any(|&(rival, _)| rival == loser))
    }
}

/// The team in `playing` whose loss takes one off a magic number by itself:
/// the one that has a number in `before`, when the other has none.
pub fn counted(before: &Needs, playing: [Team; 2]) -> Option<Team> {
    let has = |team: Team| before.rivals.iter().any(|&(rival, _)| rival == team);
    match playing.map(has) {
        [true, false] => Some(playing[0]),
        [false, true] => Some(playing[1]),
        _ => None,
    }
}

/// Whether every finish in which `team` drops a game misses `goal`, proven
/// for each game it has left.
fn only_by_winning_out(field: &Field, team: Team, goal: Goal) -> bool {
    field
        .left
        .iter()
        .enumerate()
        .filter(|(_, game)| game.has(team))
        .all(|(index, game)| {
            let mut given = Given::nothing(field);
            let win = Allowed::only(game.win(team));
            given.allowed[index] = Allowed {
                home: !win.home,
                away: !win.away,
                tie: true,
            };
            let claim = Claim {
                team,
                goal,
                says: Says::Out,
                given,
            };
            prove(field, &claim).is_ok_and(|proof| check::claim(field, &claim, &proof.tree).is_ok())
        })
}

/// Whether the goal is safe in this ledger: clinched, or still
/// clinched by the team's own wins whatever anyone else does (Jim,
/// 2026-12-26: "own hands").
pub fn safe(needs: &Needs) -> bool {
    needs.state == State::Clinched || (needs.state == State::Open && needs.wins.is_some())
}

/// The most results of help a goal can need and still be in reach (Jim,
/// 2026-12-26: "and 2 results of help").
const MOST_HELP: u32 = 2;

/// Whether a goal is worth going for: open, and at most [`MOST_HELP`]
/// results from other teams away once the team wins out.
pub fn in_reach(needs: &Needs) -> bool {
    let help: u32 = needs.help.iter().map(|&(_, losses)| losses).sum();
    needs.state == State::Open
        && (needs.wins.is_some() || (!needs.help.is_empty() && help <= MOST_HELP))
}
