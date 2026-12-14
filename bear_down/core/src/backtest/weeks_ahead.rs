//! Elo frozen some weeks before the game it predicts. The simulator plays
//! games up to 17 weeks away with today's ratings, so this is the score
//! that matters for them (`docs/plans/2026-12-prediction-model.md`).

use std::ops::RangeInclusive;

use super::{Forecasts, home_result};
use crate::elo::{EloParams, Ratings};
use crate::games::{Game, Schedule};

/// For each number of weeks ahead (the index), the home team's Elo win
/// chance for every played regular-season game of `seasons`, from ratings
/// that had seen only the games before that many weeks earlier. Index 0 is
/// the usual forecast just before the game's own week.
pub fn weeks_ahead(
    schedule: &Schedule,
    params: EloParams,
    seasons: RangeInclusive<u16>,
) -> Vec<Forecasts> {
    let mut ratings = Ratings::new(params);
    let mut ahead: Vec<Forecasts> = Vec::new();
    for season in schedule.seasons() {
        ratings.start_season(season.year);
        let regular: Vec<&Game> = season
            .regular_season()
            .filter(|game| game.is_played())
            .collect();
        let last = regular.iter().map(|game| game.week).max().unwrap_or(0);
        for week in 1..=last {
            if seasons.contains(&season.year) {
                for game in regular.iter().filter(|game| game.week >= week) {
                    let weeks = usize::from(game.week - week);
                    if ahead.len() <= weeks {
                        ahead.resize(weeks + 1, Forecasts::new());
                    }
                    if let Some(result) = home_result(game) {
                        ahead[weeks].push(ratings.home_win_probability(game), result);
                    }
                }
            }
            for game in regular.iter().filter(|game| game.week == week) {
                ratings.record(game);
            }
        }
        for game in season.playoffs().filter(|game| game.is_played()) {
            ratings.record(game);
        }
    }
    ahead
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backtest::single_games;

    const SEASONS: &str = include_str!("../../fixtures/seasons.csv");

    fn schedule() -> Schedule {
        Schedule::parse(SEASONS).unwrap_or_else(|error| panic!("seasons.csv: {error}"))
    }

    #[test]
    fn zero_weeks_ahead_is_every_regular_season_game() {
        let schedule = schedule();
        let ahead = weeks_ahead(&schedule, EloParams::default(), 2005..=2025);
        let games = single_games(&schedule, EloParams::default(), 2005..=2025);
        assert_eq!(ahead[0].len(), games.elo.len() - games.elo_playoffs.len());
        // 17 or 18 weeks a season, so at most 17 weeks ahead.
        assert_eq!(ahead.len(), 18);
        assert!(ahead.windows(2).all(|pair| pair[0].len() > pair[1].len()));
    }

    /// Older ratings predict worse, and their chances drift from too cautious
    /// to too sure. The season regression is tuned for games two or more
    /// weeks out (`docs/elo-tuning.md`), so eight weeks out is still close
    /// to calibrated; with the old one-third regression it was 0.76.
    #[test]
    fn older_ratings_predict_worse_and_more_surely() {
        let ahead = weeks_ahead(&schedule(), EloParams::default(), 2005..=2025);
        let scores = |weeks: usize| {
            ahead[weeks]
                .scores()
                .unwrap_or_else(|| panic!("no games {weeks} weeks ahead"))
        };
        assert!(scores(0).brier < scores(4).brier);
        assert!(scores(4).brier < scores(8).brier);
        let slope = |weeks| scores(weeks).slope.unwrap_or(f64::NAN);
        assert!(slope(0) > slope(4) && slope(4) > slope(8));
        assert!((0.85..1.05).contains(&slope(8)), "{}", slope(8));
    }
}
