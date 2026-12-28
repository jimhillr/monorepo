//! The score of the picks in use, and the rule for replacing a version.

use std::error::Error;

use bear_down_clinch::version::PROVEN;

use crate::score::{SEASONS, ask};
use crate::scorecard::Scorecard;
use crate::seasons::{last_week, real};

type Tested = Result<(), Box<dyn Error>>;

/// The version in use has its score in the repo, and still gives the answers
/// in it. If this fails, the answers changed: give the picks a new version
/// and score it (`data/pick-versions/README.md`).
#[test]
fn the_version_in_use_still_gives_the_answers_it_was_scored_on() -> Tested {
    let card = Scorecard::read(&PROVEN.to_string())?;
    assert_eq!(card.wrong, 0);
    assert_eq!(card.rules, PROVEN.rules);
    let full = real()?;
    let mut again = Scorecard::of(PROVEN);
    for (year, week) in [(2021, 18), (2024, 18), (2025, 18), (2025, 17)] {
        let asked = ask(&full, year, week, PROVEN)?;
        assert_eq!(asked.wrong, Vec::<String>::new());
        again.add(asked);
    }
    for line in &again.weeks {
        assert!(card.weeks.contains(line), "{line:?} differs from the score");
    }
    for (question, answer) in &again.answers {
        assert_eq!(card.answers.get(question), Some(answer), "{question:?}");
    }
    Ok(())
}

#[test]
fn a_score_covers_every_week_of_its_seasons() -> Tested {
    let card = Scorecard::read(&PROVEN.to_string())?;
    let weeks: Vec<(u16, u8)> = card.weeks.iter().map(|w| (w.season, w.week)).collect();
    let all: Vec<(u16, u8)> = SEASONS
        .into_iter()
        .flat_map(|year| (1..=last_week(year)).map(move |week| (year, week)))
        .collect();
    assert_eq!(weeks, all);
    Ok(())
}

#[test]
fn a_version_replaces_another_only_when_it_is_no_worse() -> Tested {
    let old = Scorecard::read(&PROVEN.to_string())?;
    assert!(old.against(&old).replaces());
    assert!(old.against(&Scorecard::read("2.0")?).replaces());

    let mut wrong = old.clone();
    wrong.wrong = 1;
    assert!(!wrong.against(&old).replaces());

    let mut fewer = old.clone();
    let line = fewer.weeks.iter_mut().find(|line| line.sides > 0);
    let line = line.ok_or("a week with a side")?;
    line.sides -= 1;
    line.out_of_time += 1;
    assert!(!fewer.against(&old).replaces());
    assert!(old.against(&fewer).replaces());

    let mut shorter = old.clone();
    shorter.weeks.remove(0);
    assert!(!shorter.against(&old).replaces());

    let mut turned = old.clone();
    let side = turned.answers.values_mut().find(|side| side.is_some());
    *side.ok_or("a side")? = None;
    let verdict = turned.against(&old);
    assert_eq!(verdict.opposite.len(), 1);
    assert!(!verdict.replaces(), "{verdict}");
    // New rules may prove something else.
    turned.rules += 1;
    assert!(turned.against(&old).replaces());
    Ok(())
}
