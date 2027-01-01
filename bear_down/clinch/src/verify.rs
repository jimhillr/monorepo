//! Only what the checker accepts is published. [`needs`], [`state`] and
//! [`possible_seeds`] run the search, check every fact it states against
//! its certificate and build the answer from the facts that verified, so
//! nothing the search says reaches a page on its word alone.

use bear_down_core::Team;

use crate::check;
use crate::claim::Kind;
use crate::field::{DIVISION_SEEDS, Field, Goal};
use crate::numbers::{
    Answer, Needs, State, every_rivals_help, limits, one_rivals_help, search, seed_search,
    state_search,
};
use crate::rules::Value;
use crate::tally;
use crate::tight::Tight;

/// What `team` needs for `goal`: the search's answer, less anything whose
/// certificate the checker refused. What was verified and what was dropped
/// is counted in [`crate::tally`].
pub fn needs(field: &Field, team: Team, goal: Goal) -> Needs {
    let answer = search(field, team, goal);
    verified(field, team, &answer)
}

/// [`needs`], and for each number in the answer why it isn't lower, counted
/// in [`crate::tally`]. It takes about half as long again, so it is for the
/// numbers a page shows and not for those worked out on the way.
pub fn needs_and_limits(field: &Field, team: Team, goal: Goal) -> Needs {
    let answer = search(field, team, goal);
    for limit in limits(field, team, goal, &answer.facts) {
        let checked = match &limit.why {
            Tight::Shown(results) => Some(check::tight(
                field,
                team,
                goal,
                &limit.kind,
                limit.place,
                results,
            )),
            Tight::SaysTheSame | Tight::Unknown => None,
        };
        tally::count_limit(field, team, goal, &limit, checked);
    }
    verified(field, team, &answer)
}

/// Where `team` is on `goal`: clinched or out only with a certificate the
/// checker accepted.
pub fn state(field: &Field, team: Team, goal: Goal) -> State {
    let answer = state_search(field, team, goal, false);
    let mut state = State::Open;
    for fact in &answer.facts {
        let checked = check::fact(field, team, goal, fact);
        tally::count(team, goal, &fact.kind, &checked);
        match (&fact.kind, checked) {
            (Kind::Clinched, Ok(_)) => state = State::Clinched,
            (Kind::Out, Ok(_)) => state = State::Out,
            _ => {}
        }
    }
    state
}

/// The seeds `team` may still end on, best first. A seed
/// is left out only when a certificate the checker accepted shows that no
/// finish has it.
pub fn possible_seeds(field: &Field, team: Team) -> Vec<usize> {
    seed_search(field, team)
        .into_iter()
        .filter(|answer| {
            let goal = Goal::seeded(answer.seed, field.wild_cards);
            match (&answer.never, &answer.witness) {
                (Some(fact), _) => {
                    let checked = check::fact(field, team, goal, fact);
                    tally::count(team, goal, &fact.kind, &checked);
                    checked.is_err()
                }
                (None, Some(results)) => {
                    let checked = check::seed_finish(field, team, goal, results);
                    tally::count_finish(team, goal, Some(&checked));
                    true
                }
                (None, None) => true,
            }
        })
        .map(|answer| answer.seed)
        .collect()
}

/// The part of `answer` that its certificates prove.
pub fn verified(field: &Field, team: Team, answer: &Answer) -> Needs {
    let goal = answer.needs.goal;
    let mut needs = Needs::open(goal);
    for fact in &answer.facts {
        let checked = check::fact(field, team, goal, fact);
        tally::count(team, goal, &fact.kind, &checked);
        if checked.is_err() {
            continue;
        }
        match &fact.kind {
            Kind::Clinched => needs.state = State::Clinched,
            Kind::Out => needs.state = State::Out,
            Kind::Wins(wins) => needs.wins = Some(*wins),
            Kind::AllOf(numbers) => needs.rivals.clone_from(numbers),
            Kind::AnyOf(rival, number) => needs.rivals.push((*rival, *number)),
            Kind::WinningOut(numbers) => needs.help = every_rivals_help(field, team, numbers),
            Kind::Results(_) | Kind::NotThisSeed => {}
        }
    }
    if needs.state == State::Open {
        if goal.seed(field.wild_cards) > DIVISION_SEEDS && needs.wins.is_none() {
            needs.help = one_rivals_help(field, team, &needs.rivals);
        }
        let finishes = [
            (&answer.witnesses.not_in, Value::In),
            (&answer.witnesses.not_out, Value::Out),
        ];
        for (finish, not) in finishes {
            let checked = finish
                .as_ref()
                .map(|results| check::finish(field, team, goal, results, not));
            tally::count_finish(team, goal, checked.as_ref());
        }
    } else {
        needs.wins = None;
        needs.rivals.clear();
        needs.help.clear();
    }
    needs
}
