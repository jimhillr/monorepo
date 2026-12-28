//! How many games of the week being played a version of the picks proves
//! (decision 0030, point 2). A question is one team and one game it doesn't
//! play in. Only the work limit decides when a search stops, so the counts
//! are the same on every machine.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use bear_down_clinch::Field;
use bear_down_clinch::curve::{YEARLY, Yearly};
use bear_down_clinch::side::{Answer, Odds, Side, side};
use bear_down_clinch::version::Version;
use bear_down_core::{Schedule, Standings, Team};

use crate::seasons::before;
use crate::sides;

/// The seasons a score is of: the last five finished ones without 2022,
/// when a game was called off. A version is only compared on the same ones.
pub const SEASONS: [u16; 5] = [2020, 2021, 2023, 2024, 2025];

/// One team, one game it doesn't play in, and what is proven of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    pub team: Team,
    /// The game's place in [`Field::left`].
    pub game: usize,
    pub answer: Answer,
}

/// How many questions ended each way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    pub sides: usize,
    pub cannot_matter: usize,
    pub not_proven: usize,
    pub out_of_time: usize,
}

impl Counts {
    pub fn questions(self) -> usize {
        self.proven() + self.not_proven + self.out_of_time
    }

    /// Those with an answer: a side, or that the game can't matter.
    pub fn proven(self) -> usize {
        self.sides + self.cannot_matter
    }

    pub fn count(&mut self, answer: Answer) {
        match answer {
            Answer::RootFor(_) => self.sides += 1,
            Answer::CannotMatter => self.cannot_matter += 1,
            Answer::NotProven => self.not_proven += 1,
            Answer::OutOfTime => self.out_of_time += 1,
        }
    }
}

/// A week of a real season as it stood before it was played.
#[derive(Debug, Clone, Default)]
pub struct Week {
    pub season: u16,
    pub week: u8,
    pub counts: Counts,
    pub seconds: f64,
    /// Answers the truth contradicts, in words.
    pub wrong: Vec<String>,
    /// For each game, what is proven for whom.
    pub answers: BTreeMap<String, Vec<(Team, Option<Team>)>>,
}

/// The numbers `year` starts from: last season's standings and the curve in
/// use, which every season is asked with.
pub fn numbers(full: &Schedule, year: u16) -> Result<(Option<Standings>, Yearly), Box<dyn Error>> {
    let last = full
        .season(year - 1)
        .and_then(|season| Standings::from_season(&season).ok());
    let mut yearly = Yearly::parse(YEARLY)?;
    yearly.seasons.to = year - 1;
    Ok((last, yearly))
}

/// Asks `version` every question of `week` and holds its answers against
/// the truth.
pub fn ask(full: &Schedule, year: u16, week: u8, version: Version) -> Result<Week, Box<dyn Error>> {
    let field = before(full, year, week)?;
    let (last, yearly) = numbers(full, year)?;
    let odds = Odds::of(&field, year, last.as_ref(), &yearly).ok_or("the curve can't be used")?;
    let started = Instant::now();
    let asked = answers(&field, week, |team, game| {
        side(&field, &odds, team, game, version.most_work).0
    });
    let mut report = Week {
        season: year,
        week,
        seconds: started.elapsed().as_secs_f64(),
        ..Week::default()
    };
    for &Asked { team, game, answer } in &asked {
        report.counts.count(answer);
        let root_for = match answer {
            Answer::RootFor(Side { team, .. }) => Some(team),
            Answer::CannotMatter => None,
            Answer::NotProven | Answer::OutOfTime => continue,
        };
        let game = field.left[game].id.clone();
        report
            .answers
            .entry(game)
            .or_default()
            .push((team, root_for));
    }
    report.wrong = sides::wrong(full, &field, &asked)?;
    Ok(report)
}

/// `answer` to every question of `week`, on every core.
fn answers(field: &Field, week: u8, answer: impl Fn(Team, usize) -> Answer + Sync) -> Vec<Asked> {
    let questions: Vec<(Team, usize)> = Team::all()
        .flat_map(|team| (0..field.left.len()).map(move |game| (team, game)))
        .filter(|&(team, game)| field.left[game].week == week && !field.left[game].has(team))
        .collect();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        while let Some(&(team, game)) = questions.get(next.fetch_add(1, Ordering::Relaxed)) {
            let answer = answer(team, game);
            done.push(Asked { team, game, answer });
        }
        done
    };
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let mut asked: Vec<Asked> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..cores).map(|_| scope.spawn(work)).collect();
        workers
            .into_iter()
            .flat_map(|worker| match worker.join() {
                Ok(done) => done,
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    });
    asked.sort_by_key(|asked| (asked.game, asked.team.index()));
    asked
}

impl fmt::Display for Week {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let counts = self.counts;
        write!(
            f,
            "{} week {}: {} of {} proven ({} sides, {} can't matter), {} not proven, {} out of time, {} wrong, {:.1} s",
            self.season,
            self.week,
            counts.proven(),
            counts.questions(),
            counts.sides,
            counts.cannot_matter,
            counts.not_proven,
            counts.out_of_time,
            self.wrong.len(),
            self.seconds
        )?;
        self.wrong
            .iter()
            .try_for_each(|line| write!(f, "\n  WRONG {line}"))
    }
}
