//! Strength of victory and of schedule, worked out while games are left
//! (exact-3): Jim's case, real clinches that rested on them, the ranges
//! against the standings code, and certificates broken on purpose.

use std::cmp::Ordering;

use bear_down_core::{Outcome, Schedule, Standings, Step, Team};

use crate::certificate::{Leaf, Node};
use crate::check::{self, Refusal};
use crate::claim::{Claim, Given, Says, claims};
use crate::field::{Allowed, Field, Goal};
use crate::margin::{Margin, Strength};
use crate::numbers::{State, search};
use crate::rules::{Value, played, value};
use crate::search::{prove, prove_without_margins};
use crate::tests::{Dice, answers, at, before, seasons, some_splits, team};
use crate::verify::state;
use crate::ways::{Reason, every_way};

/// The 2026 season through week 15.
const WEEK_15: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");

fn late_2026() -> Field {
    let schedule = match Schedule::parse(WEEK_15) {
        Ok(schedule) => schedule,
        Err(error) => panic!("the fixture should parse: {error}"),
    };
    let Some(season) = schedule.season(2026) else {
        panic!("no 2026 season");
    };
    match Field::new(&season) {
        Ok(field) => field,
        Err(error) => panic!("2026 should be ranked by wins: {error}"),
    }
}

/// The Bears win out, and the 49ers lose to the Chiefs and the Cardinals
/// and beat the Eagles.
fn jims_case(field: &Field) -> Given {
    let (bears, niners) = (team("CHI"), team("SF"));
    let mut given = Given::nothing(field);
    for (game, allowed) in field.left.iter().zip(&mut given.allowed) {
        if game.has(bears) {
            *allowed = Allowed::only(game.win(bears));
        } else if game.has(niners) {
            let other = game.opponent(niners);
            let winner = if other == team("PHI") { niners } else { other };
            *allowed = Allowed::only(game.win(winner));
        }
    }
    given
}

/// Whichever result is still allowed first, for each game left.
fn a_finish(field: &Field, given: &Given) -> Standings {
    played(field, |index| {
        given.allowed[index].single().unwrap_or(Outcome::HomeWin)
    })
}

/// Jim, 2026-12-27: "You should be calculating the tiebreakers for the magic
/// number". The Bears win out, the 49ers lose to the Chiefs and the
/// Cardinals and beat the Eagles: both finish 14-3, level through common
/// games, and the No. 1 seed comes down to strength of victory. That is
/// open today, a finish shows it each way, and it is certain as soon as the
/// other teams' games leave the margin on one side of zero, with games
/// still left.
#[test]
fn the_bears_and_49ers_at_14_and_3_come_down_to_strength_of_victory() {
    let field = late_2026();
    let (bears, niners) = (team("CHI"), team("SF"));
    let given = jims_case(&field);
    let standings = a_finish(&field, &given);
    for team in [bears, niners] {
        assert_eq!(standings.record(team).to_string(), "14-3");
    }
    let margin = Margin::new(&standings, bears, niners, Strength::Victory);
    let Some(range) = margin.range(&field, &given.allowed) else {
        panic!("the margin adds up");
    };
    assert_eq!((range.low, range.high), (-308, 588), "it can go either way");

    // Jim: "we should be rooting for any team we beat that the niners
    // didn't". Those teams count for the Bears, the reverse against them,
    // and the Lions twice, since the Bears beat them twice.
    let weight = |abbr: &str| margin.weights[team(abbr).index()];
    for abbr in ["NE", "NYJ", "JAX", "GB", "ATL", "CAR", "NO", "TB"] {
        assert_eq!(weight(abbr), 14, "{abbr}");
    }
    assert_eq!(weight("DET"), 28);
    for abbr in ["DEN", "LAC", "LV", "DAL", "NYG", "WAS", "ARI", "SEA"] {
        assert_eq!(weight(abbr), -14, "{abbr}");
    }
    assert_eq!(weight("LA"), -28);

    // The other teams' games go the Bears' way until the margin can't come
    // back, then the 49ers' way.
    for (side, says, sure) in [
        (bears, Says::In, Value::In),
        (niners, Says::Out, Value::Out),
    ] {
        let sign = if side == bears { 1 } else { -1 };
        let claim = |given: &Given| Claim {
            team: bears,
            goal: Goal::TOP_SEED,
            says,
            given: given.clone(),
        };
        let mut given = given.clone();
        assert!(prove(&field, &claim(&given)).is_err(), "open today");
        let mut fixed = 0;
        for index in 0..field.left.len() {
            if given.allowed[index].single().is_some() {
                continue;
            }
            let best = [Outcome::HomeWin, Outcome::AwayWin]
                .into_iter()
                .max_by_key(|&outcome| sign * margin.term(&field, index, outcome));
            let Some(best) = best else {
                panic!("a game has two sides");
            };
            given.allowed[index] = Allowed::only(best);
            fixed += 1;
            if prove(&field, &claim(&given)).is_ok() {
                break;
            }
        }
        let left = given.allowed.iter().filter(|a| a.single().is_none());
        let left = left.count();
        assert!(left >= 5, "{sure:?} only with {left} games left");
        assert!(fixed >= 5, "{sure:?} after {fixed} games");
        let claim = claim(&given);
        assert!(
            prove_without_margins(&field, &claim).is_err(),
            "it takes the margin"
        );
        let Ok(proof) = prove(&field, &claim) else {
            panic!("proven a moment ago");
        };
        assert!(check::claim(&field, &claim, &proof.tree).is_ok());
        // Every finish drawn from there agrees.
        let mut dice = Dice(6_364_136_223_846_793_005);
        for _ in 0..500 {
            let results: Vec<Outcome> = given
                .allowed
                .iter()
                .map(|allowed| allowed.single().unwrap_or_else(|| dice.result()))
                .collect();
            assert_eq!(value(&field, bears, Goal::TOP_SEED, &results), Some(sure));
        }
    }
}

/// Clinches and eliminations the league announced with a week to play that
/// rested on strength of victory: the Rams took the 2024 NFC West, and with
/// it the Seahawks were out.
#[test]
fn real_races_settled_on_strength_of_victory_are_settled_the_same_week() {
    let field = before(&seasons(), 2024, 18);
    let (rams, seahawks) = (team("LA"), team("SEA"));
    assert_eq!(state(&field, rams, Goal::Division), State::Clinched);
    assert_eq!(state(&field, seahawks, Goal::Playoffs), State::Out);
    let claim = Claim {
        team: rams,
        goal: Goal::Division,
        says: Says::In,
        given: Given::nothing(&field),
    };
    assert!(prove_without_margins(&field, &claim).is_err());
}

/// Lemma 3. In random finishes of every part of a season, the margin of two
/// teams level on record has the sign the standings code's own comparison
/// has. With some games still open its range holds that margin, and a finish
/// reaches each end.
#[test]
fn a_margin_agrees_with_the_standings_and_its_range_is_exact() {
    let full = seasons();
    let mut dice = Dice(9_600_629_759_793_949_339);
    let (mut held, mut ties) = (0, 0);
    for (year, week) in [(2021, 1), (2019, 6), (2020, 12), (2017, 15), (2023, 17)] {
        let field = before(&full, year, week);
        for _ in 0..25 {
            let results: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            let end = played(&field, |index| results[index]);
            for one in Team::all() {
                for two in Team::all().skip(one.index() + 1) {
                    let level = end.record(one).cmp_pct(end.record(two)) == Ordering::Equal;
                    if !level {
                        continue;
                    }
                    ties += u32::from(end.record(one).ties != end.record(two).ties);
                    let open: Vec<Allowed> = field
                        .left
                        .iter()
                        .zip(&results)
                        .map(|(game, &result)| {
                            if game.has(one) || game.has(two) {
                                Allowed::only(result)
                            } else {
                                Allowed::ANY
                            }
                        })
                        .collect();
                    let only: Vec<Allowed> = results
                        .iter()
                        .map(|&result| Allowed::only(result))
                        .collect();
                    for kind in [Strength::Victory, Strength::Schedule] {
                        let strength = |team: Team| match kind {
                            Strength::Victory => end.strength_of_victory(team),
                            Strength::Schedule => end.strength_of_schedule(team),
                        };
                        let margin = Margin::new(&end, one, two, kind);
                        let Some(real) = margin.range(&field, &only) else {
                            panic!("it adds up");
                        };
                        assert_eq!(real.low, real.high);
                        assert_eq!(
                            real.low.cmp(&0),
                            strength(one).cmp_pct(strength(two)),
                            "{year} week {week}: {one} and {two}, {kind:?}"
                        );
                        let Some(range) = margin.range(&field, &open) else {
                            panic!("it adds up");
                        };
                        assert!(range.low <= real.low && real.high <= range.high);
                        for (sign, reached) in [(-1, range.low), (1, range.high)] {
                            let far: Vec<Allowed> = (0..open.len())
                                .map(|index| {
                                    open[index].single().map_or_else(
                                        || {
                                            let ends = [Outcome::HomeWin, Outcome::AwayWin];
                                            let best = ends.into_iter().max_by_key(|&outcome| {
                                                sign * margin.term(&field, index, outcome)
                                            });
                                            Allowed::only(best.unwrap_or(Outcome::Tie))
                                        },
                                        Allowed::only,
                                    )
                                })
                                .collect();
                            let end = margin.range(&field, &far);
                            assert_eq!(end.map(|end| end.low), Some(reached));
                        }
                        held += 1;
                    }
                }
            }
        }
    }
    assert!(held > 5_000, "only {held} margins were held");
    assert!(
        ties > 100,
        "only {ties} were between records like 10-6-1 and 9-5-3"
    );
}

/// The leaves of `node` that rest on a margin, as the way down to each.
fn margin_leaves(node: &Node, path: &mut Vec<usize>, all: &mut Vec<Vec<usize>>) {
    match node {
        Node::Leaf(Leaf::Margin) => all.push(path.clone()),
        Node::Leaf(_) => {}
        Node::Own { then, .. } => {
            path.push(0);
            margin_leaves(then, path, all);
            path.pop();
        }
        Node::Split { branches, .. } => {
            for (place, branch) in branches.iter().enumerate() {
                if let Some(branch) = branch {
                    path.push(place);
                    margin_leaves(branch, path, all);
                    path.pop();
                }
            }
        }
    }
}

/// A margin leaf that says "settled by the teams' own games" is refused, and
/// so is one put where the search had to split: there a rival still has a
/// game open, or a margin can go either way. (A rival with a cap is split on
/// before it has to be, so claims with caps are left out of the second half.)
#[test]
fn a_margin_is_believed_only_where_its_range_stays_on_one_side() {
    let full = seasons();
    let (mut margins, mut early) = (0, 0);
    for (year, week) in [(2024, 18), (2023, 18), (2014, 16)] {
        let field = before(&full, year, week);
        for (team, answer) in answers(&field) {
            for fact in &answer.facts {
                let Some(claims) = claims(&field, team, answer.needs.goal, &fact.kind) else {
                    panic!("{team}: {:?} is not a claim", fact.kind);
                };
                for (claim, tree) in claims.iter().zip(&fact.trees) {
                    let mut tree = tree.clone();
                    let mut leaves = Vec::new();
                    margin_leaves(&tree, &mut Vec::new(), &mut leaves);
                    for path in leaves.iter().take(10) {
                        *at(&mut tree, path) = Node::Leaf(Leaf::Settled);
                        let checked = check::claim(&field, claim, &tree);
                        assert_eq!(checked, Err(Refusal::WrongValue), "{year} {team}");
                        *at(&mut tree, path) = Node::Leaf(Leaf::Margin);
                        margins += 1;
                    }
                    if claim.given.caps.iter().any(|&cap| cap != u32::MAX) {
                        continue;
                    }
                    for path in some_splits(&tree) {
                        let kept =
                            std::mem::replace(at(&mut tree, &path), Node::Leaf(Leaf::Margin));
                        let checked = check::claim(&field, claim, &tree);
                        assert!(
                            matches!(checked, Err(Refusal::StillOpen(_) | Refusal::WrongValue)),
                            "{year} {team}: {checked:?}"
                        );
                        *at(&mut tree, &path) = kept;
                        early += 1;
                    }
                }
            }
        }
    }
    assert!(margins > 50, "only {margins} margin leaves were tried");
    assert!(early > 500, "only {early} splits were tried");
}

/// Working out strength never says less than leaving it unsettled.
#[test]
fn nothing_proven_without_margins_is_lost_with_them() {
    let field = before(&seasons(), 2023, 17);
    let (mut open, mut unshown) = (0, 0);
    for team in Team::all() {
        for goal in [Goal::Playoffs, Goal::Division, Goal::TOP_SEED] {
            for says in [Says::In, Says::Out] {
                let claim = Claim {
                    team,
                    goal,
                    says,
                    given: Given::nothing(&field),
                };
                if prove_without_margins(&field, &claim).is_ok() {
                    assert!(prove(&field, &claim).is_ok(), "{team} {goal:?} {says:?}");
                }
            }
            // And a goal it leaves open has a finish each way, unless the
            // search ran out of time.
            let answer = search(&field, team, goal);
            if answer.needs.state == State::Open {
                let shown = &answer.witnesses;
                open += 1;
                unshown += u32::from(shown.not_in.is_none() || shown.not_out.is_none());
            }
        }
    }
    assert!(open > 20, "only {open} goals were open");
    assert!(unshown <= 1, "{unshown} open goals have no finish each way");
}

/// Before the last week of 2019 a Titans win over the Texans was enough on
/// its own: level with the Steelers at 9-7, no game left could turn strength
/// of victory around. Before, it was only a way that could come down to it.
#[test]
fn a_way_to_clinch_can_rest_on_a_settled_strength_of_victory() {
    let field = before(&seasons(), 2019, 17);
    let titans = team("TEN");
    let Some(ways) = every_way(&field, titans, Goal::Playoffs) else {
        panic!("the Titans should have a list");
    };
    let reason = ways
        .sure
        .iter()
        .find_map(|way| match way.results.as_slice() {
            [only] if only.winner == titans => Some(way.reason),
            _ => None,
        });
    assert_eq!(
        reason,
        Some(Reason::Tie(team("PIT"), Step::StrengthOfVictory))
    );
    assert!(ways.maybe.is_empty(), "nothing is left to come down to it");
}
