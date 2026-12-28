//! Gathers what `src/watch.rs` checks, for `/infoz`'s `problems`.

use worker::{Env, Result, console_log};

use super::{scoreboard_stub, staff};
use crate::injuries::Tally;
use crate::odds::CurrentRow;
use crate::watch::{self, Board, Problem};

/// The `Scoreboard`'s check of itself (its `/watch` route).
async fn board(env: &Env) -> Result<Board> {
    scoreboard_stub(env)?
        .fetch_with_str("https://scoreboard/watch")
        .await?
        .json()
        .await
}

/// Everything wrong at `now`, given what `/infoz` has already read: the
/// `Oddsmaker`'s tally, the current odds and the injury reports' tally.
pub async fn problems(
    env: &Env,
    odds_tally: Option<&serde_json::Value>,
    current: Option<&CurrentRow>,
    injuries: Option<&Tally>,
    now: u64,
) -> Vec<Problem> {
    let board = board(env).await.unwrap_or_else(|e| {
        console_log!("scoreboard watch failed: {e}");
        Board {
            problems: vec![Problem::new(
                "scores-unread",
                "The live scores' own record can't be read.",
                watch::CHECK_SOURCE,
            )],
            ..Board::default()
        }
    });
    let waited = odds_tally.and_then(|t| t["oldest_pending_seconds"].as_u64());
    let set_at = current.map(|row| row.set_at.as_str());
    let mut problems = board.problems;
    problems.extend(watch::odds(waited, set_at, board.odds_after));
    let standings = odds_tally
        .and_then(|t| serde_json::from_value(t["standings"].clone()).ok())
        .unwrap_or_default();
    problems.extend(watch::standings(&standings, board.odds_after));
    problems.extend(watch::injuries(injuries, board.game_near, now));
    problems.extend(watch::owner(&staff::owner(env)));
    problems
}
