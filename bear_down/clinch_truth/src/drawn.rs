//! Random finishes against every promise, for the weeks that have too many
//! finishes to list, and finishes aimed at the magic numbers.

use bear_down_clinch::Field;
use bear_down_clinch::field::points;
use bear_down_core::{Outcome, Team};

use crate::every::{Report, difference};
use crate::finish::{Dice, Finish};
use crate::places::{TOSSES, places};
use crate::promise::{Promise, Published};

/// Holds `published` against `draws` finishes drawn at random.
pub fn check(name: &str, field: &Field, published: &Published, draws: u64, seed: u64) -> Report {
    let mut dice = Dice::new(seed);
    let mut report = Report {
        name: name.to_string(),
        promises: published.promises.len(),
        ..Report::default()
    };
    for _ in 0..draws {
        let finish = dice.finish(field);
        let places = places(&finish.standings, field.wild_cards, TOSSES);
        report.finishes += 1;
        for promise in &published.promises {
            if promise.broken(field, &finish, &places) {
                report.breaks += 1;
                if report.broken.len() < 20 {
                    let difference = difference(field, promise, &finish, &places);
                    report.broken.push(difference);
                }
            }
        }
    }
    // A draw that breaks nothing says nothing about tightness.
    report.unknown = published.too_strong.len();
    report
}

/// Holds `published` against finishes built to reach each set of magic
/// numbers and no more: a finish drawn at random almost never has eight
/// rivals each lose just enough, so [`check`] says little about such a
/// promise two or three weeks out. For each one, `each` finishes are drawn
/// with its rivals winning three games in four, and then a rival's wins are
/// turned to losses, one at a time, until the team's wins and that rival's
/// losses reach its number. Every promise is held against every such
/// finish, as in [`check`].
pub fn aimed(name: &str, field: &Field, published: &Published, each: u64, seed: u64) -> Report {
    let mut dice = Dice::new(seed);
    let mut report = Report {
        name: name.to_string(),
        promises: published.promises.len(),
        ..Report::default()
    };
    let numbered = published
        .promises
        .iter()
        .filter(|promise| !promise.when.together.is_empty());
    for aim in numbered {
        for _ in 0..each {
            let Some(finish) = reaching(field, aim, &mut dice) else {
                continue;
            };
            let places = places(&finish.standings, field.wild_cards, TOSSES);
            report.finishes += 1;
            for promise in &published.promises {
                if promise.broken(field, &finish, &places) {
                    report.breaks += 1;
                    if report.broken.len() < 20 {
                        let difference = difference(field, promise, &finish, &places);
                        report.broken.push(difference);
                    }
                }
            }
        }
    }
    report.unknown = published.too_strong.len();
    report
}

/// A finish `aim` is about, with its rivals as close to their numbers as
/// the dice leave them, or `None` when the turning doesn't get there.
fn reaching(field: &Field, aim: &Promise, dice: &mut Dice) -> Option<Finish> {
    let rival = |team: Team| aim.when.together.iter().any(|&(rival, _)| rival == team);
    let mut results: Vec<Outcome> = field
        .left
        .iter()
        .map(|game| {
            let coin = if dice.roll(2) == 0 {
                Outcome::HomeWin
            } else {
                Outcome::AwayWin
            };
            match (rival(game.home), rival(game.away), dice.roll(4)) {
                (true, false, 1..) => Outcome::HomeWin,
                (false, true, 1..) => Outcome::AwayWin,
                _ => coin,
            }
        })
        .collect();
    // A loss handed to one rival can be a win for another, so go round a
    // few times.
    for _ in 0..4 {
        let finish = Finish::of(field, &results);
        if aim.when.holds(field, aim.team, &finish) {
            return Some(finish);
        }
        let ours = finish.gained[aim.team.index()];
        for &(rival, enough) in &aim.when.together {
            let mut short = enough.saturating_sub(ours + dropped(field, &results, rival));
            let start = dice.roll(field.left.len() as u64) as usize;
            let games = (0..field.left.len()).map(|step| (start + step) % field.left.len());
            for index in games {
                let game = &field.left[index];
                let lost = game.win(game.opponent(rival));
                if short == 0 {
                    break;
                }
                if game.has(rival) && !game.has(aim.team) && results[index] != lost {
                    short =
                        short.saturating_sub(if results[index] == Outcome::Tie { 1 } else { 2 });
                    results[index] = lost;
                }
            }
        }
    }
    None
}

/// The half wins `rival` drops in `results`.
fn dropped(field: &Field, results: &[Outcome], rival: Team) -> u32 {
    let games = field.left.iter().zip(results);
    games
        .filter(|(game, _)| game.has(rival))
        .map(|(game, &result)| {
            let (home, away) = points(result);
            if game.home == rival { away } else { home }
        })
        .sum()
}
