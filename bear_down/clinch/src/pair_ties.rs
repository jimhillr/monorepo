//! Where a goal hangs on at most one tie of two at a time. Once every team
//! that can finish level with ours has its games fixed, records leave our
//! team up to three questions: does it win its division, does it beat the
//! one other division winner level with it, and, without the division, does
//! it beat the one other team level with it. [`Hangs::of`] reads the answer
//! to the goal for every way the three can go, or gives up when more than
//! two teams are in a tie that counts.

use std::cmp::Ordering;

use bear_down_core::{Division, Outcome, Procedure, Team};

use crate::field::{DIVISION_SEEDS, Goal};
use crate::margin::Open;
use crate::rules::played;

/// How a goal hangs on ties of two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hangs {
    /// The rivals in ties that can go either way: for the division, among
    /// division winners, among the rest. `None` where no tie counts.
    pub rivals: [Option<Team>; 3],
    /// Whether the goal is reached, by which of the three ties our team wins
    /// (bit 0 the division, bit 1 the winners', bit 2 the rest's). A tie
    /// that isn't there is read as won and as lost alike.
    pub reached: [bool; 8],
}

impl Hangs {
    /// `results` is a finish `open` leaves. Every team near ours in its pool
    /// has its games fixed.
    pub fn of(open: Open<'_>, team: Team, goal: Goal, results: &[Outcome]) -> Option<Hangs> {
        let field = open.field;
        let standings = played(field, |index| results[index]);
        let order = |other: Team| standings.record(other).cmp_pct(standings.record(team));
        let own = team.division();
        let count = |division: Division, wanted: Ordering| {
            let teams = division.teams().into_iter();
            teams
                .filter(|&other| other != team && order(other) == wanted)
                .collect::<Vec<Team>>()
        };
        let mut ties = Vec::new();
        let seeds = standings.seeds_traced(
            team.conference(),
            field.wild_cards,
            &mut |_| 0,
            &mut |tie| ties.push(tie),
        );
        // A division's order at our record, when it is the same in every
        // finish still open.
        let certain = |division: Division| {
            ties.iter()
                .filter(|tie| {
                    let first = tie.group.first();
                    tie.procedure == Procedure::Division
                        && first.is_some_and(|&t| {
                            t.division() == division && (t == team || order(t) == Ordering::Equal)
                        })
                })
                .all(|tie| open.settled(&standings, tie))
        };
        let won = |of: Team| seeds.iter().take(DIVISION_SEEDS).any(|&seed| seed == of);

        let (ahead, level) = (count(own, Ordering::Greater), count(own, Ordering::Equal));
        // Whether our team can win, and can lose, its division.
        let (title, division_rival) = if !ahead.is_empty() {
            ((false, true), None)
        } else if level.is_empty() {
            ((true, false), None)
        } else if certain(own) {
            ((won(team), !won(team)), None)
        } else if let [rival] = level[..] {
            ((true, true), Some(rival))
        } else {
            return None;
        };
        let seed = goal.seed(field.wild_cards);
        if goal == Goal::Division {
            let mut reached = [title.0; 8];
            if division_rival.is_some() {
                for (ways, reached) in reached.iter_mut().enumerate() {
                    *reached = ways & 1 != 0;
                }
            }
            return Some(Hangs {
                rivals: [division_rival, None, None],
                reached,
            });
        }

        // The other divisions: winners ahead and level, the rest ahead and
        // level. A level team whose division order isn't certain has no name.
        let (mut winners, mut rest) = ((0, Vec::new()), (0, Vec::new()));
        for division in team.conference().divisions() {
            if division == own {
                continue;
            }
            let ahead = count(division, Ordering::Greater);
            let level = count(division, Ordering::Equal);
            if !ahead.is_empty() {
                winners.0 += 1;
                rest.0 += ahead.len() - 1;
                rest.1.extend(level.into_iter().map(Some));
            } else if level.len() == 1 || certain(division) {
                let (first, others): (Vec<Team>, Vec<Team>) =
                    level.into_iter().partition(|&other| won(other));
                winners.1.extend(first.into_iter().map(Some));
                rest.1.extend(others.into_iter().map(Some));
            } else {
                winners.1.push(None);
                rest.1.extend(level.iter().skip(1).map(|_| None));
            }
        }
        // Without the division: its winner is ahead or level.
        if ahead.is_empty() {
            let others = level.iter().filter(|&&other| {
                Some(other) != division_rival && !(division_rival.is_none() && won(other))
            });
            rest.1.extend(others.copied().map(Some));
        } else {
            rest.0 += ahead.len() - 1;
            rest.1.extend(level.iter().copied().map(Some));
        }

        // The place with the tie won and lost, as whether it reaches the
        // goal, and the rival when it makes a difference.
        let place = |first: usize, level: &[Option<Team>]| {
            let (best, worst) = (first <= seed, first + level.len() <= seed);
            match level {
                _ if best == worst => Some((best, worst, None)),
                [Some(rival)] => Some((best, worst, Some(*rival))),
                _ => None,
            }
        };
        let no_tie = Some((false, false, None));
        let as_winner = if title.0 {
            place(winners.0 + 1, &winners.1)?
        } else {
            no_tie?
        };
        let as_other = if title.1 {
            place(DIVISION_SEEDS + rest.0 + 1, &rest.1)?
        } else {
            no_tie?
        };
        let mut reached = [false; 8];
        for (ways, reached) in reached.iter_mut().enumerate() {
            let wins = |tie: usize| ways & (1 << tie) != 0;
            let has_title = title.0 && (!title.1 || wins(0));
            let (tie, (best, worst, _)) = if has_title {
                (1, as_winner)
            } else {
                (2, as_other)
            };
            *reached = if wins(tie) { best } else { worst };
        }
        Some(Hangs {
            rivals: [division_rival, as_winner.2, as_other.2],
            reached,
        })
    }

    /// Whether a tie that counts in both is against the same team, so that a
    /// won (or lost) tie means the same in each.
    pub fn agrees(&self, other: &Hangs) -> bool {
        self.rivals
            .iter()
            .zip(&other.rivals)
            .all(|(one, two)| one.is_none() || two.is_none() || one == two)
    }

    /// Whether winning a tie never costs our team the goal.
    pub fn monotone(&self) -> bool {
        (0..8).all(|ways: usize| {
            (0..3).all(|tie| !self.reached[ways] || self.reached[ways | (1 << tie)])
        })
    }
}
