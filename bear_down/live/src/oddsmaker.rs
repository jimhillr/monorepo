//! The `Oddsmaker`'s rules (Bear Down decision 0019 point 7, seat b; plan
//! [2026-12-odds-compute-on-final](../../docs/plans/2026-12-odds-compute-on-final.md)).
//!
//! When the `Scoreboard` sees a game go final it hands the game's nflverse
//! id to the one `Oddsmaker` Durable Object ([`finals`]). The `Oddsmaker`
//! keeps the [`Pending`] finals, and on its own alarm asks the odds
//! Container (`bear_down compute serve`) for a computation with an
//! [`Ask`], retrying at [`STEPS`] while nflverse catches up. It checks the
//! Container's [`Answer`] ([`check`]) and writes a new computation to D1
//! through the `DB` binding as one batch ([`writes`]): the 32 rows, then
//! the current key, so a reader never sees half a computation.
//!
//! The seat ships off (`ODDS_SEAT = "off"`, [`Seat`]): phase 3 turns it on.
//! Plain Rust, so `cargo test` checks it natively; `glue/oddsmaker.rs`
//! only connects it to the Workers runtime.

use std::collections::BTreeMap;

use bear_down_core::odds::{Computation, Row};
use product_db::{Insert, Write};
use serde::{Deserialize, Serialize};

use crate::format::{Game, GameState, Scoreboard};
use crate::odds::{CURRENT, ODDS};

/// When a pending final is tried again, in seconds after the live feed saw
/// it: 2, 5, 10, 20 and 30 minutes, then hourly up to 6 hours. A game still
/// missing from `games.csv` after the last step is dropped; the game-day
/// workflow's schedule still catches it (plan, "Fallbacks").
pub const STEPS: [u64; 10] = [
    2 * 60,
    5 * 60,
    10 * 60,
    20 * 60,
    30 * 60,
    3600,
    2 * 3600,
    3 * 3600,
    4 * 3600,
    5 * 3600,
];

/// How long a final stays pending, in seconds.
pub const GIVE_UP: u64 = 6 * 3600;

/// The most pending games kept, the same as the Container takes in one ask
/// (`cli/src/compute/answer.rs`, `MAX_PENDING`).
pub const MAX_PENDING: usize = 300;

/// The biggest guide the `Oddsmaker` writes, in bytes of JSON.
pub const MAX_GUIDE: usize = 100_000;

/// The odds Container's image: its name under `images` in the
/// `[[containers]]` entry of `wrangler.toml`. Durable Object scheduling
/// hands the `Oddsmaker` every image by name (`ctx.container.images`) and
/// it picks this one when it starts the Container.
pub const IMAGE: &str = "odds";

/// The odds Container's instance type: 4 vCPU, 12 GiB, 20 GB disk.
/// Durable Object scheduling takes it in the start call rather than the
/// config, so it lives here.
pub const INSTANCE: &str = "standard-4";

/// The start options for the odds Container, as the runtime's
/// `ctx.container.start()` takes them: the [`IMAGE`] reference out of
/// `images` (what `ctx.container.images` holds), the [`INSTANCE`] type and
/// the internet on, said outright rather than left to the runtime's
/// default (its one outbound call is nflverse's `games.csv`).
///
/// # Errors
///
/// When `images` has no [`IMAGE`]: the deploy left it out of the
/// `[[containers]]` entry, so nothing is started.
pub fn start_options(images: &BTreeMap<String, String>) -> Result<serde_json::Value, String> {
    let image = images
        .get(IMAGE)
        .filter(|image| !image.is_empty())
        .ok_or_else(|| format!("the Container has no image named {IMAGE}"))?;
    Ok(serde_json::json!({
        "image": image,
        "instance": INSTANCE,
        "enableInternet": true,
    }))
}

/// Where the odds are computed when a game goes final: the live Worker's
/// `ODDS_SEAT` var, switched by PR like `SOURCE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    /// The odds Container, started by the `Oddsmaker`.
    Container,
    /// Nobody: finals aren't handed off, and the game-day workflow alone
    /// computes the odds. Anything but `"container"` reads as off.
    Off,
}

impl Seat {
    #[must_use]
    pub fn named(var: &str) -> Self {
        if var == "container" {
            Self::Container
        } else {
            Self::Off
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Off => "off",
        }
    }
}

/// `<season>_<week>_<away>_<home>`, such as `2026_15_GB_CHI`: the shape the
/// Container accepts.
#[must_use]
pub fn is_game_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('_').collect();
    let [season, week, away, home] = parts.as_slice() else {
        return false;
    };
    let digits =
        |text: &str, len: usize| text.len() == len && text.bytes().all(|b| b.is_ascii_digit());
    let team =
        |text: &str| (2..=3).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_uppercase());
    digits(season, 4) && digits(week, 2) && team(away) && team(home)
}

/// The games `next` shows final that `previous` showed not final: the
/// finals to hand off. Nothing on the first poll (no `previous`), so a
/// deploy doesn't hand off yesterday's finals again.
#[must_use]
pub fn finals(previous: Option<&Scoreboard>, next: &Scoreboard) -> Vec<String> {
    let Some(previous) = previous else {
        return Vec::new();
    };
    let was_final = |game: &Game| {
        previous
            .games
            .iter()
            .find(|old| old.id == game.id)
            .map(|old| old.state == GameState::Final)
    };
    next.games
        .iter()
        .filter(|game| game.state == GameState::Final)
        .filter(|game| was_final(game) == Some(false))
        .filter(|game| is_game_id(&game.id))
        .map(|game| game.id.clone())
        .collect()
}

/// What the `Scoreboard` sends the `Oddsmaker`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handoff {
    pub games: Vec<String>,
}

/// What a try did, kept as counts only (the `Oddsmaker` logs nothing else).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Computations written to D1.
    pub written: u64,
    /// Tries that found the key unchanged.
    pub unchanged: u64,
    /// Tries the Container didn't answer.
    pub unanswered: u64,
    /// Answers that failed [`check`], dropped.
    pub refused: u64,
    /// Writes D1 refused.
    pub unwritten: u64,
    /// Finals dropped after [`GIVE_UP`] still missing from `games.csv`.
    pub gave_up: u64,
}

/// The finals waiting for `games.csv`: each game id with when the live
/// feed saw it final, in seconds since the epoch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub games: BTreeMap<String, u64>,
}

impl Pending {
    /// Adds the well-formed `ids` seen at `now`, each once (a game already
    /// pending keeps its first time), up to [`MAX_PENDING`].
    pub fn add(&mut self, ids: &[String], now: u64) {
        for id in ids.iter().filter(|id| is_game_id(id)) {
            if self.games.len() >= MAX_PENDING && !self.games.contains_key(id) {
                break;
            }
            self.games.entry(id.clone()).or_insert(now);
        }
    }

    /// Drops the games pending for [`GIVE_UP`] or longer at `now`, and says
    /// how many.
    pub fn give_up(&mut self, now: u64) -> u64 {
        let before = self.games.len();
        self.games.retain(|_, &mut seen| now < seen + GIVE_UP);
        (before - self.games.len()) as u64
    }

    /// Clears the games `games.csv` now has a score for.
    pub fn clear(&mut self, scored: &[String]) {
        for id in scored {
            self.games.remove(id);
        }
    }

    /// The pending ids, for an [`Ask`].
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        self.games.keys().cloned().collect()
    }

    /// Seconds from `now` to the next try: each game's next step after
    /// `now`, the soonest of them. `None` when nothing is pending, or every
    /// game is past its last step (the next try would only give up).
    #[must_use]
    pub fn next_try(&self, now: u64) -> Option<u64> {
        self.games
            .values()
            .filter_map(|&seen| {
                STEPS
                    .iter()
                    .map(|step| seen + step)
                    .find(|&at| at > now)
                    .or_else(|| (now < seen + GIVE_UP).then_some(seen + GIVE_UP))
            })
            .min()
            .map(|at| at - now)
    }
}

/// What the `Oddsmaker` asks the Container (`POST /compute`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ask {
    /// The inputs key D1 holds as current, if any.
    pub current: Option<String>,
    /// The pending games.
    pub pending: Vec<String>,
}

/// What the Container answers (`cli/src/compute/mod.rs` has the shape).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Answer {
    pub key: String,
    pub scored: Vec<String>,
    pub waiting: Vec<String>,
    pub guides: Option<Vec<serde_json::Value>>,
}

/// What a checked answer asks of D1.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The key is the current one: nothing to write.
    Unchanged,
    /// A whole new computation to write.
    New(Computation),
}

/// Why an answer is dropped.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the key isn't an inputs key")]
    BadKey,
    #[error("a scored or waiting game wasn't asked about")]
    NotAsked,
    #[error("a new key came with no guides")]
    NoGuides,
    #[error("a guide is {0} bytes, past {MAX_GUIDE}")]
    TooBig(usize),
    #[error("the guides aren't one computation: {0}")]
    NotAComputation(String),
    #[error("the guides name key {found}, the answer {expected}")]
    OtherKey { found: String, expected: String },
}

fn is_key(text: &str) -> bool {
    text.len() == 32 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Checks the Container's `answer` to `ask` before anything reaches D1: a
/// well-formed key; `scored` and `waiting` only name games it was asked
/// about; and for a new key, 32 well-formed guides of distinct teams, each
/// under [`MAX_GUIDE`] bytes, all naming that key.
///
/// # Errors
///
/// The first [`Refusal`]; the answer is then dropped and counted.
pub fn check(ask: &Ask, answer: &Answer) -> Result<Outcome, Refusal> {
    if !is_key(&answer.key) {
        return Err(Refusal::BadKey);
    }
    let asked = |id: &String| ask.pending.contains(id);
    if !answer.scored.iter().chain(&answer.waiting).all(asked) {
        return Err(Refusal::NotAsked);
    }
    if ask.current.as_deref() == Some(answer.key.as_str()) {
        return Ok(Outcome::Unchanged);
    }
    let Some(guides) = &answer.guides else {
        return Err(Refusal::NoGuides);
    };
    let mut rows = Vec::with_capacity(guides.len());
    for guide in guides {
        let text = guide.to_string();
        if text.len() > MAX_GUIDE {
            return Err(Refusal::TooBig(text.len()));
        }
        rows.push(Row::from_guide(&text).map_err(|e| Refusal::NotAComputation(e.to_string()))?);
    }
    let teams = rows.len();
    let computation =
        Computation::new(rows).map_err(|e| Refusal::NotAComputation(e.to_string()))?;
    // `Computation::new` keeps one row a team; a team twice is refused.
    if computation.rows().len() != teams {
        return Err(Refusal::NotAComputation(format!(
            "{teams} guides for {} teams",
            computation.rows().len()
        )));
    }
    if computation.key() != answer.key {
        return Err(Refusal::OtherKey {
            found: computation.key().to_owned(),
            expected: answer.key.clone(),
        });
    }
    Ok(Outcome::New(computation))
}

/// The one D1 batch for `computation`, made current at `at` (RFC 3339
/// UTC): a row a team, added unless the release step already added it,
/// then the current key. The migration's triggers refuse a current key
/// without all 32 rows, and the batch is one transaction, so a failure
/// leaves the old key current.
#[must_use]
pub fn writes(computation: &Computation, at: &str) -> Vec<Write> {
    let mut writes: Vec<Write> = computation
        .rows()
        .iter()
        .map(|row| {
            let insert = Insert::row(&ODDS)
                .value("inputs", row.inputs.as_str())
                .value("team", row.team.as_str())
                .value("season", i64::from(row.season))
                .value("computed_at", row.computed_at.as_str())
                .value("provisional", i64::from(row.provisional))
                .value("guide", row.guide.as_str());
            // An optional column left out is NULL.
            let insert = match row.week {
                Some(week) => insert.value("week", i64::from(week)),
                None => insert,
            };
            let insert = match &row.model {
                Some(model) => insert.value("model", model.as_str()),
                None => insert,
            };
            insert.or_update(&[]).into()
        })
        .collect();
    writes.push(
        Insert::row(&CURRENT)
            .value("slot", 1_i64)
            .value("inputs", computation.key())
            .value("set_at", at)
            .or_update(&["inputs", "set_at"])
            .into(),
    );
    writes
}

#[cfg(test)]
mod tests;
