//! Every way to clinch: all the smallest lists of results, over every game
//! left, that settle a goal for a team (Jim, 2026-12-27: "we really should
//! express the full possibility set").
//!
//! The search asks for a finish in which the team misses. Any list that
//! clinches has to rule that finish out, so it names another result for one
//! of the finish's games: each of those is tried in turn, until no such
//! finish is left. Nothing is guessed at, so the lists are complete, but for
//! two kinds: lists that only a tie game makes, and lists that pin down the
//! games strength of victory rests on. [`Ways::maybe`] has the lists after
//! which that tiebreaker can still go either way.

use std::collections::{BTreeMap, HashSet};

use bear_down_core::{Outcome, Step, Team};

use crate::certificate::{Leaf, Node};
use crate::check;
use crate::claim::Given;
use crate::field::{Allowed, Field, Goal};
use crate::margin::Open;
use crate::numbers::State;
use crate::rules::{OUTCOMES, Value, played, value};
use crate::search::{Finish, miss_but_for_strength, miss_with_strength_open};
use crate::tally;
use crate::verify::needs;
use crate::week::{Result, certificate, given};

/// The most lists one goal's search may try. Goals in reach from week 16 on
/// need a few dozen.
const MOST_TRIED: usize = 1_500;

/// The most ways worth listing for one goal. With more, a list would hide
/// more than it says.
pub const MOST_WAYS: usize = 12;

/// The finishes played out to see that a list in [`Ways::maybe`] can reach
/// the goal.
const ROLLS: u32 = 400;

/// All the ways to one goal.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ways {
    /// Each list clinches whatever else happens, and none contains another.
    /// Fewest results first, then the most of the team's own.
    pub sure: Vec<Way>,
    /// Lists after which only strength of victory (or a later tiebreaker)
    /// can still cost the team the goal, each shown to reach it in a finish.
    pub maybe: Vec<Vec<Result>>,
}

/// One way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Way {
    /// In schedule order.
    pub results: Vec<Result>,
    pub reason: Reason,
}

/// Why a list is enough, read off its certificate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Records alone.
    Records,
    /// At worst the team finishes level with this one rival and wins the tie
    /// at this step.
    Tie(Team, Step),
    /// More than one tiebreaker.
    Several,
}

/// Every way `team` can clinch `goal`, or `None` when there are too many to
/// list, or one of them wasn't verified: then the lists wouldn't be all.
pub fn every_way(field: &Field, team: Team, goal: Goal) -> Option<Ways> {
    let mut sure = lists(field, |given| {
        miss_with_strength_open(field, team, goal, given)
    })?;
    let hoped = lists(field, |given| {
        miss_but_for_strength(field, team, goal, given)
    })
    .unwrap_or_default();
    // Where strength of victory can no longer go the other way, the list is
    // enough, and any longer list that holds it isn't needed.
    let (settled, hoped): (Vec<_>, Vec<_>) = hoped
        .into_iter()
        .filter(|results| !sure.contains(results))
        .partition(|results| certificate(field, team, goal, results).is_some());
    sure.retain(|results| {
        !settled
            .iter()
            .any(|short| short.iter().all(|r| results.contains(r)))
    });
    sure.extend(settled);
    if sure.len() > MOST_WAYS {
        return None;
    }
    let mut ways = Ways::default();
    for results in &sure {
        let fact = certificate(field, team, goal, results)?;
        let checked = check::fact(field, team, goal, &fact);
        tally::count(team, goal, &fact.kind, &checked);
        checked.ok()?;
        let reason = reason(field, team, results, fact.trees.first()?)?;
        ways.sure.push(Way {
            results: results.clone(),
            reason,
        });
    }
    ways.maybe = hoped
        .into_iter()
        .filter(|results| reaches_it(field, team, goal, results))
        .collect();
    let own = |results: &[Result]| results.iter().filter(|r| r.winner == team).count();
    let order = |results: &[Result]| {
        let games: Vec<usize> = results.iter().map(|r| r.game).collect();
        (results.len(), usize::MAX - own(results), games)
    };
    ways.sure.sort_by_key(|way| order(&way.results));
    ways.maybe.sort_by_key(|results| order(results));
    Some(ways)
}

/// The smallest lists of wins under which `miss` finds no finish, or `None`
/// when there are more than [`MOST_WAYS`] or the search gave up.
fn lists(field: &Field, miss: impl Fn(&Given) -> Option<Finish>) -> Option<Vec<Vec<Result>>> {
    type Picked = BTreeMap<usize, Team>;
    let results = |picked: &Picked| -> Vec<Result> {
        picked
            .iter()
            .map(|(&game, &winner)| Result {
                game,
                winner,
                or_tie: false,
            })
            .collect()
    };
    let mut found: Vec<Picked> = Vec::new();
    let mut tried: HashSet<Picked> = HashSet::new();
    let mut open = vec![Picked::new()];
    // Shorter lists first, so a list that holds a known one is never needed.
    while !open.is_empty() {
        let mut longer = Vec::new();
        for picked in open {
            let holds = |known: &Picked| known.iter().all(|(g, w)| picked.get(g) == Some(w));
            if found.iter().any(holds) || !tried.insert(picked.clone()) {
                continue;
            }
            if tried.len() > MOST_TRIED {
                return None;
            }
            let Some(finish) = miss(&given(field, &results(&picked))?) else {
                found.push(picked);
                if found.len() > MOST_WAYS {
                    return None;
                }
                continue;
            };
            if finish.unsure {
                return None;
            }
            for (index, outcome) in finish.fixed.iter().enumerate() {
                let (Some(outcome), false) = (outcome, picked.contains_key(&index)) else {
                    continue;
                };
                let game = &field.left[index];
                for winner in [game.home, game.away] {
                    if game.win(winner) != *outcome {
                        let mut next = picked.clone();
                        next.insert(index, winner);
                        longer.push(next);
                    }
                }
            }
        }
        open = longer;
    }
    Some(found.iter().map(results).collect())
}

/// Whether some finish with `results` reaches the goal.
fn reaches_it(field: &Field, team: Team, goal: Goal, results: &[Result]) -> bool {
    let mut dice: u64 = 88_172_645_463_325_252;
    (0..ROLLS).any(|_| {
        let mut finish: Vec<Outcome> = Vec::with_capacity(field.left.len());
        for _ in &field.left {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            finish.push(if dice >> 63 == 0 {
                Outcome::HomeWin
            } else {
                Outcome::AwayWin
            });
        }
        for result in results {
            finish[result.game] = field.left[result.game].win(result.winner);
        }
        value(field, team, goal, &finish) == Some(Value::In)
    })
}

/// What the leaves of a certificate's tree rest on.
fn reason(field: &Field, team: Team, results: &[Result], tree: &Node) -> Option<Reason> {
    let mut ties = Vec::new();
    let mut allowed = given(field, results)?.allowed;
    ties_won(field, team, tree, &mut allowed, &mut ties);
    Some(match ties.split_first() {
        None => Reason::Records,
        Some((Some((rival, step)), rest)) if rest.iter().all(|t| *t == Some((*rival, *step))) => {
            Reason::Tie(*rival, *step)
        }
        Some(_) => Reason::Several,
    })
}

/// Collects every tie `team` is in at the settled and margin leaves under `node`: the
/// one rival and the step that beats it in every finish, or `None` for any
/// other kind.
fn ties_won(
    field: &Field,
    team: Team,
    node: &Node,
    allowed: &mut [Allowed],
    ties: &mut Vec<Option<(Team, Step)>>,
) {
    let mut with = |game: usize, outcome: Outcome, then: &Node| {
        let was = allowed[game];
        allowed[game] = Allowed::only(outcome);
        ties_won(field, team, then, allowed, ties);
        allowed[game] = was;
    };
    match node {
        Node::Own { game, result, then } => with(*game, *result, then),
        Node::Split { game, branches } => {
            for (outcome, branch) in OUTCOMES.into_iter().zip(branches) {
                if let Some(branch) = branch {
                    with(*game, outcome, branch);
                }
            }
        }
        Node::Leaf(Leaf::Settled | Leaf::Margin) => {
            let standings = played(field, |index| {
                let mut left = OUTCOMES.into_iter().filter(|&o| allowed[index].allows(o));
                left.next().unwrap_or(Outcome::Tie)
            });
            let conference = team.conference();
            standings.seeds_traced(conference, field.wild_cards, &mut |_| 0, &mut |tie| {
                if !tie.group.contains(&team) {
                    return;
                }
                let rival = tie.group.iter().copied().find(|&other| other != team);
                let alone = tie.group.len() == 2 && tie.kept == [team];
                let open = Open { field, allowed };
                ties.push(match (rival, tie.step) {
                    (Some(rival), Some(step)) if alone && open.settled(&standings, &tie) => {
                        Some((rival, step))
                    }
                    _ => None,
                });
            });
        }
        Node::Leaf(
            Leaf::Records | Leaf::Capped(_) | Leaf::Untouched | Leaf::Shift | Leaf::OwnGame,
        ) => {}
    }
}

/// Whether `results` clinch `goal` for `team`, by a proof the checker
/// accepted.
pub fn clinches(field: &Field, team: Team, goal: Goal, results: &[Result]) -> bool {
    let Some(fact) = certificate(field, team, goal, results) else {
        return false;
    };
    let checked = check::fact(field, team, goal, &fact);
    tally::count(team, goal, &fact.kind, &checked);
    checked.is_ok()
}

/// The teams `team` still plays, a win over whom clinches `goal` whatever
/// else happens.
pub fn enough_alone(field: &Field, team: Team, goal: Goal) -> Vec<Team> {
    let own = field.left.iter().enumerate().filter(|(_, g)| g.has(team));
    own.filter(|&(game, _)| {
        let win = Result {
            game,
            winner: team,
            or_tie: false,
        };
        clinches(field, team, goal, &[win])
    })
    .map(|(_, game)| game.opponent(team))
    .collect()
}

/// How much one win over `rival` takes off `number`, the magic number
/// against it for `goal`: 2 as a win and a loss, and 1 more when that game
/// also settles who wins a tie. `None` when they don't meet again or the
/// number after it isn't known.
pub fn one_win_takes_off(
    field: &Field,
    team: Team,
    goal: Goal,
    (rival, number): (Team, u32),
) -> Option<u32> {
    let mut left = field.left.iter();
    let game = left.position(|game| game.has(team) && game.has(rival))?;
    let after = needs(&field.with_win(game, team)?, team, goal);
    if after.state != State::Clinched && after.rivals.is_empty() {
        return None;
    }
    let mut rivals = after.rivals.iter();
    let then = rivals.find(|&&(other, _)| other == rival);
    number.checked_sub(then.map_or(0, |&(_, then)| then))
}
