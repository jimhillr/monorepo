//! Whether a proven side is right, without the calculator: the seeds come
//! from the standings code alone and the sum is added up here again.
//!
//! - In any week: the season as it really ended, with this one game turned
//!   around. An answer that holds in every finish has to hold in that one.
//! - Before a last week: all 65,536 finishes without a tie, so that a side
//!   which rests on the win chances is added up in full.

use std::error::Error;

use bear_down_clinch::Field;
use bear_down_clinch::curve::{Form, Site};
use bear_down_clinch::field::DIVISION_SEEDS;
use bear_down_clinch::side::worth::{ON_THE_CURVE, RATES, Worth};
use bear_down_clinch::side::{Answer, Side};
use bear_down_core::standings::Conference;
use bear_down_core::{Outcome, Schedule, Standings, Team};

use crate::finish::{Finish, NO_TIES, each};
use crate::forward::real_results;
use crate::score::{Asked, numbers};

/// The most games left for which every finish is played.
const EVERY_FINISH: usize = 16;

/// Room for rounding, in parts of the title.
const ROUNDING: f64 = 1e-9;

/// The seed each team ends on, one past the last for a team that is out. A
/// coin toss always goes to the same team of the same tie.
type Seeds = [u8; 32];

fn seeds(standings: &Standings, wild_cards: usize) -> Seeds {
    let out = u8::try_from(DIVISION_SEEDS + wild_cards + 1).unwrap_or(u8::MAX);
    let mut ends = [out; 32];
    for conference in Conference::ALL {
        let order = standings.seeds(conference, wild_cards, &mut |_| 0);
        for (seed, team) in (1..).zip(order) {
            ends[team.index()] = seed;
        }
    }
    ends
}

/// The answers in `asked` that the truth contradicts, in words.
pub fn wrong(
    full: &Schedule,
    field: &Field,
    asked: &[Asked],
) -> Result<Vec<String>, Box<dyn Error>> {
    let mut wrong = as_it_ended(full, field, asked)?;
    if field.left.len() <= EVERY_FINISH {
        wrong.extend(in_every_finish(full, field, asked)?);
    }
    Ok(wrong)
}

fn words(field: &Field, asked: &Asked, what: &str) -> String {
    let id = &field.left[asked.game].id;
    format!("{id} for {}: {:?}, but {what}", asked.team, asked.answer)
}

/// Whether one finish, given as the seed after a home and an away win,
/// contradicts an answer that is about every finish.
fn breaks(field: &Field, asked: &Asked, home: u8, away: u8) -> bool {
    match asked.answer {
        Answer::CannotMatter => home != away,
        Answer::RootFor(side) if side.every_finish => {
            let (wins, loses) = if side.team == field.left[asked.game].home {
                (home, away)
            } else {
                (away, home)
            };
            wins > loses
        }
        _ => false,
    }
}

/// The real rest of the season, with one game at a time played both ways.
fn as_it_ended(
    full: &Schedule,
    field: &Field,
    asked: &[Asked],
) -> Result<Vec<String>, Box<dyn Error>> {
    let year = field.left.first().and_then(|game| game.id.get(..4));
    let year = year.ok_or("no game is left")?.parse()?;
    let season = full.season(year).ok_or("no such season")?;
    let real = real_results(&season, field)?;
    let mut wrong = Vec::new();
    for game in 0..field.left.len() {
        // The rules have no ties to come, so they say nothing about a season
        // that went on to have one.
        let others = real.iter().enumerate().filter(|&(index, _)| index != game);
        let tied = others
            .into_iter()
            .any(|(_, &result)| result == Outcome::Tie);
        let here: Vec<&Asked> = asked.iter().filter(|asked| asked.game == game).collect();
        if here.is_empty() || tied {
            continue;
        }
        let [home, away] = NO_TIES.map(|outcome| {
            let mut results = real.clone();
            results[game] = outcome;
            seeds(&Finish::of(field, &results).standings, field.wild_cards)
        });
        for asked in here {
            let at = asked.team.index();
            if breaks(field, asked, home[at], away[at]) {
                let what = format!("the real season gives seed {} or {}", home[at], away[at]);
                wrong.push(words(field, asked, &what));
            }
        }
    }
    Ok(wrong)
}

/// What the finishes of a last week say of one question.
struct Sum {
    broken: bool,
    /// What a home win is worth more than an away win, at each home rate.
    home: [f64; RATES],
}

/// Every finish of a last week without a tie.
fn in_every_finish(
    full: &Schedule,
    field: &Field,
    asked: &[Asked],
) -> Result<Vec<String>, Box<dyn Error>> {
    let year: u16 = field.left[0].id[..4].parse()?;
    let (last, yearly) = numbers(full, year)?;
    let worth = Worth::of(DIVISION_SEEDS + field.wild_cards, &yearly).ok_or("no worth")?;
    let chances: Vec<f64> = field
        .left
        .iter()
        .map(|game| {
            let form = |team: Team| Form {
                now: field.standings.record(team),
                last: last.as_ref().map(|last| last.record(team)),
            };
            let site = if game.neutral {
                Site::Neutral
            } else {
                Site::Home
            };
            yearly.season_chance(form(game.home), form(game.away), site)
        })
        .collect();
    // The first game changes slowest, and a home win comes first: bit
    // `games - 1 - game` of a finish's number is set for an away win.
    let games = field.left.len();
    let order: Vec<usize> = (0..games).collect();
    let mut ends: Vec<Seeds> = Vec::with_capacity(1 << games);
    each(field, &Finish::start(field), &order, &NO_TIES, &mut |end| {
        ends.push(seeds(&end.standings, field.wild_cards));
    });
    let sum = |asked: &Asked| {
        let bit = 1_usize << (games - 1 - asked.game);
        let mut sum = Sum {
            broken: false,
            home: [0.0; RATES],
        };
        for number in (0..ends.len()).filter(|number| number & bit == 0) {
            let at = asked.team.index();
            let (home, away) = (ends[number][at], ends[number | bit][at]);
            if home == away {
                continue;
            }
            sum.broken |= breaks(field, asked, home, away);
            let chance: f64 = (0..games)
                .filter(|&game| game != asked.game)
                .map(|game| match number & (1 << (games - 1 - game)) {
                    0 => chances[game],
                    _ => 1.0 - chances[game],
                })
                .product();
            let gap = worth.gap(usize::from(home), usize::from(away));
            for (sum, gap) in sum.home.iter_mut().zip(gap) {
                *sum += chance * title(gap);
            }
        }
        sum
    };
    Ok(asked
        .iter()
        .filter_map(|asked| judge(field, asked, &sum(asked)))
        .collect())
}

/// A part of the title as a number from 0 to 1.
#[allow(clippy::cast_precision_loss)]
fn title(parts: i64) -> f64 {
    parts as f64 / bear_down_clinch::side::sum::WORTH as f64
}

/// What is wrong with an answer, given what every finish adds up to.
fn judge(field: &Field, asked: &Asked, sum: &Sum) -> Option<String> {
    if sum.broken {
        return Some(words(field, asked, "a finish of the last week breaks it"));
    }
    let Answer::RootFor(Side { team, swing, .. }) = asked.answer else {
        return None;
    };
    let sign = if team == field.left[asked.game].home {
        1.0
    } else {
        -1.0
    };
    let worst = sum.home.iter().map(|value| value * sign);
    if worst.fold(f64::INFINITY, f64::min) < -ROUNDING {
        return Some(words(field, asked, "the finishes add up to the other side"));
    }
    let real = sum.home[ON_THE_CURVE] * sign;
    (title(swing) > real + ROUNDING)
        .then(|| words(field, asked, &format!("its win is worth only {real}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seasons::{before, real};

    /// An answer turned around, one for each kind, is caught.
    #[test]
    fn a_wrong_answer_is_caught() -> Result<(), Box<dyn Error>> {
        let full = real()?;
        let week = crate::score::ask(&full, 2024, 18, bear_down_clinch::version::PROVEN)?;
        assert_eq!(week.wrong, Vec::<String>::new());
        let field = before(&full, 2024, 18)?;
        let (id, answers) = week
            .answers
            .iter()
            .find(|(_, answers)| answers.iter().any(|(_, side)| side.is_some()))
            .ok_or("2024 has a side in its last week")?;
        let game = field.left.iter().position(|left| &left.id == id);
        let game = game.ok_or("the game is left")?;
        let (team, right) = answers
            .iter()
            .find_map(|&(team, side)| Some((team, side?)))
            .ok_or("a side")?;
        let side = |team, every_finish, swing| {
            Answer::RootFor(Side {
                team,
                every_finish,
                swing,
            })
        };
        let other = field.left[game].opponent(right);
        for answer in [
            Answer::CannotMatter,
            side(other, true, 0),
            side(other, false, 0),
            side(right, false, i64::MAX),
        ] {
            let asked = [Asked { team, game, answer }];
            let wrong = in_every_finish(&full, &field, &asked)?;
            assert_eq!(wrong.len(), 1, "{answer:?} should be wrong");
        }
        Ok(())
    }
}
