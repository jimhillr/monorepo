//! What is wrong right now, in words: `problems` in [`PATH`], empty when all
//! is well. The live Worker keeps no logs and nobody watches a game day by
//! hand (Jim, 2026-12-25), so it says for itself when the scores stop, a
//! final doesn't reach the odds, the injury reports miss a morning or the
//! owner has no way to become an admin.
//! Only the admin reads the words. Everyone else, pane's Bear Down live light
//! included (`pane/cloudflare/src/watched.rs`), reads `/infoz`, which says
//! [`LIVE`] or [`DEGRADED`] and never why (standards/docs/security.md, rule
//! 12); a Worker that is down answers nothing, which is red there too.
//!
//! A problem never names a game, a team or a score.
//! Plain Rust, so `cargo test` checks it natively; `glue/watch.rs` connects
//! it to the Workers runtime.

use serde::{Deserialize, Serialize};

use crate::format::{FORMAT, FeedState, Game, GameState, Scoreboard};
use crate::injuries::Tally;
use crate::pages::{self, Section};
use crate::schedule::{self, LONGEST_GAME, LONGEST_SLEEP};
use crate::standings;
use crate::time;

/// `GET /api/problems` on the site's own host: what is wrong and the counts
/// behind it, for the admin only.
pub const PATH: &str = "/api/problems";

/// All is well, or nothing that the public hears about.
pub const LIVE: &str = "live";
/// Something is wrong. What it is, only the admin hears.
pub const DEGRADED: &str = "degraded";

/// Scores this old during a game are a problem: 20 missed polls. The page
/// takes them down after 2 minutes.
pub const SCORES_LATE: u64 = 5 * 60;
/// Scores this old with no game on: two sleeps in a row read nothing, so
/// the next game would open with none.
pub const SCORES_ASLEEP: u64 = 2 * LONGEST_SLEEP + 3600;
/// A game still "scheduled" this long after its kickoff: a long delay, or a
/// source that is stuck.
pub const START_LATE: u64 = 45 * 60;
/// A final waiting this long for the odds. The first took 11 minutes; this
/// is past the try an hour after it (`oddsmaker::STEPS`).
pub const ODDS_LATE: u64 = 75 * 60;
/// No game ends sooner than this after its kickoff, so odds older than that
/// can't have its final.
pub const SHORTEST_GAME: u64 = 2 * 3600;
/// An injury report this old with a game near missed its morning.
pub const INJURIES_LATE: u64 = 30 * 3600;
/// How far from its kickoff a game counts as near.
pub const NEAR: u64 = 36 * 3600;
/// How long past its time a look may be before its alarm counts as lost.
const LOOK_LATE: u64 = 3600;

/// What to do when no scores come in.
pub const CHECK_SOURCE: &str =
    "Check that BALLDONTLIE is up, then the BALLDONTLIE_API_KEY secret, then the last deploy.";
const RUN_THE_ODDS: &str = "Start the \"Bear Down game day\" workflow by hand.";
const ASK_AGAIN: &str = "Check odds_tally in this page's /api/problems answer, then the odds Container. Any deploy of the site brings them up to date.";
const WAKE: &str = "Open /version.json on the API host once: that starts it again.";

/// One thing that is wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    /// Stays the same while the problem lasts.
    pub key: String,
    /// What a person reads beside the light.
    pub what: String,
    /// Where to look and what to do, shown with it. It lives here, not in
    /// pane: a product's checks and their answers are its own
    /// (standards/docs/planes.md, rule 5).
    pub fix: String,
}

impl Problem {
    #[must_use]
    pub fn new(key: &str, what: impl Into<String>, fix: &str) -> Self {
        Self {
            key: key.into(),
            what: what.into(),
            fix: fix.into(),
        }
    }
}

/// `/infoz`, open to anyone: which odds are current, which the game-day
/// workflow reads, and whether all is well. Never what is wrong, a setting or
/// a count that would tell.
#[must_use]
pub fn public_info(problems: &[Problem], odds_inputs: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "project": "bear_down/live",
        "format": FORMAT,
        "status": if problems.is_empty() { LIVE } else { DEGRADED },
        "odds_inputs": odds_inputs,
    })
}

/// What the `Scoreboard` says about itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    pub problems: Vec<Problem>,
    /// A game is near ([`NEAR`]), so today's injury report matters.
    pub game_near: bool,
    /// The current odds must have been made after this, in Unix seconds:
    /// the latest final that has had time to reach them.
    pub odds_after: Option<u64>,
}

fn since_kickoff(game: &Game, now: u64) -> Option<u64> {
    now.checked_sub(time::parse(&game.kickoff)?)
}

fn minutes(seconds: u64) -> u64 {
    seconds / 60
}

/// The scoreboard's own check: `stored` is the file it keeps, `source`
/// whether it has a seat to poll.
#[must_use]
pub fn board(stored: Option<&Scoreboard>, source: bool, now: u64) -> Board {
    let Some(file) = stored.filter(|f| source && f.state != FeedState::NoSource) else {
        let what = if source {
            "The live scores have never been read."
        } else {
            "The live scores have no source: its name or its key is missing."
        };
        return Board {
            problems: vec![Problem::new("no-scores", what, CHECK_SOURCE)],
            ..Board::default()
        };
    };
    let mut problems = Vec::new();
    let age = time::parse(&file.fetched_at).map_or(u64::MAX, |at| now.saturating_sub(at));
    // Polling had begun `SCORES_LATE` ago, so there was time for a score.
    let on = |at| schedule::live(&file.games, at);
    if age > SCORES_LATE && on(now) && on(now - SCORES_LATE.min(now)) {
        problems.push(Problem::new(
            "scores-late",
            format!(
                "A game is on and the live scores were last read {} minutes ago.",
                minutes(age)
            ),
            CHECK_SOURCE,
        ));
    } else if age > SCORES_ASLEEP {
        problems.push(Problem::new(
            "scores-asleep",
            "The live scores haven't been read for over 13 hours, so the next game may have none.",
            CHECK_SOURCE,
        ));
    }
    let late = |state: fn(GameState) -> bool, after: u64, until: u64| {
        file.games.iter().any(|g| {
            state(g.state) && since_kickoff(g, now).is_some_and(|t| t > after && t < until)
        })
    };
    if late(|s| s == GameState::Scheduled, START_LATE, LONGEST_GAME) {
        problems.push(Problem::new(
            "game-not-started",
            "A game kicked off over 45 minutes ago and the score source still says it hasn't started. It may be delayed.",
            "Look up the game: if it is being played, BALLDONTLIE is stuck.",
        ));
    }
    if late(GameState::is_on, LONGEST_GAME, u64::MAX) {
        problems.push(Problem::new(
            "game-not-over",
            "A game kicked off over 5 hours ago and the score source hasn't said it is final.",
            "Look up the game: if it is over, BALLDONTLIE is stuck and the odds wait for it.",
        ));
    }
    let near = |g: &Game| {
        g.state != GameState::Off
            && time::parse(&g.kickoff).is_some_and(|at| at.abs_diff(now) < NEAR)
    };
    Board {
        problems,
        game_near: file.games.iter().any(near),
        odds_after: file
            .games
            .iter()
            .filter(|g| g.state == GameState::Final)
            .filter_map(|g| time::parse(&g.kickoff))
            .filter(|kickoff| kickoff + LONGEST_GAME < now)
            .max()
            .map(|kickoff| kickoff + SHORTEST_GAME),
    }
}

/// Whether every final reached the odds. `oldest_pending` is how long the
/// `Oddsmaker` has waited for its oldest final; `set_at` is when the odds in
/// D1 became current, `None` when that can't be read. The second check also
/// catches a final the `Oddsmaker` gave up on or was never told about.
#[must_use]
pub fn odds(
    oldest_pending: Option<u64>,
    set_at: Option<&str>,
    odds_after: Option<u64>,
) -> Option<Problem> {
    let Some(set_at) = set_at.and_then(time::parse) else {
        return Some(Problem::new(
            "odds-unread",
            "The playoff odds can't be read from the database.",
            "Check Cloudflare's status, then the last D1 migration.",
        ));
    };
    if let Some(waited) = oldest_pending.filter(|waited| *waited > ODDS_LATE) {
        return Some(Problem::new(
            "final-not-in-odds",
            format!(
                "A game has been final for {} minutes and the playoff odds don't have it yet.",
                minutes(waited)
            ),
            RUN_THE_ODDS,
        ));
    }
    odds_after.is_some_and(|after| set_at < after).then(|| {
        Problem::new(
            "final-not-in-odds",
            "A game ended and the playoff odds were not computed again.",
            RUN_THE_ODDS,
        )
    })
}

/// Whether the standings the pages take between deploys follow the finals.
/// `odds_after` as for [`odds`]. Nothing kept yet, as right after the first
/// deploy, is fine: the pages show the standings they were built with.
#[must_use]
pub fn standings(tally: &standings::Tally, odds_after: Option<u64>) -> Option<Problem> {
    let read = tally.built_at.as_deref().and_then(time::parse);
    let behind = matches!((read, odds_after), (Some(read), Some(after)) if read < after);
    (behind || tally.failed_in_a_row > 1).then(|| {
        Problem::new(
            "standings-late",
            "The standings between deploys are missing a final.",
            ASK_AGAIN,
        )
    })
}

/// Whether a section's pages between deploys follow nflverse. `due` is when
/// they last had something new to show, as `odds_after` for [`odds`], or
/// `None` when only a failed ask can say. Nothing kept yet is fine, as for
/// [`standings`].
#[must_use]
pub fn pages(section: Section, tally: &pages::Tally, due: Option<u64>) -> Option<Problem> {
    let read = tally.built_at.as_deref().and_then(time::parse);
    let behind = matches!((read, due), (Some(read), Some(due)) if read < due);
    let (key, title) = match section {
        Section::Stats => ("stats-late", "The stats between deploys are out of date."),
        Section::Matchups => (
            "matchups-late",
            "The matchups between deploys are missing a final.",
        ),
    };
    (behind || tally.failed_in_a_row > 1).then(|| Problem::new(key, title, ASK_AGAIN))
}

/// Whether this morning's injury report is in. `tally` is `None` when it
/// can't be read.
#[must_use]
pub fn injuries(tally: Option<&Tally>, game_near: bool, now: u64) -> Option<Problem> {
    let at = |text: &Option<String>| text.as_deref().and_then(time::parse);
    let Some(tally) = tally else {
        return Some(Problem::new(
            "injuries-unread",
            "The injury reports' own record can't be read.",
            WAKE,
        ));
    };
    if at(&tally.next_look).is_none_or(|look| look + LOOK_LATE < now) {
        return Some(Problem::new(
            "injuries-asleep",
            "The morning look for new injury reports has stopped.",
            WAKE,
        ));
    }
    let report = at(&tally.updated_at).or_else(|| at(&tally.built_at));
    let old = report.is_none_or(|at| at + INJURIES_LATE < now);
    (game_near && old).then(|| {
        Problem::new(
            "injuries-late",
            "A game is near and the injury report is over 30 hours old.",
            "Check that nflverse has published its injuries file, then the odds Container.",
        )
    })
}

/// Whether [`OWNER`](crate::staff::OWNER) holds an email, so somebody can
/// become the first admin. Says nothing else about what it holds.
#[must_use]
pub fn owner(secret: &str) -> Option<Problem> {
    let (name, host) = secret.trim().split_once('@').unwrap_or_default();
    (name.is_empty() || host.is_empty()).then(|| {
        Problem::new(
            "owner-not-set",
            "The owner's email isn't set, so nobody can become the first admin or get back in.",
            "Follow standards/docs/runbooks/bootstrap-first-admin.md in the repo.",
        )
    })
}

#[cfg(test)]
mod tests;
