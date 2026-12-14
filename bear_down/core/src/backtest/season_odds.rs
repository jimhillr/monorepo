//! The simulator's playoff and Super Bowl odds for every team, rebuilt for
//! each week of past seasons from what was known then, against what
//! happened. These are the numbers a fan sees at the top of the page.

use std::collections::HashSet;
use std::ops::RangeInclusive;

use super::Forecasts;
use crate::elo::EloParams;
use crate::error::Error;
use crate::games::{GameType, Schedule, Season};
use crate::market::market_ratings;
use crate::sim::{SimConfig, simulate};
use crate::standings::Team;

/// Every team's simulated odds before each week, with what happened.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeasonOdds {
    /// Playoff odds, by week number (index 0 is unused).
    pub playoffs: Vec<Forecasts>,
    /// Super Bowl odds, by week number (index 0 is unused).
    pub champion: Vec<Forecasts>,
}

impl SeasonOdds {
    /// The forecasts of `weeks` together.
    pub fn weeks(by_week: &[Forecasts], weeks: RangeInclusive<usize>) -> Forecasts {
        let mut all = Forecasts::new();
        for week in by_week.iter().skip(*weeks.start()).take(weeks.count()) {
            all.extend(week);
        }
        all
    }

    fn add(&mut self, other: &SeasonOdds) {
        for (mine, theirs) in [
            (&mut self.playoffs, &other.playoffs),
            (&mut self.champion, &other.champion),
        ] {
            if mine.len() < theirs.len() {
                mine.resize(theirs.len(), Forecasts::new());
            }
            for (week, forecasts) in theirs.iter().enumerate() {
                mine[week].extend(forecasts);
            }
        }
    }
}

/// Simulates every regular-season week of `seasons` as it stood before that
/// week ([`Schedule::as_of`]: results before it, betting lines for it and
/// the next week) with `simulations` seasons each, and pairs every team's
/// odds with whether it made the playoffs and won the Super Bowl. Seasons
/// run on `threads` threads; the result doesn't depend on how many.
///
/// Fails for a season without a played Super Bowl or before today's
/// divisions.
pub fn season_odds(
    schedule: &Schedule,
    params: EloParams,
    seasons: RangeInclusive<u16>,
    simulations: u32,
    threads: usize,
) -> Result<SeasonOdds, Error> {
    let years: Vec<u16> = seasons.collect();
    let chunk = years.len().div_ceil(threads.max(1)).max(1);
    let results: Vec<Result<SeasonOdds, Error>> = std::thread::scope(|scope| {
        let workers: Vec<_> = years
            .chunks(chunk)
            .map(|years| {
                scope.spawn(move || {
                    let mut odds = SeasonOdds::default();
                    for &year in years {
                        odds.add(&one_season(schedule, params, year, simulations)?);
                    }
                    Ok(odds)
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    let mut all = SeasonOdds::default();
    for result in results {
        all.add(&result?);
    }
    Ok(all)
}

/// What happened in a finished season.
struct Outcome {
    playoff_teams: HashSet<Team>,
    champion: Team,
}

fn outcome(season: &Season<'_>) -> Result<Outcome, Error> {
    let year = season.year;
    let playoff_teams = season
        .playoffs()
        .flat_map(|game| [&game.home_team, &game.away_team])
        .filter_map(|abbr| Team::from_abbr(abbr))
        .collect();
    let champion = season
        .playoffs()
        .find(|game| game.game_type == GameType::SuperBowl)
        .and_then(|game| game.winner())
        .and_then(Team::from_abbr)
        .ok_or(Error::UnfinishedSeason { year })?;
    Ok(Outcome {
        playoff_teams,
        champion,
    })
}

fn one_season(
    schedule: &Schedule,
    params: EloParams,
    year: u16,
    simulations: u32,
) -> Result<SeasonOdds, Error> {
    let season = schedule.season(year).ok_or(Error::NoSeason { year })?;
    let happened = outcome(&season)?;
    let last = season.regular_season().map(|game| game.week).max();
    let mut odds = SeasonOdds::default();
    for week in 1..=last.unwrap_or(0) {
        let before = schedule.as_of(year, week)?;
        let then = before.latest_season().ok_or(Error::NoSeason { year })?;
        let ratings = market_ratings(&before, params);
        let config = SimConfig {
            simulations,
            swings: false,
            ..SimConfig::weekly(year, week)
        };
        let simulation = simulate(&then, &ratings, &config)?;
        let (mut playoffs, mut champion) = (Forecasts::new(), Forecasts::new());
        for team in Team::all() {
            let team_odds = simulation.odds(team);
            let hit = |happened: bool| if happened { 1.0 } else { 0.0 };
            playoffs.push(
                team_odds.playoffs,
                hit(happened.playoff_teams.contains(&team)),
            );
            champion.push(team_odds.champion, hit(happened.champion == team));
        }
        let index = usize::from(week);
        odds.playoffs.resize(index + 1, Forecasts::new());
        odds.champion.resize(index + 1, Forecasts::new());
        odds.playoffs[index] = playoffs;
        odds.champion[index] = champion;
    }
    Ok(odds)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEASONS: &str = include_str!("../../fixtures/seasons.csv");

    fn schedule() -> Schedule {
        Schedule::parse(SEASONS).unwrap_or_else(|error| panic!("seasons.csv: {error}"))
    }

    fn run(seasons: RangeInclusive<u16>, simulations: u32, threads: usize) -> SeasonOdds {
        season_odds(
            &schedule(),
            EloParams::default(),
            seasons,
            simulations,
            threads,
        )
        .unwrap_or_else(|error| panic!("backtest failed: {error}"))
    }

    #[test]
    fn every_team_is_scored_every_week() {
        let odds = run(2023..=2023, 20, 1);
        assert_eq!(odds.playoffs.len(), 19);
        assert!(odds.playoffs[0].is_empty());
        for week in 1..=18 {
            assert_eq!(odds.playoffs[week].len(), 32);
            assert_eq!(odds.champion[week].len(), 32);
            let made: f64 = odds.playoffs[week].pairs().iter().map(|pair| pair.1).sum();
            let won: f64 = odds.champion[week].pairs().iter().map(|pair| pair.1).sum();
            assert_eq!((made, won), (14.0, 1.0));
        }
        assert_eq!(SeasonOdds::weeks(&odds.playoffs, 1..=18).len(), 18 * 32);
        assert_eq!(SeasonOdds::weeks(&odds.playoffs, 17..=18).len(), 64);
    }

    #[test]
    fn threads_do_not_change_the_result() {
        assert_eq!(run(2022..=2024, 10, 1), run(2022..=2024, 10, 3));
    }

    #[test]
    fn an_unfinished_or_missing_season_fails() {
        let schedule = schedule();
        let params = EloParams::default();
        assert_eq!(
            season_odds(&schedule, params, 2030..=2030, 10, 1),
            Err(Error::NoSeason { year: 2030 })
        );
        let before = schedule
            .as_of(2025, 10)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            season_odds(&before, params, 2025..=2025, 10, 1),
            Err(Error::UnfinishedSeason { year: 2025 })
        );
    }

    /// The guard on the numbers fans see. Seeded, so the same code always
    /// gives the same scores; the bounds are the scores when this was
    /// written (Brier 0.125, slope 0.91, with decision 0013's unsure
    /// ratings and decision 0020's market shift; 0.127 without it) plus room for a harmless change in the random draws. A
    /// change that makes the season odds worse fails here; one that makes
    /// them better should tighten the bounds. The full run is
    /// `bear_down backtest`.
    #[test]
    fn season_odds_do_not_get_worse() {
        let odds = run(2019..=2025, 150, 4);
        let scores = SeasonOdds::weeks(&odds.playoffs, 1..=18)
            .scores()
            .unwrap_or_else(|| panic!("no forecasts"));
        assert_eq!(scores.count, (2 * 17 + 5 * 18) * 32);
        assert!(scores.brier < scores.base_rate_brier);
        assert!(
            scores.brier < 0.128,
            "playoff Brier rose to {}",
            scores.brier
        );
        let slope = scores.slope.unwrap_or(f64::NAN);
        assert!(
            (0.85..1.15).contains(&slope),
            "playoff calibration slope moved to {slope}"
        );
    }
}
