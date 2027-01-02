//! Gathers what `src/watch.rs` checks, and the counts behind it, which only
//! the admin reads.

use worker::{Env, Result, console_log};

use super::{gate, injuries, odds, oddsmaker, recorder, scoreboard_stub, staff, var, visits};
use crate::budget::DAILY_CAP;
use crate::clients::{CLIENT_DAILY_SHARE, READS_PER_MINUTE};
use crate::injuries::Tally;
use crate::odds::CurrentRow;
use crate::pages::Section;
use crate::watch::{self, Board, Problem};

/// The `Scoreboard`'s check of itself (its `/watch` route).
async fn board(env: &Env) -> Result<Board> {
    scoreboard_stub(env)?
        .fetch_with_str("https://scoreboard/watch")
        .await?
        .json()
        .await
}

/// What the checks read.
pub struct State {
    pub current: Option<CurrentRow>,
    odds_tally: Option<serde_json::Value>,
    injuries: Option<Tally>,
}

/// Everything wrong at `now`, and what says so.
pub async fn state(env: &Env, now: u64) -> (Vec<Problem>, State) {
    let state = State {
        current: odds::current(env).await,
        odds_tally: oddsmaker::tally(env).await,
        injuries: injuries::tally(env).await,
    };
    let wrong = problems(
        env,
        state.odds_tally.as_ref(),
        state.current.as_ref(),
        state.injuries.as_ref(),
        now,
    )
    .await;
    (wrong, state)
}

/// `GET /api/problems`, once the caller is known to be the admin
/// (`glue/staff.rs`): what is wrong, the Worker's settings and its counts.
pub async fn for_the_admin(env: &Env, now: u64) -> String {
    let (problems, state) = state(env, now).await;
    serde_json::json!({
        "problems": problems,
        "source": var(env, "SOURCE"),
        "second_source": var(env, "SECOND_SOURCE"),
        "daily_cap": DAILY_CAP,
        "client_daily_share": CLIENT_DAILY_SHARE,
        "client_reads_per_minute": READS_PER_MINUTE,
        "feedback_kept_days": feedback_worker::retention::KEEP_DAYS,
        "feedback_swept_on": recorder::swept_on(env).await,
        "live_push": var(env, "LIVE_PUSH"),
        "legacy_open": gate::legacy_open(&var(env, "LEGACY_OPEN")),
        "odds_seat": crate::oddsmaker::Seat::named(&var(env, "ODDS_SEAT")).name(),
        "odds_tally": state.odds_tally,
        "injuries": state.injuries,
        "reply_check": super::reply_check(env).await,
        "visit_days_kept": visits::days_kept(env).await,
    })
    .to_string()
}

async fn problems(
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
    for (section, due) in [
        // Its stats come overnight, so a final says nothing about them.
        (Section::Stats, None),
        (Section::Matchups, board.odds_after),
    ] {
        let tally = odds_tally
            .and_then(|t| serde_json::from_value(t[section.name()].clone()).ok())
            .unwrap_or_default();
        problems.extend(watch::pages(section, &tally, due));
    }
    problems.extend(watch::injuries(injuries, board.game_near, now));
    problems.extend(watch::owner(&staff::owner(env)));
    problems
}
