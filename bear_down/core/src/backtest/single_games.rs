//! Elo and the betting line on every played game: the forecast just before
//! each game against its result.

use std::ops::RangeInclusive;

use super::{Forecasts, Scores, home_result};
use crate::elo::{EloParams, Ratings};
use crate::games::Schedule;
use crate::sim::{spread_win_probability, spread_win_probability_with};

/// The home team's win chance before every played game of some seasons.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SingleGames {
    /// Elo, every game.
    pub elo: Forecasts,
    /// The betting line, every game that has one.
    pub line: Forecasts,
    /// Elo, on the games that have a line (to compare like with like).
    pub elo_where_line: Forecasts,
    /// Elo, playoff games only.
    pub elo_playoffs: Forecasts,
    /// The betting line, playoff games only.
    pub line_playoffs: Forecasts,
}

/// Replays every played game in `schedule`, oldest first, and collects the
/// forecasts for the games of `seasons`. Earlier seasons only warm the
/// ratings up.
pub fn single_games(
    schedule: &Schedule,
    params: EloParams,
    seasons: RangeInclusive<u16>,
) -> SingleGames {
    let mut ratings = Ratings::new(params);
    let mut found = SingleGames::default();
    for season in schedule.seasons() {
        ratings.start_season(season.year);
        for game in season.played() {
            if let Some(result) = home_result(game)
                && seasons.contains(&game.season)
            {
                let elo = ratings.home_win_probability(game);
                let playoff = game.game_type.is_playoff();
                found.elo.push(elo, result);
                if playoff {
                    found.elo_playoffs.push(elo, result);
                }
                if let Some(spread) = game.spread_line {
                    let line = spread_win_probability(spread);
                    found.line.push(line, result);
                    found.elo_where_line.push(elo, result);
                    if playoff {
                        found.line_playoffs.push(line, result);
                    }
                }
            }
            ratings.record(game);
        }
    }
    found
}

/// The betting line's scores on the played games of `seasons` when a line
/// becomes a win chance as `Φ(spread / sigma)`, to check
/// [`crate::sim::SPREAD_SIGMA`] against other values.
pub fn line_scores(
    schedule: &Schedule,
    seasons: RangeInclusive<u16>,
    sigma: f64,
) -> Option<Scores> {
    let mut forecasts = Forecasts::new();
    for game in schedule.games() {
        if let (Some(result), Some(spread)) = (home_result(game), game.spread_line)
            && seasons.contains(&game.season)
        {
            forecasts.push(spread_win_probability_with(spread, sigma), result);
        }
    }
    forecasts.scores()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::SPREAD_SIGMA;

    const SEASONS: &str = include_str!("../../fixtures/seasons.csv");

    fn schedule() -> Schedule {
        Schedule::parse(SEASONS).unwrap_or_else(|error| panic!("seasons.csv: {error}"))
    }

    fn scores(forecasts: &Forecasts) -> Scores {
        forecasts.scores().unwrap_or_else(|| panic!("no forecasts"))
    }

    #[test]
    fn the_line_beats_elo_on_the_same_games() {
        let found = single_games(&schedule(), EloParams::default(), 2005..=2025);
        assert_eq!(found.line.len(), found.elo_where_line.len());
        assert!(found.line.len() > 5000);
        let (line, elo) = (scores(&found.line), scores(&found.elo_where_line));
        assert!(line.brier < elo.brier, "{line:?} {elo:?}");
        assert!(line.log_loss < elo.log_loss, "{line:?} {elo:?}");
    }

    #[test]
    fn elo_matches_the_tuning_notes() {
        // docs/elo-tuning.md: 0.2211 on 2019 to 2025.
        let found = single_games(&schedule(), EloParams::default(), 2019..=2025);
        assert!((scores(&found.elo).brier - 0.2211).abs() < 0.0002);
    }

    #[test]
    fn playoff_games_are_a_subset() {
        let found = single_games(&schedule(), EloParams::default(), 2005..=2025);
        assert!(found.elo_playoffs.len() > 200);
        assert!(found.elo_playoffs.len() < found.elo.len() / 10);
        assert_eq!(found.elo_playoffs.len(), found.line_playoffs.len());
    }

    #[test]
    fn line_scores_at_the_default_sigma_match_the_line() {
        let schedule = schedule();
        let found = single_games(&schedule, EloParams::default(), 2005..=2025);
        let direct = line_scores(&schedule, 2005..=2025, SPREAD_SIGMA);
        assert_eq!(direct, found.line.scores());
        assert_eq!(line_scores(&schedule, 1990..=1991, SPREAD_SIGMA), None);
    }

    /// The divisor was picked on 2005 to 2014 (docs/elo-tuning.md), so the
    /// later seasons are the check: a line read as 80% should win about
    /// 80% of the time there, which is a calibration slope near 1.
    #[test]
    fn the_line_is_calibrated_on_held_out_seasons() {
        let held_out = line_scores(&schedule(), 2015..=2025, SPREAD_SIGMA)
            .unwrap_or_else(|| panic!("no lines"));
        let slope = held_out.slope.unwrap_or(f64::NAN);
        assert!(
            (0.95..=1.05).contains(&slope),
            "the line's calibration slope on 2015 to 2025 is {slope}"
        );
    }
}
