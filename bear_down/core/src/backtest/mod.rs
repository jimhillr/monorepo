//! Backtests: how well the model's numbers would have predicted past
//! seasons. Nothing here changes a guide; the `bear_down backtest` command
//! prints these scores into `docs/model-scorecard.md`, and tests keep them
//! from getting worse. See `docs/plans/2026-12-prediction-model.md`.
//!
//! - [`score`]: Brier score, log loss, calibration slope and bins.
//! - [`single_games`]: Elo and the betting line on each played game.
//! - [`weeks_ahead`]: Elo frozen some weeks before the game it predicts.
//! - [`live_games`]: the in-game win chance at points on the clock.
//! - [`season_odds`]: the simulator's playoff and Super Bowl odds, week by
//!   week, against what happened.

pub mod live_games;
pub mod score;
pub mod season_odds;
pub mod single_games;
pub mod weeks_ahead;

pub use live_games::{LiveGames, Snapshot, live_games, live_log_loss, parse_snapshots};
pub use score::{Bin, Forecasts, Scores};
pub use season_odds::{SeasonOdds, season_odds};
pub use single_games::{PlayoffTweak, SingleGames, line_scores, playoff_scores, single_games};
pub use weeks_ahead::weeks_ahead;

use crate::games::{Game, Outcome};

/// 1 for a home win, 0 for an away win, 0.5 for a tie, `None` if unplayed.
fn home_result(game: &Game) -> Option<f64> {
    Some(match game.outcome()? {
        Outcome::HomeWin => 1.0,
        Outcome::AwayWin => 0.0,
        Outcome::Tie => 0.5,
    })
}
