//! How low the numbers are: each one isn't lower because a finish shows it
//! or because lower says the same, and a finish that shows nothing is
//! refused.

use bear_down_core::{Outcome, Team};

use crate::check::{self, Refusal, covers};
use crate::claim::{Kind, claims};
use crate::field::{Field, Goal};
use crate::numbers::{limits, search};
use crate::rules::Value;
use crate::tally;
use crate::tests::{Dice, answers, before, seasons, team};
use crate::tight::{Limit, Tight, one_lower};
use crate::verify::needs_and_limits;

fn all_limits(field: &Field) -> Vec<(Team, Goal, Limit)> {
    answers(field)
        .into_iter()
        .flat_map(|(team, answer)| {
            let goal = answer.needs.goal;
            limits(field, team, goal, &answer.facts)
                .into_iter()
                .map(move |limit| (team, goal, limit))
        })
        .collect()
}

/// The Panthers, 6-8-1 before the last week of 2014, were in with a win
/// over the Falcons, 6-9. The Saints, 6-9 too, win the division in no finish,
/// so they need no number. The Panthers' tie left half a win over in it, and
/// the search used to stop at 1.
#[test]
fn a_rival_that_cant_win_the_division_has_no_number() {
    let field = before(&seasons(), 2014, 17);
    let needs = search(&field, team("CAR"), Goal::Division).needs;
    assert_eq!(needs.rivals, [(team("ATL"), 1)]);
}

/// Before a last week the search settles every number of these seasons.
#[test]
fn before_a_last_week_every_number_is_as_low_as_it_says() {
    let full = seasons();
    for (year, week) in [(2014, 17), (2018, 17), (2021, 18), (2025, 18)] {
        let field = before(&full, year, week);
        let mut shown = 0;
        for (team, goal, limit) in all_limits(&field) {
            match &limit.why {
                Tight::Shown(results) => {
                    shown += 1;
                    assert_eq!(
                        check::tight(&field, team, goal, &limit.kind, limit.place, results),
                        Ok(())
                    );
                }
                Tight::SaysTheSame => {}
                Tight::Unknown => panic!("{year} {team} {goal:?}: {limit:?}"),
            }
        }
        assert!(shown > 50, "{year}: only {shown} numbers have a finish");
    }
}

/// "Says the same" is the search's word, so it is held against random
/// finishes: none is covered by the lower numbers and not by the numbers.
#[test]
fn numbers_that_say_the_same_cover_the_same_finishes() {
    let full = seasons();
    let mut dice = Dice(0x7167_4717);
    let (mut same, mut more, mut covered) = (0, 0, 0);
    for (year, week) in [(2014, 17), (2018, 16), (2023, 17)] {
        let field = before(&full, year, week);
        let finishes: Vec<Vec<Outcome>> = (0..400)
            .map(|_| field.left.iter().map(|_| dice.result()).collect())
            .collect();
        for (team, goal, limit) in all_limits(&field) {
            let all = |kind: &Kind| claims(&field, team, goal, kind).unwrap_or_default();
            let lower = one_lower(&limit.kind, limit.place);
            let (now, lower) = (all(&limit.kind), lower.map(|kind| all(&kind)));
            let lower = lower.unwrap_or_default();
            let under = |claims: &[_], finish: &[Outcome]| {
                claims.iter().any(|claim| covers(&field, claim, finish))
            };
            let says_the_same = limit.why == Tight::SaysTheSame;
            same += u32::from(says_the_same);
            for finish in &finishes {
                let (in_lower, in_now) = (under(&lower, finish), under(&now, finish));
                covered += u32::from(in_lower);
                // The claims for wins are about exactly that many.
                if !matches!(limit.kind, Kind::Wins(_)) {
                    assert!(in_lower || !in_now, "lower covers all the numbers do");
                }
                if in_lower && !in_now {
                    assert!(!says_the_same, "{year} {team} {goal:?}: {limit:?}");
                    more += 1;
                }
            }
        }
    }
    assert!(same > 100, "only {same} numbers say the same");
    assert!(more > 100, "only {more} finishes told two numbers apart");
    assert!(covered > 1_000, "only {covered} finishes were covered");
}

#[test]
fn a_finish_that_shows_nothing_is_refused() {
    let field = before(&seasons(), 2014, 17);
    let (panthers, goal) = (team("CAR"), Goal::Division);
    let kind = Kind::AllOf(vec![(team("ATL"), 1)]);
    let facts = search(&field, panthers, goal).facts;
    let shown = limits(&field, panthers, goal, &facts)
        .into_iter()
        .find(|limit| limit.kind == kind)
        .map(|limit| limit.why);
    let Some(Tight::Shown(results)) = shown else {
        panic!("no finish for the Falcons' number");
    };
    let tight = |kind: &Kind, place: usize, results: &[Outcome]| {
        check::tight(&field, panthers, goal, kind, place, results)
    };
    assert_eq!(tight(&kind, 0, &results), Ok(()));
    assert_eq!(tight(&kind, 0, &results[1..]), Err(Refusal::NotAFinish));
    assert_eq!(tight(&kind, 1, &results), Err(Refusal::NotAClaim));
    assert_eq!(tight(&Kind::Clinched, 0, &results), Err(Refusal::NotAClaim));

    let Some(game) = field.left.iter().position(|game| game.has(panthers)) else {
        panic!("the Panthers have a game left");
    };
    // The Panthers win it: In, so it shows nothing.
    let mut won = results.clone();
    won[game] = field.left[game].win(panthers);
    assert_eq!(tight(&kind, 0, &won), Err(Refusal::FinishProvesNothing));
    // They lose it: not In, and two short of a number of 2.
    let mut lost = results;
    lost[game] = field.left[game].win(team("ATL"));
    assert_eq!(
        check::finish(&field, panthers, goal, &lost, Value::In),
        Ok(())
    );
    let two = Kind::AllOf(vec![(team("ATL"), 2)]);
    assert_eq!(tight(&two, 0, &lost), Err(Refusal::FallsShort));
}

/// The build's line counts them, and the answer is the same as without.
#[test]
fn the_build_counts_why_numbers_arent_lower() {
    let field = before(&seasons(), 2014, 17);
    let goal = Goal::Division;
    let needs = needs_and_limits(&field, team("CAR"), goal);
    assert_eq!(needs, crate::needs(&field, team("CAR"), goal));
    let line = tally::take().line();
    assert!(line.contains("numbers shown to go no lower"), "{line}");
}
