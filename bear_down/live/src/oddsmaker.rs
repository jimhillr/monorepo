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

use crate::format::{FinalCheck, Game, GameState, Scoreboard};
use crate::odds::{CURRENT, ODDS, PROVISIONAL};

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

/// A final from our live feed that its second source agrees on (the
/// cross-check says `confirmed`): what fast-guide-refresh step 4 lets the
/// odds use before nflverse has it, as provisional odds for our own site
/// only (decision 0019 point 5). The Container reads the same shape
/// (`cli/src/compute/answer.rs`, `LiveFinal`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveFinal {
    pub id: String,
    pub away_score: u16,
    pub home_score: u16,
}

impl LiveFinal {
    fn of(game: &Game) -> Self {
        LiveFinal {
            id: game.id.clone(),
            away_score: game.away_score,
            home_score: game.home_score,
        }
    }
}

/// A confirmed final as `next` shows it: final, `confirmed`, well named.
fn confirmed_final(game: &Game) -> Option<LiveFinal> {
    (game.state == GameState::Final
        && game.final_check == FinalCheck::Confirmed
        && is_game_id(&game.id))
    .then(|| LiveFinal::of(game))
}

/// What changed in the second source's word on finals between two polls:
/// the finals `next` shows confirmed that `previous` didn't (or showed with
/// another score), and the games `previous` showed confirmed that `next`
/// no longer does (disputed, a changed score, or gone). Nothing on the
/// first poll, like [`finals`]. Production has no second source today
/// (`SECOND_SOURCE` is unset), so no final is ever `confirmed` and both
/// lists stay empty until one is added.
#[must_use]
pub fn confirmations(
    previous: Option<&Scoreboard>,
    next: &Scoreboard,
) -> (Vec<LiveFinal>, Vec<String>) {
    let Some(previous) = previous else {
        return (Vec::new(), Vec::new());
    };
    let before: Vec<LiveFinal> = previous.games.iter().filter_map(confirmed_final).collect();
    let now: Vec<LiveFinal> = next.games.iter().filter_map(confirmed_final).collect();
    let confirmed = now
        .iter()
        .filter(|final_| !before.contains(final_))
        .cloned()
        .collect();
    let withdrawn = before
        .iter()
        .filter(|old| !now.contains(old))
        .filter(|old| !now.iter().any(|new| new.id == old.id))
        .map(|old| old.id.clone())
        .collect();
    (confirmed, withdrawn)
}

/// What the `Scoreboard` sends the `Oddsmaker`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handoff {
    pub games: Vec<String>,
    /// Finals the second source just confirmed, with their scores.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub confirmed: Vec<LiveFinal>,
    /// Games whose confirmation was withdrawn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub withdrawn: Vec<String>,
}

impl Handoff {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.games.is_empty() && self.confirmed.is_empty() && self.withdrawn.is_empty()
    }
}

/// What a try did, kept as counts only (the `Oddsmaker` logs nothing else).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Computations written to D1.
    pub written: u64,
    /// Of those, provisional ones (fast-guide-refresh step 4). Missing in
    /// storage written before it.
    #[serde(default)]
    pub provisional: u64,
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
    /// Seconds spent asking the Container, start to answer, all tries: what
    /// it was billed for, about.
    #[serde(default)]
    pub container_seconds: u64,
    /// The last [`MAX_WAITS`] finals `games.csv` caught up with, oldest
    /// first.
    #[serde(default)]
    pub waits: Vec<Wait>,
}

impl Counts {
    /// Adds `waits`, keeping the last [`MAX_WAITS`].
    pub fn waited(&mut self, waits: Vec<Wait>) {
        self.waits.extend(waits);
        let extra = self.waits.len().saturating_sub(MAX_WAITS);
        self.waits.drain(..extra);
    }
}

/// How many [`Wait`]s are kept: two full weeks of finals.
pub const MAX_WAITS: usize = 32;

/// How long one final took to reach the odds. No game and no clock time, so
/// `/infoz` can say it without passing on the live feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wait {
    /// From the live feed showing the final to the end of the try that found
    /// it in `games.csv` (its odds are in D1 by then).
    pub seconds: u64,
    /// Whether that try wrote the odds. `false`: they were already in D1,
    /// from the game-day workflow.
    pub wrote: bool,
}

/// The finals waiting for `games.csv`: each game id with when the live
/// feed saw it final, in seconds since the epoch; the confirmed live
/// scores of those still waiting; and the provisional key last written.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub games: BTreeMap<String, u64>,
    /// Confirmed live finals of pending games, by id (fast-guide-refresh
    /// step 4). Missing in storage written before it.
    #[serde(default)]
    pub live: BTreeMap<String, LiveFinal>,
    /// The provisional computation's key the `Oddsmaker` last wrote, sent as
    /// `known` so the Container doesn't make it again.
    #[serde(default)]
    pub provisional: Option<String>,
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

    /// Takes in what a [`Handoff`] says at `now`: new finals, finals the
    /// second source confirmed (pending too, if they weren't), and
    /// confirmations withdrawn.
    pub fn take(&mut self, handoff: &Handoff, now: u64) {
        self.add(&handoff.games, now);
        for final_ in &handoff.confirmed {
            self.add(std::slice::from_ref(&final_.id), now);
            if self.games.contains_key(&final_.id) {
                self.live.insert(final_.id.clone(), final_.clone());
            }
        }
        for id in &handoff.withdrawn {
            self.live.remove(id);
        }
    }

    /// Drops the games pending for [`GIVE_UP`] or longer at `now`, and says
    /// how many.
    pub fn give_up(&mut self, now: u64) -> u64 {
        let before = self.games.len();
        self.games.retain(|_, &mut seen| now < seen + GIVE_UP);
        let games = &self.games;
        self.live.retain(|id, _| games.contains_key(id));
        (before - self.games.len()) as u64
    }

    /// Clears the games `games.csv` now has a score for.
    pub fn clear(&mut self, scored: &[String]) {
        for id in scored {
            self.games.remove(id);
            self.live.remove(id);
        }
    }

    /// The [`Wait`] of each pending game `scored` names, for a try that
    /// ended at `now` and `wrote` new odds or found them there. Call it
    /// before [`Pending::clear`].
    #[must_use]
    pub fn waits(&self, scored: &[String], now: u64, wrote: bool) -> Vec<Wait> {
        scored
            .iter()
            .filter_map(|id| self.games.get(id))
            .map(|&seen| Wait {
                seconds: now.saturating_sub(seen),
                wrote,
            })
            .collect()
    }

    /// How long the oldest pending final has waited at `now`, in seconds.
    #[must_use]
    pub fn oldest(&self, now: u64) -> Option<u64> {
        self.games
            .values()
            .min()
            .map(|&seen| now.saturating_sub(seen))
    }

    /// The pending ids, for an [`Ask`].
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        self.games.keys().cloned().collect()
    }

    /// The confirmed live finals of pending games, for an [`Ask`].
    #[must_use]
    pub fn live_finals(&self) -> Vec<LiveFinal> {
        self.live
            .values()
            .filter(|final_| self.games.contains_key(&final_.id))
            .cloned()
            .collect()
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
    /// The confirmed live finals of pending games.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub live: Vec<LiveFinal>,
    /// The provisional key last written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known: Option<String>,
}

/// What the Container answers (`cli/src/compute/mod.rs` has the shape).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Answer {
    pub key: String,
    pub scored: Vec<String>,
    pub waiting: Vec<String>,
    /// The waiting games the Container simulated with their live score:
    /// a provisional computation when not empty.
    #[serde(default)]
    pub provisional: Vec<String>,
    pub guides: Option<Vec<serde_json::Value>>,
}

/// What a checked answer asks of D1.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The key is the current one, or the provisional one already written:
    /// nothing to write.
    Unchanged,
    /// A whole new computation to write and make current.
    New(Computation),
    /// A whole provisional computation: written, never made current
    /// (decision 0019 point 5).
    Provisional(Computation),
}

/// Why an answer is dropped.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the key isn't an inputs key")]
    BadKey,
    #[error("a scored or waiting game wasn't asked about")]
    NotAsked,
    #[error("a provisional game wasn't a confirmed live final still waiting")]
    NotLive,
    #[error("the guides' provisional mark doesn't match the answer's")]
    ProvisionalMismatch,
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
/// under [`MAX_GUIDE`] bytes, all naming that key. A provisional answer
/// names only confirmed live finals it was asked about that `games.csv`
/// still lacks, and its guides are all provisional; any other answer's are
/// all not.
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
    let provisional = !answer.provisional.is_empty();
    let live =
        |id: &String| answer.waiting.contains(id) && ask.live.iter().any(|final_| &final_.id == id);
    if !answer.provisional.iter().all(live) {
        return Err(Refusal::NotLive);
    }
    let made = if provisional {
        &ask.known
    } else {
        &ask.current
    };
    if made.as_deref() == Some(answer.key.as_str()) {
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
    if computation.is_provisional() != provisional {
        return Err(Refusal::ProvisionalMismatch);
    }
    Ok(if provisional {
        Outcome::Provisional(computation)
    } else {
        Outcome::New(computation)
    })
}

/// The one D1 batch for `computation`, made current at `at` (RFC 3339
/// UTC): a row a team, added unless the release step already added it,
/// then the current key, or for a provisional computation the provisional
/// key (decision 0019 point 5: it never becomes current). The migration's triggers refuse a current key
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
    let pointer = if computation.is_provisional() {
        &PROVISIONAL
    } else {
        &CURRENT
    };
    writes.push(
        Insert::row(pointer)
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
