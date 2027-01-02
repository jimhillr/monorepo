//! The long runs, by name, for a machine with time: every season with every
//! tie. The tests run short versions of the same checks.

use std::error::Error;

use bear_down_clinch::version::PROVEN;
use bear_down_core::Schedule;

use crate::every::Report;
use crate::finish::{How, NO_TIES, WITH_TIES};
use crate::places::{FEW_TOSSES, TOSSES};
use crate::promise::Published;
use crate::score::{SEASONS, ask};
use crate::scorecard::Scorecard;
use crate::seasons::{before, last_week, one_game_each, real, two_games_each, years};
use crate::{drawn, every, forward, lemmas, numbers};

const HOW_TO: &str = "\
usage: clinch-truth <check> [year...]
  last-week   every finish of each season's last week, ties included
  lemmas      the lemmas on every finish of each last week without ties
  drawn       1,000 random finishes before every week of each season
  aimed       finishes built to reach each magic number of the last three weeks
  forward     each season played on to its real end, from every week
  short       every finish without ties of the made-up short seasons
  numbers     why each magic number of the last three weeks isn't lower
  score       how many games the picks in use prove; writes data/pick-versions/
  compare     two scored versions, the newer one last: `compare 3.1 4.0`
With no year it takes every season from 2002 on, without 2022.";

/// Every finish of a real last week.
pub const EVERY: How = How {
    outcomes: &WITH_TIES,
    tosses: TOSSES,
};

/// Every finish of a real last week in which no game is tied.
pub const EVERY_WITHOUT_TIES: How = How {
    outcomes: &NO_TIES,
    tosses: TOSSES,
};

/// Every finish of a made-up short season in which no game is tied.
pub const SHORT_WITHOUT_TIES: How = How {
    outcomes: &NO_TIES,
    tosses: FEW_TOSSES,
};

/// Runs the check `args` names and `print`s a report for each season.
/// `true` when nothing published was wrong, and no answer asks for more than
/// it needs without a reason we know.
pub fn run(args: &[String], print: &mut impl FnMut(String)) -> Result<bool, Box<dyn Error>> {
    let (check, chosen) = args.split_first().ok_or(HOW_TO)?;
    if check == "compare" {
        return compare(chosen, print);
    }
    let mut chosen = chosen
        .iter()
        .map(|year| year.parse())
        .collect::<Result<Vec<u16>, _>>()?;
    if check == "score" {
        return score(&chosen, print);
    }
    if chosen.is_empty() {
        chosen = years().collect();
    }
    let full = real()?;
    let mut good = true;
    let mut report = |report: Report| {
        good &= report.breaks == 0 && report.missed.is_empty();
        print(report.to_string());
    };
    match check.as_str() {
        "last-week" => {
            for year in chosen {
                report(last_week_of(&full, year, EVERY)?);
            }
        }
        "drawn" => {
            for year in chosen {
                for week in 1..=last_week(year) {
                    report(random(&full, year, week, 1_000)?);
                }
            }
        }
        "aimed" => {
            for year in chosen {
                for week in last_week(year) - 2..=last_week(year) {
                    let field = before(&full, year, week)?;
                    let published = Published::of(&field);
                    let seed = u64::from(year) * 100 + u64::from(week);
                    let name = format!("{year} week {week}, aimed");
                    report(drawn::aimed(&name, &field, &published, 40, seed));
                }
            }
        }
        "forward" => {
            for year in chosen {
                let weeks: Vec<u8> = (1..=last_week(year)).collect();
                report(forward::check(&full, year, &weeks)?);
            }
        }
        "numbers" => {
            for year in chosen {
                for week in last_week(year) - 2..=last_week(year) {
                    let count = numbers::count(&full, year, week)?;
                    good &= count.refused == 0;
                    print(count.to_string());
                }
            }
        }
        "short" => {
            for (name, field) in one_game_each().into_iter().chain(two_games_each()) {
                let published = Published::of(&field);
                report(every::check(name, &field, &published, SHORT_WITHOUT_TIES));
            }
        }
        "lemmas" => {
            for year in chosen {
                let field = before(&full, year, last_week(year))?;
                let tested = lemmas::check(&field, EVERY_WITHOUT_TIES, 16);
                good &= tested.failures.is_empty();
                print(format!("{year} last week, {tested}"));
            }
        }
        _ => return Err(HOW_TO.into()),
    }
    Ok(good)
}

/// Scores the version in use and writes its files. With `chosen` years it
/// only prints, since a score is of all of [`SEASONS`].
fn score(chosen: &[u16], print: &mut impl FnMut(String)) -> Result<bool, Box<dyn Error>> {
    let full = real()?;
    let mut card = Scorecard::of(PROVEN);
    let seasons = if chosen.is_empty() { &SEASONS } else { chosen };
    for &year in seasons {
        for week in 1..=last_week(year) {
            let asked = ask(&full, year, week, PROVEN)?;
            print(asked.to_string());
            card.add(asked);
        }
    }
    print(card.to_string());
    if chosen.is_empty() {
        card.write()?;
    }
    Ok(card.wrong == 0)
}

fn compare(names: &[String], print: &mut impl FnMut(String)) -> Result<bool, Box<dyn Error>> {
    let [old, new] = names else {
        return Err(HOW_TO.into());
    };
    let (old, new) = (Scorecard::read(old)?, Scorecard::read(new)?);
    let verdict = new.against(&old);
    print(verdict.to_string());
    Ok(verdict.replaces())
}

/// Every finish of `year`'s last week against everything published before
/// it, the lists of results that clinch included.
pub fn last_week_of(full: &Schedule, year: u16, how: How) -> Result<Report, Box<dyn Error>> {
    let field = before(full, year, last_week(year))?;
    let mut published = Published::of(&field);
    published.add_scenarios(&field, &field.goals());
    let name = format!("{year} last week");
    Ok(every::check(&name, &field, &published, how))
}

/// `draws` random finishes against what is published before `week`.
pub fn random(full: &Schedule, year: u16, week: u8, draws: u64) -> Result<Report, Box<dyn Error>> {
    let field = before(full, year, week)?;
    let published = Published::of(&field);
    let seed = u64::from(year) * 100 + u64::from(week);
    let name = format!("{year} week {week}");
    Ok(drawn::check(&name, &field, &published, draws, seed))
}
