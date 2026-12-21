//! The in-game win chance ([`crate::live_chance`]) against past games: each
//! game's score at fixed points on the clock, from nflverse play-by-play
//! (`fixtures/live-snapshots.csv`, written by `bear_down live-snapshots`),
//! and who won.

use std::ops::RangeInclusive;

use serde::Deserialize;

use super::Forecasts;
use crate::live_chance::{Ball, LiveParams, LiveState, home_win_chance};

/// A game in progress at one point on the clock, and how it ended.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Snapshot {
    /// The nflverse `game_id`, which starts with the season.
    pub game_id: String,
    /// Seconds left in regulation.
    pub seconds_left: u32,
    /// Home points minus away points.
    pub home_margin: i32,
    /// `H` or `A`: who had the ball.
    pub ball: String,
    /// The pregame line, as the home team's expected margin.
    pub spread: f64,
    /// The home team's final margin, overtime included.
    pub final_margin: i32,
    /// nflverse's own estimate (`vegas_home_wp`), for comparison.
    pub nflverse: Option<f64>,
}

impl Snapshot {
    /// The season, from the game id.
    pub fn season(&self) -> Option<u16> {
        self.game_id.get(..4)?.parse().ok()
    }

    /// The game as the model reads it.
    pub fn state(&self) -> LiveState {
        LiveState {
            home_margin: self.home_margin,
            seconds_left: self.seconds_left,
            overtime: false,
            ball: match self.ball.as_str() {
                "H" => Ball::Home,
                "A" => Ball::Away,
                _ => Ball::Unknown,
            },
            home_spread: self.spread,
        }
    }

    /// 1 for a home win, 0 for an away win, 0.5 for a tie.
    pub fn result(&self) -> f64 {
        match self.final_margin {
            margin if margin > 0 => 1.0,
            margin if margin < 0 => 0.0,
            _ => 0.5,
        }
    }
}

/// Reads `live-snapshots.csv`.
pub fn parse_snapshots(text: &str) -> Result<Vec<Snapshot>, csv::Error> {
    csv::Reader::from_reader(text.as_bytes())
        .deserialize()
        .collect()
}

/// The model's and nflverse's forecasts for one set of snapshots.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LiveGames {
    /// The model's home win chance at each snapshot.
    pub model: Forecasts,
    /// The pregame line alone, as if nothing had happened yet.
    pub line_only: Forecasts,
    /// nflverse's estimate, where it has one.
    pub nflverse: Forecasts,
    /// The model on the snapshots nflverse has an estimate for.
    pub model_where_nflverse: Forecasts,
}

/// Scores the snapshots in `seasons` whose time left is in `seconds_left`.
pub fn live_games(
    snapshots: &[Snapshot],
    params: LiveParams,
    seasons: &RangeInclusive<u16>,
    seconds_left: &RangeInclusive<u32>,
) -> LiveGames {
    let mut found = LiveGames::default();
    for snapshot in snapshots {
        if !snapshot
            .season()
            .is_some_and(|season| seasons.contains(&season))
            || !seconds_left.contains(&snapshot.seconds_left)
        {
            continue;
        }
        let result = snapshot.result();
        let state = snapshot.state();
        let chance = home_win_chance(&state, params);
        found.model.push(chance, result);
        let kickoff = LiveState {
            home_margin: 0,
            seconds_left: crate::live_chance::REGULATION_SECONDS,
            ball: Ball::Unknown,
            ..state
        };
        found
            .line_only
            .push(home_win_chance(&kickoff, params), result);
        if let Some(theirs) = snapshot.nflverse {
            found.nflverse.push(theirs, result);
            found.model_where_nflverse.push(chance, result);
        }
    }
    found
}

/// The log loss of `params` on the snapshots in `seasons`, for fitting.
pub fn live_log_loss(
    snapshots: &[Snapshot],
    params: LiveParams,
    seasons: &RangeInclusive<u16>,
) -> f64 {
    live_games(snapshots, params, seasons, &(0..=u32::MAX))
        .model
        .scores()
        .map_or(f64::INFINITY, |scores| scores.log_loss)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SNAPSHOTS: &str = include_str!("../../fixtures/live-snapshots.csv");

    fn snapshots() -> Vec<Snapshot> {
        parse_snapshots(SNAPSHOTS).unwrap_or_else(|error| panic!("live-snapshots.csv: {error}"))
    }

    #[test]
    fn the_fixture_covers_the_seasons() {
        let snapshots = snapshots();
        assert!(snapshots.len() > 30_000, "{}", snapshots.len());
        let seasons: Vec<u16> = snapshots.iter().filter_map(Snapshot::season).collect();
        assert_eq!(seasons.iter().min(), Some(&2011));
        assert_eq!(seasons.iter().max(), Some(&2025));
    }

    /// The parameters were picked on 2011 to 2018, so 2019 to 2025 is the
    /// check: the model has to know more than the line alone, and be
    /// calibrated.
    #[test]
    fn the_model_is_calibrated_on_held_out_seasons() {
        let found = live_games(
            &snapshots(),
            LiveParams::default(),
            &(2019..=2025),
            &(0..=u32::MAX),
        );
        let model = found.model.scores().unwrap_or_else(|| panic!("no games"));
        let line = found
            .line_only
            .scores()
            .unwrap_or_else(|| panic!("no games"));
        assert!(model.brier < line.brier - 0.03, "{model:?} {line:?}");
        let slope = model.slope.unwrap_or(f64::NAN);
        assert!((0.95..=1.05).contains(&slope), "slope {slope}");
    }

    /// The default parameters are the best on the earlier seasons among
    /// their neighbors, so a refit that moves them shows up here.
    #[test]
    fn the_defaults_are_the_fitted_ones() {
        let snapshots = snapshots();
        let seasons = 2011..=2018;
        let best = live_log_loss(&snapshots, LiveParams::default(), &seasons);
        let fitted = LiveParams::default();
        for other in [
            LiveParams {
                sigma: fitted.sigma - 0.25,
                ..fitted
            },
            LiveParams {
                sigma: fitted.sigma + 0.25,
                ..fitted
            },
            LiveParams {
                ball_points: fitted.ball_points - 0.25,
                ..fitted
            },
            LiveParams {
                ball_points: fitted.ball_points + 0.25,
                ..fitted
            },
            LiveParams {
                late_seconds: fitted.late_seconds - 60.0,
                ..fitted
            },
            LiveParams {
                late_seconds: fitted.late_seconds + 60.0,
                ..fitted
            },
        ] {
            let loss = live_log_loss(&snapshots, other, &seasons);
            assert!(best <= loss, "{other:?}: {loss} beats {best}");
        }
    }

    #[test]
    fn a_snapshot_reads_its_season_and_result() {
        let snapshot = Snapshot {
            game_id: "2019_01_GB_CHI".to_string(),
            seconds_left: 1800,
            home_margin: -7,
            ball: "A".to_string(),
            spread: 3.0,
            final_margin: -7,
            nflverse: None,
        };
        assert_eq!(snapshot.season(), Some(2019));
        assert!(snapshot.result().abs() < f64::EPSILON);
        assert_eq!(snapshot.state().ball, Ball::Away);
    }
}
