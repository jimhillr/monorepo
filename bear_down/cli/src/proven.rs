//! The sides proven to give the team the better chance of winning the Super
//! Bowl ([decision 0027](../../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md)),
//! for the guide file. Picks and Schedule show them (`web/src/proven_picks.rs`). The proofs are
//! `bear_down_clinch::side`'s; nothing here is an estimate.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::available_parallelism;

use bear_down_clinch::curve::{YEARLY, Yearly};
use bear_down_clinch::side::{Answer, Odds, side, sum::WORTH};
use bear_down_clinch::version::PROVEN;
use bear_down_clinch::{Field, tally};
use bear_down_core::{Schedule, Season, Standings, Team};

pub use crate::proven_picks::{Proven, ProvenSide};

#[cfg(test)]
mod tests;

/// Work tried on each game first. When that settles none of a team's games,
/// one game gets [`PROVEN`]'s most work, and the rest only if it settles: with a lot of
/// the season left, all of them are out of reach. This looks at the work
/// alone, never at the week. It can cost an answer, not make a wrong one.
const FIRST_TRY: usize = 5_000;

/// What `swing` counts.
const BILLION: i64 = 1_000_000_000;

/// What is proven of `team`'s games this week, in any week of the regular
/// season. Ratings start from `last` season's records. `None` in the
/// playoffs, and when there is no curve for that season, which the build then
/// reports.
pub fn proven(season: &Season<'_>, last: Option<&Season<'_>>, team: Team) -> Option<Proven> {
    let field = Field::new(season).ok()?;
    field.week?;
    let last = last.and_then(|last| Standings::from_season(last).ok());
    with_curve(&field, season.year, last.as_ref(), team, YEARLY)
}

/// Puts [`proven`] into a stored guide, or takes it out when there is
/// nothing to say.
pub fn refresh(
    guide: &mut serde_json::Value,
    season: &Season<'_>,
    last: Option<&Season<'_>>,
    team: Team,
) -> anyhow::Result<()> {
    let Some(fields) = guide.as_object_mut() else {
        return Ok(());
    };
    match proven(season, last, team) {
        Some(proven) => fields.insert("proven".to_string(), serde_json::to_value(proven)?),
        None => fields.remove("proven"),
    };
    Ok(())
}

/// What was proven of `team`'s games before the first game of the week being
/// played, for the finished games on Schedule: the page named those sides,
/// so a result is good or bad for them. `None` until a game of the week has
/// finished, when [`proven`] is the same thing.
pub fn before_week(schedule: &Schedule, team: Team) -> Option<Proven> {
    let season = schedule.latest_season()?;
    let week = season.current_week()?;
    if !week.games().iter().any(|game| game.is_played()) {
        return None;
    }
    let before = schedule.as_of(season.year, week.number).ok()?;
    let season = before.latest_season()?;
    proven(&season, before.season(season.year - 1).as_ref(), team)
}

/// Puts [`before_week`] into a stored guide as `proven_before`, or takes it
/// out when there is nothing to say.
pub fn refresh_before(
    guide: &mut serde_json::Value,
    schedule: &Schedule,
    team: Team,
) -> anyhow::Result<()> {
    let Some(fields) = guide.as_object_mut() else {
        return Ok(());
    };
    match before_week(schedule, team) {
        Some(proven) => fields.insert("proven_before".to_string(), serde_json::to_value(proven)?),
        None => fields.remove("proven_before"),
    };
    Ok(())
}

/// Whether a stored guide's `proven` is of the version in use, so it needn't
/// be worked out again: the results before a past week never change.
pub fn is_current(guide: &serde_json::Value) -> bool {
    guide["proven"]["version"].as_str() == Some(PROVEN.to_string().as_str())
}

/// The same for `field`, on the curve in the file `yearly`.
fn with_curve(
    field: &Field,
    year: u16,
    last: Option<&Standings>,
    team: Team,
    yearly: &str,
) -> Option<Proven> {
    let odds = match Yearly::parse(yearly) {
        Ok(yearly) => Odds::of(field, year, last, &yearly).ok_or_else(|| {
            format!(
                "the yearly win chances are fitted up to {}, so they aren't for {year}",
                yearly.seasons.to
            )
        }),
        Err(error) => Err(format!("the yearly win chances can't be read: {error}")),
    };
    let odds = odds.inspect_err(|why| tally::no_sides(why)).ok()?;
    let games: Vec<usize> = (0..field.left.len())
        .filter(|&game| Some(field.left[game].week) == field.week && !field.left[game].has(team))
        .collect();
    let mut proven = Proven {
        version: PROVEN.to_string(),
        ..Proven::default()
    };
    for (game, answer) in games.iter().zip(answers(field, &odds, team, &games)) {
        let id = field.left[*game].id.clone();
        match answer {
            Answer::RootFor(side) => proven.sides.push(ProvenSide {
                id,
                root_for: side.team.abbr().to_string(),
                by: if side.every_finish {
                    "every_finish"
                } else {
                    "curve"
                }
                .to_string(),
                // Rounded down, as every step of the proof is.
                swing: (side.swing * BILLION).div_euclid(WORTH),
            }),
            Answer::CannotMatter => proven.cannot_matter.push(id),
            Answer::NotProven => proven.not_proven.push(id),
            Answer::OutOfTime => proven.out_of_time.push(id),
        }
    }
    proven.sides.sort_by_key(|side| -side.swing);
    Some(proven)
}

/// The answer for each of `games`: a quick try on all of them, then as much
/// work as it takes, up to [`PROVEN`]'s most work, on those [`more_to_say`] picks.
fn answers(field: &Field, odds: &Odds, team: Team, games: &[usize]) -> Vec<Answer> {
    let mut found = tried(field, odds, team, games, FIRST_TRY);
    let out_of_reach = |found: &[Answer]| found.iter().all(|answer| *answer == Answer::OutOfTime);
    if out_of_reach(&found)
        && let Some(answer) = found.first_mut()
    {
        *answer = side(field, odds, team, games[0], PROVEN.work()).0;
    }
    if !out_of_reach(&found) {
        let open: Vec<usize> = (0..games.len())
            .filter(|&at| more_to_say(&found[at]))
            .collect();
        let again: Vec<usize> = open.iter().map(|&at| games[at]).collect();
        for (at, answer) in open
            .into_iter()
            .zip(tried(field, odds, team, &again, PROVEN.most_work))
        {
            found[at] = answer;
        }
    }
    found.iter().for_each(tally::count_side);
    found
}

/// Whether more work can change the answer: a game still open, or a side on
/// the curve that may turn out right in every finish.
fn more_to_say(answer: &Answer) -> bool {
    match answer {
        Answer::OutOfTime => true,
        Answer::RootFor(side) => !side.every_finish,
        Answer::CannotMatter | Answer::NotProven => false,
    }
}

/// The answers with up to `most` work each, worked out on every core: one
/// hard game can take seconds, and no game waits for another.
fn tried(field: &Field, odds: &Odds, team: Team, games: &[usize], most: usize) -> Vec<Answer> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut found = Vec::new();
        while let Some(&game) = games.get(next.fetch_add(1, Ordering::Relaxed)) {
            found.push((
                game,
                side(field, odds, team, game, PROVEN.work_up_to(most)).0,
            ));
        }
        found
    };
    let threads = available_parallelism().map_or(1, usize::from);
    let mut found: Vec<(usize, Answer)> = std::thread::scope(|scope| {
        let others: Vec<_> = (1..threads.min(games.len()))
            .map(|_| scope.spawn(work))
            .collect();
        let mut found = work();
        for other in others {
            match other.join() {
                Ok(more) => found.extend(more),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        found
    });
    found.sort_by_key(|&(game, _)| game);
    found.into_iter().map(|(_, answer)| answer).collect()
}
