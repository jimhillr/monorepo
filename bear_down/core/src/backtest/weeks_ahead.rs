//! Ratings frozen some weeks before the game they predict. The simulator
//! plays games up to 17 weeks away with today's ratings, so this is the
//! score that matters for them (`docs/plans/2026-12-prediction-model.md`).
//! Like the simulator, the frozen ratings carry
//! [`EloParams::market_weight`] of what the lines for that week and the
//! next say (decision 0020); a weight of 0 scores Elo alone.

use std::ops::RangeInclusive;

use super::{Forecasts, home_result};
use crate::elo::{EloParams, Ratings};
use crate::games::{Game, Schedule};
use crate::market::line_gaps;

/// For each number of weeks ahead (the index), the home team's win chance
/// for every played regular-season game of `seasons`, from ratings that had
/// seen only the games before that many weeks earlier, and the betting
/// lines of that week and the next. Index 0 is the usual forecast just
/// before the game's own week.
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
                let lined: Vec<&Game> = regular
                    .iter()
                    .copied()
                    .filter(|game| game.week == week || game.week == week + 1)
                    .collect();
                let shifts = line_gaps(&ratings, &lined)
                    .into_iter()
                    .map(|(team, gap)| (team, params.market_weight * gap))
                    .collect();
                let frozen = ratings.with_market(shifts);
                for game in regular.iter().filter(|game| game.week >= week) {
                    let weeks = usize::from(game.week - week);
                    if ahead.len() <= weeks {
                        ahead.resize(weeks + 1, Forecasts::new());
                    }
                    if let Some(result) = home_result(game) {
                        ahead[weeks].push(frozen.home_win_probability(game), result);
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

    /// Decision 0020: carrying the lines into later games beats Elo alone
    /// two or more weeks out, on the seasons the weight wasn't picked on
    /// (0.2301 to 0.2269 when it was written), and stays close to
    /// calibrated.
    #[test]
    fn the_lines_improve_games_two_or_more_weeks_out() {
        let schedule = schedule();
        let far = |params: EloParams| {
            let ahead = weeks_ahead(&schedule, params, 2015..=2025);
            let mut far = Forecasts::new();
            for forecasts in ahead.iter().skip(2) {
                far.extend(forecasts);
            }
            far.scores().unwrap_or_else(|| panic!("no games"))
        };
        let market = far(EloParams::default());
        let elo = far(EloParams {
            market_weight: 0.0,
            ..EloParams::default()
        });
        assert!(
            market.brier < elo.brier - 0.002,
            "{} against {}",
            market.brier,
            elo.brier
        );
        assert!(market.brier < 0.2275, "{}", market.brier);
        let slope = market.slope.unwrap_or(f64::NAN);
        assert!((0.85..1.1).contains(&slope), "{slope}");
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
