//! The `Oddsmaker` Durable Object (Bear Down decision 0019 point 7, seat b;
//! the rules are in `src/oddsmaker.rs`). The `Scoreboard` hands it finals
//! ([`hand_off`]); on its alarm it starts the odds Container, asks it for a
//! computation, checks the answer and writes it to D1 through the `DB`
//! binding. It holds no credential and logs only counts.
//!
//! As the Container's only caller it also fetches the morning's injury
//! reports for the `Injuries` object ([`injuries`], `src/injuries.rs`).
//! Then, and after each final it finds in nflverse's games, it asks for the
//! standings too and keeps them for `GET /api/standings` and `/api/results`
//! ([`kept`], `src/standings.rs`), and for the Stats and Matchups pages for
//! `GET /api/stats`, `/api/matchups` and each team's (`src/pages.rs`).
//!
//! Behind `ODDS_SEAT`: with the seat `off` (as it ships) the `Scoreboard`
//! hands nothing off and an alarm does nothing.

use std::cell::Cell;
use std::time::Duration;

use product_db::ProductDb;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use worker::js_sys::JSON;
use worker::{
    Container, Delay, DurableObject, Env, Headers, Method, Request, RequestInit, Response, Result,
    State, console_log, durable_object,
};

use super::{fans, headers, now, text, var};
use crate::odds::{self, CurrentRow};
use crate::oddsmaker::{self, Answer, Ask, Counts, Handoff, Outcome, Pending, Seat};
use crate::pages::{self, Section};
use crate::standings::{self, Tally};
use crate::time;

const PENDING: &str = "pending";
const COUNTS: &str = "counts";
/// The kept standings page and finals, each as its route answers it, and
/// how the asks went.
const STANDINGS: &str = "standings";
const RESULTS: &str = "results";
const STANDINGS_TALLY: &str = "standings_tally";
/// The port `bear_down compute serve` listens on (`cli/src/compute/mod.rs`).
const PORT: u16 = 8080;
/// How many times to try the Container's port while it starts, a second
/// apart.
const START_TRIES: u32 = 30;
/// The most bytes of answer read: 32 guides at [`oddsmaker::MAX_GUIDE`].
const MAX_ANSWER: usize = 33 * oddsmaker::MAX_GUIDE;

fn seat(env: &Env) -> Seat {
    Seat::named(&var(env, "ODDS_SEAT"))
}

fn stub(env: &Env) -> Result<worker::Stub> {
    env.durable_object("ODDSMAKER")?
        .id_from_name("odds")?
        .get_stub()
}

/// Hands `handoff` (games that just went final, and finals the second
/// source confirmed or stopped confirming) to the `Oddsmaker`, when the
/// seat is on. Quick, so the `Scoreboard`'s poll stays fast; a failure is only
/// logged (the game-day workflow still computes the odds).
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the Oddsmaker Durable Object (no network)"
)]
pub async fn hand_off(env: &Env, handoff: Handoff) {
    if handoff.is_empty() || seat(env) == Seat::Off {
        return;
    }
    let count = handoff.games.len() + handoff.confirmed.len() + handoff.withdrawn.len();
    let sent = async {
        let body =
            serde_json::to_string(&handoff).map_err(|e| worker::Error::RustError(e.to_string()))?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post).with_body(Some(body.into()));
        let req = Request::new_with_init("https://oddsmaker/final", &init)?;
        stub(env)?.fetch_with_request(req).await.map(drop)
    };
    if let Err(e) = sent.await {
        console_log!("odds hand-off of {count} games failed: {e}");
    }
}

/// Whether the odds Container may be started.
pub fn is_on(env: &Env) -> bool {
    seat(env) == Seat::Container
}

/// The injuries page as the Container writes it now
/// (`cli/src/compute/injuries.rs`), or why not.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the Oddsmaker Durable Object (no network)"
)]
pub async fn injuries(env: &Env) -> std::result::Result<String, String> {
    let asked = async {
        let mut init = RequestInit::new();
        init.with_method(Method::Post);
        let req = Request::new_with_init("https://oddsmaker/injuries", &init)?;
        let mut res = stub(env)?.fetch_with_request(req).await?;
        Ok::<_, worker::Error>((res.status_code(), res.text().await?))
    };
    match asked.await {
        Ok((200, page)) => Ok(page),
        Ok((_, why)) => Err(why),
        Err(e) => Err(e.to_string()),
    }
}

/// `GET /api/standings`, `/api/results` or a page of a [`Section`] on the
/// site's own host: what is kept at the `Oddsmaker`'s `route`, or `204` when
/// nothing is yet.
pub async fn kept(req: &Request, env: &Env, route: &str) -> Result<Response> {
    if !fans::on_the_site(req, env)? {
        return text("not found\n", 404, "no-store");
    }
    let mut kept = stub(env)?
        .fetch_with_str(&format!("https://oddsmaker{route}"))
        .await?;
    if kept.status_code() != 200 {
        let h = headers("text/plain; charset=utf-8", "no-store")?;
        return Ok(Response::empty()?.with_status(204).with_headers(h));
    }
    // A new final shows within a minute, as the odds do.
    let h = headers("application/json", "public, max-age=60")?;
    Ok(Response::ok(kept.text().await?)?.with_headers(h))
}

/// The `Oddsmaker`'s counts and how many finals are pending, for `/infoz`;
/// `None` with the seat off or when it can't be read. Counts and waits only:
/// no game, no score.
pub async fn tally(env: &Env) -> Option<serde_json::Value> {
    if seat(env) == Seat::Off {
        return None;
    }
    let read = async {
        stub(env)?
            .fetch_with_str("https://oddsmaker/tally")
            .await?
            .json()
            .await
    };
    match read.await {
        Ok(tally) => Some(tally),
        Err(e) => {
            console_log!("odds tally read failed: {e}");
            None
        }
    }
}

// The two parts of the runtime's Container that Durable Object scheduling
// needs and workers-rs 0.9 doesn't bind: `images` (every image of the
// `[[containers]]` entry, by name) and `start` with an image and instance
// type, which `worker::ContainerStartupOptions` can't carry.
#[wasm_bindgen]
extern "C" {
    type ScheduledContainer;

    #[wasm_bindgen(method, getter)]
    fn images(this: &ScheduledContainer) -> JsValue;

    #[wasm_bindgen(method, catch)]
    fn start(this: &ScheduledContainer, options: &JsValue) -> std::result::Result<(), JsValue>;
}

fn js_text(value: &JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}

/// Starts the odds Container from its named image on its instance type
/// ([`oddsmaker::start_options`]).
fn start(container: &Container) -> std::result::Result<(), String> {
    let runtime: &ScheduledContainer = container.as_ref().unchecked_ref();
    let images = JSON::stringify(&runtime.images())
        .ok()
        .and_then(|text| text.as_string())
        .unwrap_or_default();
    let images = serde_json::from_str(&images).unwrap_or_default();
    let options = oddsmaker::start_options(&images)?;
    let options = JSON::parse(&options.to_string()).map_err(|e| js_text(&e))?;
    runtime.start(&options).map_err(|e| js_text(&e))
}

/// Starts the Container when it isn't running and posts `body` to `path`,
/// trying its port while it starts: its answer, whole. The Container is reachable only
/// through this Durable Object. (`worker::Fetcher::fetch` isn't on the
/// effect list yet: standards/issues/effects-container-fetcher.md.)
async fn ask_container(
    state: &State,
    path: &str,
    body: &str,
) -> std::result::Result<String, String> {
    let container = state
        .container()
        .ok_or("no container is configured for the Oddsmaker")?;
    if !container.running() {
        start(&container)?;
    }
    let port = container.get_tcp_port(PORT).map_err(|e| e.to_string())?;
    let url = format!("http://container{path}");
    let mut last = String::new();
    for _ in 0..START_TRIES {
        let h = Headers::new();
        h.set("Content-Type", "application/json")
            .map_err(|e| e.to_string())?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(h)
            .with_body(Some(body.into()));
        match port.fetch(&url, Some(init)).await {
            Ok(mut res) => {
                let status = res.status_code();
                let text = res.text().await.map_err(|e| e.to_string())?;
                if status != 200 {
                    return Err(format!("the Container answered HTTP {status}"));
                }
                if text.len() > MAX_ANSWER {
                    return Err(format!("the answer is {} bytes", text.len()));
                }
                return Ok(text);
            }
            // Not listening yet: the Container is still starting.
            Err(e) => last = e.to_string(),
        }
        Delay::from(Duration::from_secs(1)).await;
    }
    Err(format!("the Container didn't answer: {last}"))
}

/// The one `Oddsmaker` (`id_from_name("odds")`): finals that land together
/// are one batch, and two computations never run at once.
#[durable_object(alarm)]
pub struct Oddsmaker {
    state: State,
    env: Env,
    /// How many turns need the Container now. A computation and the
    /// morning's pages can overlap, and only the last one stops it.
    asking: Cell<u32>,
}

impl Oddsmaker {
    /// A stored value, kept as JSON text (as the `Scoreboard` keeps its own).
    async fn load<T: serde::de::DeserializeOwned + Default>(&self, key: &str) -> Result<T> {
        let text: Option<String> = self.state.storage().get(key).await?;
        Ok(text
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default())
    }

    async fn save<T: serde::Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let text =
            serde_json::to_string(value).map_err(|e| worker::Error::RustError(e.to_string()))?;
        self.state.storage().put(key, text).await
    }

    /// Asks the Container, within a [`Self::hold`].
    async fn ask(&self, path: &str, body: &str) -> std::result::Result<String, String> {
        ask_container(&self.state, path, body).await
    }

    /// Runs `turn`, whose asks share one start of the Container, and stops
    /// it once nothing else needs it.
    async fn hold<T>(&self, turn: impl Future<Output = T>) -> T {
        self.asking.set(self.asking.get() + 1);
        let done = turn.await;
        self.asking.set(self.asking.get().saturating_sub(1));
        if self.asking.get() == 0
            && let Some(container) = self.state.container()
            && container.running()
        {
            // A failure here only costs time.
            let _ = container.destroy(None).await;
        }
        done
    }

    /// The Container's injuries page, and while it is up every other page
    /// it can bring up to date. nflverse adds the night's stats before its
    /// injury reports.
    async fn morning(&self) -> std::result::Result<String, String> {
        let page = self.ask("/injuries", "").await;
        self.refresh_standings().await;
        for section in Section::ALL {
            self.refresh(section).await;
        }
        page
    }

    /// Reads the standings and the finals now and keeps them. A failure is
    /// logged and counted and the last good ones stay; the next final or
    /// morning asks again.
    async fn refresh_standings(&self) {
        let answer = match self.ask("/standings", "").await {
            Ok(answer) => standings::check(&answer).map_err(str::to_owned),
            Err(e) => Err(e),
        };
        if let Err(e) = &answer {
            console_log!("standings: {e}");
        }
        if let Err(e) = self.keep_standings(answer.ok().as_ref()).await {
            console_log!("standings not kept: {e}");
        }
    }

    async fn keep_standings(&self, answer: Option<&standings::Answer>) -> Result<()> {
        if let Some(answer) = answer {
            self.save(STANDINGS, &answer.page()).await?;
            self.save(RESULTS, &answer.results).await?;
        }
        let mut tally: Tally = self.load(STANDINGS_TALLY).await?;
        tally.asked(answer);
        self.save(STANDINGS_TALLY, &tally).await
    }

    /// The same for every page of `section`.
    async fn refresh(&self, section: Section) {
        let name = section.name();
        let answer = match self.ask(&format!("/{name}"), "").await {
            Ok(answer) => pages::check(&answer).map_err(str::to_owned),
            Err(e) => Err(e),
        };
        if let Err(e) = &answer {
            console_log!("{name}: {e}");
        }
        if let Err(e) = self.keep(section, answer.ok().as_ref()).await {
            console_log!("{name} not kept: {e}");
        }
    }

    async fn keep(&self, section: Section, answer: Option<&pages::Answer>) -> Result<()> {
        if let Some(answer) = answer {
            for (key, page) in answer.kept(section) {
                self.save(&key, &page).await?;
            }
        }
        let mut tally: pages::Tally = self.load(&section.tally_key()).await?;
        tally.asked(answer);
        self.save(&section.tally_key(), &tally).await
    }

    async fn compute(&self, ask: &Ask) -> std::result::Result<Answer, String> {
        let body = serde_json::to_string(ask).map_err(|e| e.to_string())?;
        let answer = self.ask("/compute", &body).await?;
        serde_json::from_str(&answer).map_err(|e| e.to_string())
    }

    async fn pending(&self) -> Result<Pending> {
        self.load(PENDING).await
    }

    /// Sets the alarm for the next try, or clears it when nothing is left.
    async fn schedule(&self, pending: &Pending, now: u64) -> Result<()> {
        let storage = self.state.storage();
        match pending.next_try(now) {
            Some(wait) => {
                let wait_ms = i64::try_from(wait * 1000).unwrap_or(i64::MAX);
                storage.set_alarm(wait_ms).await
            }
            None => storage.delete_alarm().await,
        }
    }

    /// The alarm's turn: one try when a final is pending, and the standings
    /// and the matchups once `games.csv` has one.
    async fn turn(&self) -> Result<()> {
        let mut counts: Counts = self.load(COUNTS).await?;
        let mut pending = self.pending().await?;
        let mut found = false;
        counts.gave_up += pending.give_up(now());
        if !pending.games.is_empty() {
            let tried = self.attempt(&pending, &mut counts).await;
            // Read again: finals handed off during the try are kept.
            pending = self.pending().await?;
            found = !tried.scored.is_empty();
            counts.waited(pending.waits(&tried.scored, now(), tried.wrote));
            pending.clear(&tried.scored);
            if tried.provisional.is_some() {
                pending.provisional = tried.provisional;
            }
        }
        self.save(PENDING, &pending).await?;
        self.save(COUNTS, &counts).await?;
        console_log!(
            "odds: {} pending, {} confirmed live; written {} ({} provisional), unchanged {}, unanswered {}, refused {}, unwritten {}, gave up {}",
            pending.games.len(),
            pending.live.len(),
            counts.written,
            counts.provisional,
            counts.unchanged,
            counts.unanswered,
            counts.refused,
            counts.unwritten,
            counts.gave_up
        );
        self.schedule(&pending, now()).await?;
        // Last, so it can't undo the odds or hold up their next try.
        if found {
            self.refresh_standings().await;
            // nflverse adds a game's stats overnight, so those wait for the
            // morning.
            self.refresh(Section::Matchups).await;
        }
        Ok(())
    }

    /// One try: ask, check, write. Says which count it adds to, which
    /// games `games.csv` now has, and the provisional key it wrote, if any.
    async fn attempt(&self, pending: &Pending, counts: &mut Counts) -> Tried {
        let db = ProductDb::open(&self.env).ok();
        let current = match &db {
            Some(db) => db
                .first::<CurrentRow>(&odds::current_key())
                .await
                .ok()
                .flatten()
                .map(|row| row.inputs),
            None => None,
        };
        let ask = Ask {
            current,
            pending: pending.ids(),
            live: pending.live_finals(),
            known: pending.provisional.clone(),
        };
        let asked_at = now();
        let asked = self.compute(&ask).await;
        counts.container_seconds += now().saturating_sub(asked_at);
        let answer = match asked {
            Ok(answer) => answer,
            Err(e) => {
                console_log!("odds: {e}");
                counts.unanswered += 1;
                return Tried::default();
            }
        };
        let computation = match oddsmaker::check(&ask, &answer) {
            Err(e) => {
                console_log!("odds: answer refused: {e}");
                counts.refused += 1;
                return Tried::default();
            }
            Ok(Outcome::Unchanged) => {
                counts.unchanged += 1;
                return Tried {
                    scored: answer.scored,
                    provisional: None,
                    wrote: false,
                };
            }
            Ok(Outcome::New(computation) | Outcome::Provisional(computation)) => computation,
        };
        let at = time::format(now());
        let written = match &db {
            Some(db) => db
                .write(&oddsmaker::writes(&computation, &at))
                .await
                .map_err(|e| e.to_string()),
            None => Err("no DB binding".to_owned()),
        };
        match written {
            Ok(()) => {
                counts.written += 1;
                let provisional = computation.is_provisional().then(|| {
                    counts.provisional += 1;
                    computation.key().to_owned()
                });
                Tried {
                    scored: answer.scored,
                    provisional,
                    wrote: true,
                }
            }
            Err(e) => {
                console_log!("odds: D1 write failed: {e}");
                counts.unwritten += 1;
                Tried::default()
            }
        }
    }
}

/// What one try found: the games `games.csv` now has, the provisional key
/// written, if any, and whether it wrote odds.
#[derive(Default)]
struct Tried {
    scored: Vec<String>,
    provisional: Option<String>,
    wrote: bool,
}

impl DurableObject for Oddsmaker {
    fn new(state: State, env: Env) -> Self {
        Self {
            state,
            env,
            asking: Cell::new(0),
        }
    }

    /// Internal only, reached through the `ODDSMAKER` binding:
    /// `POST /final` with a [`Handoff`] adds its games to the pending set
    /// and sets the first try's alarm when none is set, `GET /tally` reads
    /// the counts, `GET /standings`, `GET /results` and `GET` of a
    /// [`Section`]'s page what is kept (404 when nothing is), and `POST
    /// /injuries` answers the Container's injuries page. Nothing else.
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        if req.path() == "/tally" && req.method() == Method::Get {
            let counts: Counts = self.load(COUNTS).await?;
            let pending = self.pending().await?;
            return Response::from_json(&serde_json::json!({
                "pending": pending.games.len(),
                "oldest_pending_seconds": pending.oldest(now()),
                "counts": counts,
                "standings": self.load::<Tally>(STANDINGS_TALLY).await?,
                "stats": self.load::<pages::Tally>(&Section::Stats.tally_key()).await?,
                "matchups": self.load::<pages::Tally>(&Section::Matchups.tally_key()).await?,
            }));
        }
        let kept = match req.path().as_str() {
            "/standings" => Some(STANDINGS.to_owned()),
            "/results" => Some(RESULTS.to_owned()),
            path => pages::at(path).map(|(section, team)| section.key(team)),
        };
        if let Some(key) = kept.filter(|_| req.method() == Method::Get) {
            return match self.state.storage().get::<String>(&key).await? {
                Some(kept) => Response::ok(kept),
                None => Ok(Response::ok("none kept")?.with_status(404)),
            };
        }
        if req.path() == "/injuries" && req.method() == Method::Post {
            return match self.hold(self.morning()).await {
                Ok(page) => Response::ok(page),
                Err(e) => Ok(Response::ok(e)?.with_status(502)),
            };
        }
        if req.path() != "/final" || req.method() != Method::Post {
            return Ok(Response::ok("not found")?.with_status(404));
        }
        let Ok(handoff) = req.json::<Handoff>().await else {
            return Ok(Response::ok("bad hand-off")?.with_status(400));
        };
        let now = now();
        let mut pending = self.pending().await?;
        pending.take(&handoff, now);
        self.save(PENDING, &pending).await?;
        if self.state.storage().get_alarm().await?.is_none() {
            self.schedule(&pending, now).await?;
        }
        Ok(Response::ok("pending")?.with_status(202))
    }

    async fn alarm(&self) -> Result<Response> {
        if seat(&self.env) == Seat::Off {
            return Response::ok("seat off");
        }
        self.hold(self.turn()).await?;
        Response::ok("tried")
    }
}
