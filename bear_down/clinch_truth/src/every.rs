//! Every finish against every promise. With one week left there are
//! 43,046,721 (3 to the power 16), or 65,536 when no game is tied.

use std::fmt;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use bear_down_clinch::Field;
use bear_down_clinch::field::{DIVISION_SEEDS, Goal};
use bear_down_clinch::rules::reaches;
use bear_down_core::{Outcome, Team};

use crate::finish::{Dice, Finish, How, each};
use crate::places::{OUT, Places, exactly, places, words};
use crate::promise::{Promise, Published, Stronger};

/// The most differences written out; the rest are only counted.
const MOST_SHOWN: usize = 20;

/// What a check found.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// What was checked.
    pub name: String,
    /// The finishes played.
    pub finishes: u64,
    /// The promises held against all of them.
    pub promises: usize,
    /// Every broken promise found, with the finish that breaks it. One is
    /// one too many.
    pub broken: Vec<String>,
    /// How many times a promise was broken, shown or not.
    pub breaks: u64,
    /// The stronger statements some finish broke, so the published one is
    /// tight.
    pub tight: usize,
    /// The stronger statements that hold in every finish, but that rest on
    /// strength of victory or schedule in some, and the search ran out before
    /// it had a proof. The page is right and too cautious.
    pub cautious: Vec<String>,
    /// The stronger statements that hold only because they are about the same
    /// finishes as the published one: with two rivals to pass, one number can
    /// be lower on paper when the other already asks for as much.
    pub same: Vec<String>,
    /// The stronger statements that hold in every finish with nothing to
    /// explain why the calculator didn't find them.
    pub missed: Vec<String>,
    /// The stronger statements no finish without a tied game breaks, when
    /// only those were played: not known.
    pub unknown: usize,
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} finishes, {} promises, {} broken, {} tight, {} say the same, {} too cautious, {} missed, {} not known",
            self.name,
            self.finishes,
            self.promises,
            self.breaks,
            self.tight,
            self.same.len(),
            self.cautious.len(),
            self.missed.len(),
            self.unknown
        )?;
        for (title, lines) in [
            ("BROKEN", &self.broken),
            ("missed", &self.missed),
            ("too cautious", &self.cautious),
            ("says the same", &self.same),
        ] {
            for line in lines {
                write!(f, "\n  {title}: {line}")?;
            }
        }
        Ok(())
    }
}

/// The beginnings to hand out to threads: every way the first `games` of
/// `order` can go.
pub(crate) fn beginnings(field: &Field, order: &[usize], outcomes: &[Outcome]) -> Vec<Finish> {
    let mut all = Vec::new();
    each(
        field,
        &Finish::start(field),
        order,
        outcomes,
        &mut |finish| {
            all.push(finish.clone());
        },
    );
    all
}

/// Runs `work` on each of `items` on every core there is.
pub(crate) fn share<T: Sync>(items: &[T], work: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..cores.min(items.len()) {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    work(item);
                }
            });
        }
    });
}

/// Adds what one thread found to what all of them have.
pub(crate) fn merge<T>(all: &Mutex<T>, add: impl FnOnce(&mut T)) {
    add(&mut all
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner));
}

/// Plays every finish of `field` with these `outcomes` and holds
/// `published` against each.
pub fn check(name: &str, field: &Field, published: &Published, how: How) -> Report {
    let outcomes = how.outcomes;
    let games: Vec<usize> = (0..field.left.len()).collect();
    let (first, rest) = games.split_at(games.len().min(5));
    let starts = beginnings(field, first, outcomes);
    let report = Mutex::new(Report {
        name: name.to_string(),
        promises: published.promises.len(),
        ..Report::default()
    });
    let shown_wrong = Mutex::new(vec![false; published.too_strong.len()]);
    share(&starts, |start| {
        let (mut finishes, mut breaks, mut broken) = (0, 0, Vec::new());
        let mut open: Vec<usize> = (0..published.too_strong.len()).collect();
        let mut wrong = Vec::new();
        each(field, start, rest, outcomes, &mut |finish| {
            finishes += 1;
            let places = places(&finish.standings, field.wild_cards, how.tosses);
            for promise in &published.promises {
                if promise.broken(field, finish, &places) {
                    breaks += 1;
                    if broken.len() < MOST_SHOWN {
                        broken.push(difference(field, promise, finish, &places));
                    }
                }
            }
            open.retain(|&index| {
                let shown = published.too_strong[index]
                    .promise
                    .broken(field, finish, &places);
                if shown {
                    wrong.push(index);
                }
                !shown
            });
        });
        merge(&shown_wrong, |all| {
            for &index in &wrong {
                all[index] = true;
            }
        });
        merge(&report, |all| {
            all.finishes += finishes;
            all.breaks += breaks;
            all.broken.extend(broken);
            all.broken.truncate(MOST_SHOWN);
        });
    });
    let mut report = report
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let shown_wrong = shown_wrong
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    report.tight = shown_wrong.iter().filter(|&&wrong| wrong).count();
    let left = published.too_strong.iter().zip(&shown_wrong);
    let left: Vec<&Stronger> = left.filter(|(_, wrong)| !**wrong).map(|(p, _)| p).collect();
    if !outcomes.contains(&Outcome::Tie) {
        report.unknown = left.len();
        return report;
    }
    let sorted = Mutex::new(report);
    for stronger in left {
        let why = why(field, stronger, outcomes);
        merge(&sorted, |report| {
            let list = match why {
                Why::SaysTheSame => &mut report.same,
                Why::RestsOnStrength => &mut report.cautious,
                Why::Unexplained => &mut report.missed,
            };
            list.push(stronger.promise.words.clone());
        });
    }
    let mut report = sorted
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    report.same.sort();
    report.cautious.sort();
    report.missed.sort();
    report
}

/// A broken promise and its finish, ready to be made a test.
pub fn difference(
    field: &Field,
    promise: &Promise,
    finish: &Finish,
    places: &[Places; 32],
) -> String {
    format!(
        "\"{}\", but it ends {} after {}",
        promise.words,
        words(places[promise.team.index()]),
        finish.words(field)
    )
}

/// Why a stronger statement than the published one holds in every finish.
enum Why {
    SaysTheSame,
    RestsOnStrength,
    Unexplained,
}

fn why(field: &Field, stronger: &Stronger, outcomes: &[Outcome]) -> Why {
    let Stronger { promise, published } = stronger;
    // Which finishes a promise is about turns on a few games only.
    let mut teams = vec![promise.team];
    let mut named: Vec<usize> = Vec::new();
    for when in published.iter().chain([&promise.when]) {
        let rivals = when.together.iter().chain(&when.drops);
        teams.extend(rivals.map(|&(rival, _)| rival));
        named.extend(when.games.iter().map(|&(game, _)| game));
    }
    let (first, rest): (Vec<usize>, Vec<usize>) = (0..field.left.len()).partition(|&game| {
        named.contains(&game) || teams.iter().any(|&team| field.left[game].has(team))
    });
    let starts: Vec<Finish> = beginnings(field, &first, outcomes)
        .into_iter()
        .filter(|start| promise.when.holds(field, promise.team, start))
        .collect();
    let more = published.as_ref().is_none_or(|when| {
        let mut starts = starts.iter();
        starts.any(|start| !when.holds(field, promise.team, start))
    });
    if !more {
        return Why::SaysTheSame;
    }
    // Nearly always there is one among the first few drawn, so look there
    // before going through them all.
    let mut dice = Dice::new(7);
    for start in starts.iter().cycle().take(20_000) {
        let mut finish = start.clone();
        for &game in &rest {
            finish.play(
                field,
                game,
                outcomes[dice.roll(outcomes.len() as u64) as usize],
            );
        }
        if unsettled(field, promise, &finish) {
            return Why::RestsOnStrength;
        }
    }
    let rests = AtomicBool::new(false);
    share(&starts, |start| {
        each(field, start, &rest, outcomes, &mut |finish| {
            if !rests.load(Ordering::Relaxed) && unsettled(field, promise, finish) {
                rests.store(true, Ordering::Relaxed);
            }
        });
    });
    if rests.into_inner() {
        Why::RestsOnStrength
    } else {
        Why::Unexplained
    }
}

/// Whether `promise` can only be judged in `finish` by strength of victory
/// or schedule, or by a coin toss, as the calculator judges a finish while
/// games are left.
fn unsettled(field: &Field, promise: &Promise, finish: &Finish) -> bool {
    (1..=DIVISION_SEEDS + field.wild_cards).any(|seed| {
        // Only the seeds the promise draws a line under.
        let next = if seed == DIVISION_SEEDS + field.wild_cards {
            OUT
        } else {
            exactly(seed + 1)
        };
        let turns = (promise.ends & exactly(seed) == 0) != (promise.ends & next == 0);
        turns && judged(field, promise.team, seed, finish).is_none()
    })
}

/// Whether `team` ends on `seed` or better in `finish`, or `None` when that
/// takes strength of victory or schedule, or a coin toss, to say.
pub(crate) fn judged(field: &Field, team: Team, seed: usize, finish: &Finish) -> Option<bool> {
    let goal = Goal::seeded(seed, field.wild_cards);
    reaches(&finish.standings, team, goal, field.wild_cards, false)
}
