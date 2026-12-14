//! Elo and the betting line on every played game: the forecast just before
//! each game against its result.

use std::ops::RangeInclusive;

use super::{Forecasts, Scores, home_result};
use std::collections::HashSet;

use crate::elo::{EloParams, Ratings, win_probability};
use crate::games::{Game, GameType, Schedule};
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

/// A change to Elo's playoff games, tried against Elo as it is
/// (`docs/elo-tuning.md`, "Playoff games").
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayoffTweak {
    /// Elo points for a team coming off a bye, in the divisional round.
    pub bye_rest: f64,
    /// The two teams' rating gap is multiplied by this (home field aside):
    /// under 1 makes playoff games closer to a coin flip.
    pub gap_scale: f64,
}

impl PlayoffTweak {
    /// Elo as it is.
    pub const NONE: PlayoffTweak = PlayoffTweak {
        bye_rest: 0.0,
        gap_scale: 1.0,
    };

    /// The home team's win chance with this change, from `ratings` just
    /// before `game`. `rested` is the home and away team's bye.
    fn home_win_probability(self, ratings: &Ratings, game: &Game, rested: (bool, bool)) -> f64 {
        let home_field = if game.neutral_site {
            0.0
        } else {
            ratings.params().home_field
        };
        let rest = |rested: bool| if rested { self.bye_rest } else { 0.0 };
        let gap = ratings.home_edge(game) - home_field;
        win_probability(self.gap_scale * gap + home_field + rest(rested.0) - rest(rested.1))
    }
}

/// Elo's scores on the played playoff games of `seasons` with `tweak`.
/// A team is rested in a divisional-round game when it played no wild-card
/// game that season.
pub fn playoff_scores(
    schedule: &Schedule,
    params: EloParams,
    seasons: RangeInclusive<u16>,
    tweak: PlayoffTweak,
) -> Option<Scores> {
    let mut ratings = Ratings::new(params);
    let mut forecasts = Forecasts::new();
    for season in schedule.seasons() {
        ratings.start_season(season.year);
        let wild_card: HashSet<&str> = season
            .playoffs()
            .filter(|game| game.game_type == GameType::WildCard)
            .flat_map(|game| [game.home_team.as_str(), game.away_team.as_str()])
            .collect();
        for game in season.played() {
            if let Some(result) = home_result(game)
                && game.game_type.is_playoff()
                && seasons.contains(&game.season)
            {
                let divisional = game.game_type == GameType::Divisional;
                let rested = |team: &str| divisional && !wild_card.contains(team);
                let rested = (rested(&game.home_team), rested(&game.away_team));
                forecasts.push(tweak.home_win_probability(&ratings, game, rested), result);
            }
            ratings.record(game);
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

    #[test]
    fn no_playoff_tweak_is_elo_as_it_is() {
        let schedule = schedule();
        let found = single_games(&schedule, EloParams::default(), 2005..=2025);
        let plain = playoff_scores(
            &schedule,
            EloParams::default(),
            2005..=2025,
            PlayoffTweak::NONE,
        );
        assert_eq!(plain, found.elo_playoffs.scores());
        assert_eq!(
            playoff_scores(
                &schedule,
                EloParams::default(),
                1990..=1991,
                PlayoffTweak::NONE
            ),
            None
        );
    }

    #[test]
    fn playoff_tweaks_change_the_forecasts() {
        let schedule = schedule();
        let brier = |bye_rest, gap_scale| {
            let tweak = PlayoffTweak {
                bye_rest,
                gap_scale,
            };
            playoff_scores(&schedule, EloParams::default(), 2005..=2025, tweak)
                .map_or(f64::NAN, |scores| scores.brier)
        };
        let plain = brier(0.0, 1.0);
        assert!((brier(40.0, 1.0) - plain).abs() > 1e-6);
        assert!((brier(0.0, 0.8) - plain).abs() > 1e-6);
    }
}
