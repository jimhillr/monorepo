//! Only what the checker accepts is published. [`needs`] runs the search,
//! checks every fact it states against its certificate and builds the
//! answer from the facts that verified, so nothing the search says reaches
//! a page on its word alone.

use bear_down_core::Team;

use crate::check;
use crate::claim::Kind;
use crate::field::{Field, Goal};
use crate::numbers::{Answer, Needs, State, search};
use crate::rules::Value;
use crate::tally;

/// What `team` needs for `goal`: the search's answer, less anything whose
/// certificate the checker refused. What was verified and what was dropped
/// is counted in [`crate::tally`].
pub fn needs(field: &Field, team: Team, goal: Goal) -> Needs {
    let answer = search(field, team, goal);
    verified(field, team, &answer)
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
            Kind::Results(_) => {}
        }
    }
    if needs.state == State::Open {
        // These were checked where they were worked out, and they explain
        // numbers, so they stand only with the numbers they explain.
        if needs.rivals == answer.needs.rivals {
            needs
                .tiebreak_games
                .clone_from(&answer.needs.tiebreak_games);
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
    }
    needs
}
