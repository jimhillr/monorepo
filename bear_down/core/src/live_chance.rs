//! The in-game win chance: who wins a game in progress, from the score,
//! the time left, who has the ball and the pregame betting line.
//!
//! It is the classic random-walk model (Stern, "A Brownian motion model for
//! the progression of sports scores", JASA 1994): the home team's final
//! margin is its margin now plus the line's share of the time left, plus
//! what having the ball is worth, give or take a normal spread that shrinks
//! with the square root of the time left (plus a few minutes, since one
//! play can still change a close game). Three numbers, [`LiveParams`], are
//! fitted on past seasons by `bear_down backtest` and scored in
//! `docs/model-scorecard.md` ("In-game win chances") before the page uses
//! them (the real-time plan's estimate loop, `docs/plans/2026-12-real-time.md`).
//!
//! No I/O and no allocation, so the page can run it on every live score.

use crate::sim::normal_cdf;

/// Seconds in regulation.
pub const REGULATION_SECONDS: u32 = 3600;

/// Seconds in a regular-season overtime period.
pub const OVERTIME_SECONDS: u32 = 600;

/// Who has the ball.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ball {
    Home,
    Away,
    /// Between plays the feed doesn't say, or at a break.
    Unknown,
}

/// A game in progress, from the home team's side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveState {
    /// Home points minus away points.
    pub home_margin: i32,
    /// Seconds left: in regulation, or in the overtime period once it has
    /// started (`overtime` set).
    pub seconds_left: u32,
    /// Whether the game is in overtime.
    pub overtime: bool,
    /// Who has the ball.
    pub ball: Ball,
    /// The pregame line, as the home team's expected margin (nflverse's
    /// `spread_line`: positive when the home team is favored).
    pub home_spread: f64,
}

/// The model's three fitted numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveParams {
    /// The spread of final margins around the expectation, in points, for a
    /// whole game; a part of the game gets `sigma * sqrt(share left)`.
    pub sigma: f64,
    /// What having the ball is worth, in points of margin.
    pub ball_points: f64,
    /// Seconds added to the time left for the spread only: a score is
    /// never out of reach while a single play can change it.
    pub late_seconds: f64,
}

impl Default for LiveParams {
    /// The values `bear_down backtest` picked on the 2011 to 2018 seasons
    /// and checked on 2019 to 2025 (`docs/model-scorecard.md`).
    fn default() -> Self {
        LiveParams {
            sigma: 15.0,
            ball_points: 3.25,
            late_seconds: 300.0,
        }
    }
}

/// The home team's chance of winning, from 0 to 1; a tie counts half.
pub fn home_win_chance(state: &LiveState, params: LiveParams) -> f64 {
    let (seconds, total) = if state.overtime {
        (state.seconds_left.min(OVERTIME_SECONDS), REGULATION_SECONDS)
    } else {
        (
            state.seconds_left.min(REGULATION_SECONDS),
            REGULATION_SECONDS,
        )
    };
    let share_left = f64::from(seconds) / f64::from(total);
    let ball = match state.ball {
        Ball::Home => params.ball_points,
        Ball::Away => -params.ball_points,
        Ball::Unknown => 0.0,
    };
    // What the time left can still add: the line's share of it and the ball,
    // which counts for less as the clock runs out.
    let expected =
        f64::from(state.home_margin) + state.home_spread * share_left + ball * share_left.sqrt();
    let spread =
        params.sigma * ((f64::from(seconds) + params.late_seconds) / f64::from(total)).sqrt();
    if seconds == 0 || spread < 1e-9 {
        return match f64::from(state.home_margin) {
            margin if margin > 0.0 => 1.0,
            margin if margin < 0.0 => 0.0,
            _ => 0.5,
        };
    }
    // The final margin is whole points, so half a point either side of 0
    // is a tie, which counts half.
    let win = 1.0 - normal_cdf((0.5 - expected) / spread);
    let tie = normal_cdf((0.5 - expected) / spread) - normal_cdf((-0.5 - expected) / spread);
    (win + tie / 2.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(home_margin: i32, seconds_left: u32, ball: Ball, home_spread: f64) -> LiveState {
        LiveState {
            home_margin,
            seconds_left,
            overtime: false,
            ball,
            home_spread,
        }
    }

    fn chance(state: &LiveState) -> f64 {
        home_win_chance(state, LiveParams::default())
    }

    #[test]
    fn kickoff_follows_the_line() {
        let even = chance(&state(0, 3600, Ball::Unknown, 0.0));
        assert!((even - 0.5).abs() < 1e-6, "{even}");
        let favored = chance(&state(0, 3600, Ball::Unknown, 7.0));
        assert!(favored > 0.65 && favored < 0.75, "{favored}");
    }

    #[test]
    fn the_lead_counts_for_more_as_time_runs_out() {
        let early = chance(&state(9, 3000, Ball::Unknown, 0.0));
        let late = chance(&state(9, 120, Ball::Unknown, 0.0));
        assert!(late > early, "{late} vs {early}");
        assert!(late > 0.9, "{late}");
    }

    #[test]
    fn the_ball_helps_the_team_that_has_it() {
        let home = chance(&state(0, 600, Ball::Home, 0.0));
        let away = chance(&state(0, 600, Ball::Away, 0.0));
        assert!(home > 0.5 && away < 0.5, "{home} {away}");
        assert!((home + away - 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_end_of_the_clock_is_certain() {
        assert!((chance(&state(3, 0, Ball::Away, -10.0)) - 1.0).abs() < 1e-12);
        assert!(chance(&state(-1, 0, Ball::Home, 10.0)).abs() < 1e-12);
        assert!((chance(&state(0, 0, Ball::Home, 10.0)) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn overtime_uses_its_own_clock() {
        let mut overtime = state(0, 300, Ball::Home, 3.0);
        overtime.overtime = true;
        let chance = chance(&overtime);
        assert!(chance > 0.5 && chance < 0.75, "{chance}");
    }

    #[test]
    fn mirrored_games_add_to_one() {
        let home = chance(&state(4, 1500, Ball::Home, 2.5));
        let away = chance(&state(-4, 1500, Ball::Away, -2.5));
        assert!((home + away - 1.0).abs() < 1e-9, "{home} {away}");
    }
}
