//! The Workers runtime side: the public Worker routes requests, and the
//! `Scoreboard` Durable Object polls the source on alarms, stores the file
//! and counts what it serves. No `console_log!` of anything about a fan:
//! the Worker keeps no per-fan logs.

use std::cell::RefCell;
use std::future::{Future, ready};

use pay_gate::client::Client;
use pay_gate::limits::{Clients, Share};
use pay_gate::pass::Pass;
use pay_gate::{answer, pass, turnstile};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use worker::{
    Context, DurableObject, Env, Error, Fetch, Headers, Request, RequestInit, Response, Result,
    State, WebSocket, WebSocketIncomingMessage, console_log, durable_object, event,
};

use crate::board;
use crate::budget::{Allowance, Budget, Counter, DAILY_CAP};
use crate::clients::{CLIENT_DAILY_SHARE, LIMITS, READS_PER_MINUTE};
use crate::crosscheck;
use crate::deadline::ANSWER_WITHIN;
use crate::format::{FORMAT, FeedState, Scoreboard as File};
use crate::gate::{self, KeyCache, Keys, Limiter};
use crate::reply_check::{ReplyCheck, Tally};
use crate::routes::{self, Route, SECURITY_HEADERS};
use crate::sample::{self, Kept, Samples};
use crate::schedule;
use crate::source::{self, Source, SourceError};
use crate::verifier::Verifier;

mod ask;
mod fans;
mod injuries;
mod odds;
mod oddsmaker;
mod push;
mod recorder;
mod staff;
mod visits;
mod watch;

const BOARD: &str = "board";
const BUDGET: &str = "budget";
const SECOND_AT: &str = "second_at";
/// The kept replies' index, the latest reply, and each status-change reply
/// at `sample/<slot>` (`src/sample.rs`).
const SAMPLES: &str = "samples";
const SAMPLE_LATEST: &str = "sample/latest";
const SAMPLE_SLOT: &str = "sample/";
/// What the adapter understood of the replies so far (`src/reply_check.rs`).
const REPLY_CHECK: &str = "reply_check";
/// The var naming the one game day the replies are kept for; empty is off.
const SAMPLE_DAY: &str = "RECORD_REPLY_DAY";
/// The least time between two asks of the second source, in seconds, so a
/// keyed free plan's limit holds whatever its seat is.
const SECOND_EVERY: u64 = 60;
const USER_AGENT: &str = "jimhillr-bear-down";
/// The Worker secret holding BALLDONTLIE's API key.
const KEY_SECRET: &str = "BALLDONTLIE_API_KEY";
/// The Worker secret holding the Turnstile widget's secret key, made by
/// Infra Mint (`infra/docs/secrets.toml`, `bear-down-turnstile`). Without
/// it `POST /v1/pass` answers `pass_unavailable`.
const TURNSTILE_SECRET: &str = "TURNSTILE_SECRET_KEY";
const PASS_KEYS: &str = "pass_keys";
/// The id of a pass the Worker has checked travels to the Durable Object in
/// this header, to count the pass's calls. Only this Worker can reach the
/// object, so the object doesn't check the pass again.
const PASS_ID_HEADER: &str = "X-Jimhillr-Pass-Id";
/// Cloudflare's header with the caller's address, which a caller can't set.
const ADDRESS_HEADER: &str = "CF-Connecting-IP";
/// The caller's address travels from the Worker to the Durable Object in
/// this header, only so the object can bind a new pass to the client and
/// count its share (`src/clients.rs`); the object hashes it and never keeps
/// it.
const CLIENT_HEADER: &str = "X-Jimhillr-Client";
/// The most a pass request body may be: a Turnstile token and its JSON.
const MAX_PASS_BODY: usize = 4096;

thread_local! {
    /// This Worker's copy of the pass keys, read from the `Scoreboard`
    /// object at most once a minute (`src/gate.rs`).
    static KEY_CACHE: RefCell<KeyCache> = RefCell::new(KeyCache::default());
}

fn now() -> u64 {
    worker::Date::now().as_millis() / 1000
}

fn var(env: &Env, name: &str) -> String {
    env.var(name)
        .map_or_else(|_| String::new(), |v| v.to_string())
}

fn headers(content_type: &str, cache: &str) -> Result<Headers> {
    let h = Headers::new();
    for (name, value) in SECURITY_HEADERS {
        h.set(name, value)?;
    }
    h.set("Content-Type", content_type)?;
    h.set("Cache-Control", cache)?;
    Ok(h)
}

fn text(body: &str, status: u16, cache: &str) -> Result<Response> {
    Ok(Response::ok(body)?
        .with_status(status)
        .with_headers(headers("text/plain; charset=utf-8", cache)?))
}

fn json(body: String, cache: &str) -> Result<Response> {
    Ok(Response::ok(body)?.with_headers(headers("application/json", cache)?))
}

fn cors(h: &Headers, req: &Request, env: &Env) -> Result<()> {
    let origin = req.headers().get("Origin")?;
    let allowed = var(env, "ALLOWED_ORIGIN");
    if let Some(o) = routes::allow_origin(origin.as_deref(), &allowed) {
        h.set("Access-Control-Allow-Origin", o)?;
        h.set("Access-Control-Allow-Methods", "GET, HEAD, POST")?;
        h.set(
            "Access-Control-Allow-Headers",
            "Authorization, Content-Type, If-None-Match",
        )?;
        h.set("Access-Control-Expose-Headers", "ETag")?;
        // One preflight every two hours per page (cost decision 0005).
        h.set("Access-Control-Max-Age", "7200")?;
        h.set("Vary", "Origin")?;
    }
    Ok(())
}

/// A JSON answer with a status, readable by the page (CORS), never cached.
fn json_status(body: String, status: u16, req: &Request, env: &Env) -> Result<Response> {
    let h = headers("application/json", "no-store")?;
    cors(&h, req, env)?;
    Ok(Response::ok(body)?.with_status(status).with_headers(h))
}

/// `403 site_only`: the scores are for the site only (cost decision 0005).
fn site_only(req: &Request, env: &Env) -> Result<Response> {
    let docs = format!("{}/", var(env, "ALLOWED_ORIGIN"));
    json_status(answer::site_only(&docs), 403, req, env)
}

fn scoreboard_stub(env: &Env) -> Result<worker::Stub> {
    env.durable_object("SCOREBOARD")?
        .id_from_name("nfl")?
        .get_stub()
}

/// The pass keys: this Worker's copy, or read from the Durable Object.
async fn pass_keys(env: &Env, now: u64) -> Result<Vec<pass::Key>> {
    if let Some(keys) = KEY_CACHE.with(|c| c.borrow_mut().get(now)) {
        return Ok(keys);
    }
    let mut res = scoreboard_stub(env)?
        .fetch_with_str("https://scoreboard/keys")
        .await?;
    let keys = res.json::<Keys>().await?.usable();
    KEY_CACHE.with(|c| c.borrow_mut().put(keys.clone(), now));
    Ok(keys)
}

/// Checks the request's pass here, before any Durable Object request: a
/// missing or malformed pass, or one minted for another client, is refused
/// with `403 site_only` (cost decision 0006 point 6).
async fn checked_pass(req: &Request, env: &Env) -> Result<std::result::Result<Pass, Response>> {
    let header = req.headers().get("Authorization")?;
    checked_token(pay_gate::bearer(header.as_deref()), req, env).await
}

/// [`checked_pass`] for a token wherever the request carries it.
async fn checked_token(
    token: Option<&str>,
    req: &Request,
    env: &Env,
) -> Result<std::result::Result<Pass, Response>> {
    let Some(token) = token else {
        return Ok(Err(site_only(req, env)?));
    };
    let now = now();
    let keys = match pass_keys(env, now).await {
        Ok(keys) => keys,
        Err(e) => {
            console_log!("reading the pass keys failed: {e}");
            let body = answer::pass_unavailable();
            return Ok(Err(json_status(body, 503, req, env)?));
        }
    };
    let client = Client::of(req.headers().get(ADDRESS_HEADER)?.as_deref());
    match pass::check(token, &keys, &var(env, "PASS_AUDIENCE"), &client, now) {
        Ok(valid) => Ok(Ok(valid)),
        Err(_) => Ok(Err(site_only(req, env)?)),
    }
}

/// Asks the Durable Object at `path`, with a checked pass's id when there is
/// one, and relays its answer and status with the page's CORS headers.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the scoreboard Durable Object (no network)"
)]
async fn from_board(
    req: &Request,
    env: &Env,
    path: &str,
    pass: Option<&Pass>,
    cache: &str,
) -> Result<Response> {
    let h = Headers::new();
    if let Some(p) = pass {
        h.set(PASS_ID_HEADER, &p.id)?;
    }
    if let Some(ip) = req.headers().get(ADDRESS_HEADER)? {
        h.set(CLIENT_HEADER, &ip)?;
    }
    let mut init = RequestInit::new();
    init.with_headers(h);
    let inner_req = Request::new_with_init(&format!("https://scoreboard{path}"), &init)?;
    let mut inner = scoreboard_stub(env)?.fetch_with_request(inner_req).await?;
    let status = inner.status_code();
    let body = inner.text().await?;
    let cache = if status == 200 { cache } else { "no-store" };
    let h = headers("application/json", cache)?;
    cors(&h, req, env)?;
    Ok(Response::ok(body)?.with_status(status).with_headers(h))
}

#[derive(Deserialize)]
struct PassAsk {
    token: String,
}

/// `POST /v1/pass`: the page's Turnstile token in, a site pass out. The
/// `Origin` check is a first filter only; Turnstile's answer is the guard.
#[expect(
    clippy::disallowed_methods,
    reason = "verifies a Turnstile token with Cloudflare siteverify (src/verifier.rs)"
)]
async fn mint_pass(mut req: Request, env: &Env) -> Result<Response> {
    let turnstile_seat = Verifier::of(
        &var(env, "ALLOWED_ORIGIN"),
        &var(env, "JIMHILLR_PERF"),
        &var(env, "SITEVERIFY_STUB"),
    );
    let origin = req.headers().get("Origin")?;
    if !turnstile_seat.sent_from_the_site(origin.as_deref()) {
        return site_only(&req, env);
    }
    let Ok(secret) = env.secret(TURNSTILE_SECRET).map(|s| s.to_string()) else {
        return json_status(answer::pass_unavailable(), 503, &req, env);
    };
    let body = req.text().await.unwrap_or_default();
    let token = (body.len() <= MAX_PASS_BODY)
        .then(|| serde_json::from_str::<PassAsk>(&body).ok())
        .flatten()
        .map(|a| a.token)
        .filter(|t| turnstile::plausible_token(t));
    let Some(token) = token else {
        return site_only(&req, env);
    };
    let h = Headers::new();
    h.set("Content-Type", "application/json")?;
    let mut init = RequestInit::new();
    init.with_method(worker::Method::Post)
        .with_headers(h)
        .with_body(Some(turnstile::request_body(&secret, &token).into()));
    let verified = match Request::new_with_init(&turnstile_seat.url, &init) {
        Ok(r) => match Fetch::Request(r).send().await {
            Ok(mut res) => res.text().await.ok(),
            Err(_) => None,
        },
        Err(_) => None,
    };
    let Some(verified) = verified else {
        // Turnstile unreachable: the page shows what it can without scores.
        console_log!("turnstile siteverify unreachable");
        return json_status(answer::pass_unavailable(), 503, &req, env);
    };
    if turnstile::check(&verified, &turnstile_seat.site_host).is_err() {
        return site_only(&req, env);
    }
    from_board(&req, env, "/pass", None, "no-store").await
}

/// [`mint_pass`], or `503 pass_unavailable` when it takes too long, so a
/// silent Turnstile never leaves the page waiting. Answering ends whatever
/// the request still had open.
async fn pass_in_time(req: Request, env: &Env) -> Result<Response> {
    let late = json_status(answer::pass_unavailable(), 503, &req, env)?;
    if let Some(answered) = ask::in_time(mint_pass(req, env)).await {
        return answered;
    }
    console_log!("no pass in {ANSWER_WITHIN} seconds");
    Ok(late)
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let method = req.method().to_string();
    let path = req.path();
    match routes::route(&method, &path) {
        Route::Scoreboard => {
            if !gate::legacy_open(&var(&env, "LEGACY_OPEN")) {
                return site_only(&req, &env);
            }
            // The file's age is in it; browsers may reuse it for 5 seconds.
            from_board(&req, &env, "/serve", None, "public, max-age=5").await
        }
        Route::PassedScoreboard => {
            let pass = match checked_pass(&req, &env).await? {
                Ok(pass) => pass,
                Err(refusal) => return Ok(refusal),
            };
            // Per pass, so never a shared cache.
            from_board(&req, &env, "/serve", Some(&pass), "private, max-age=5").await
        }
        Route::Socket => push::connect(&req, &env).await,
        Route::Samples => {
            let pass = match checked_pass(&req, &env).await? {
                Ok(pass) => pass,
                Err(refusal) => return Ok(refusal),
            };
            from_board(&req, &env, "/samples", Some(&pass), "no-store").await
        }
        Route::OddsCurrent { team } => odds::serve_current(&req, &env, team).await,
        Route::OddsAt { team, inputs } => odds::serve_at(&req, &env, team, inputs).await,
        Route::SiteOdds { team } => odds::serve_site(&req, &env, team).await,
        Route::Feedback => fans::feedback(req, &env).await,
        Route::Exposure => fans::exposure(req, &env).await,
        Route::Visit => visits::opened(req, &env).await,
        Route::Traffic => staff::traffic(&req, &env).await,
        Route::Injuries => injuries::serve(&req, &env).await,
        Route::Pass => pass_in_time(req, &env).await,
        Route::Staff(page) => staff::page(req, &env, page).await,
        Route::CallerFlags => staff::caller(&req, &env).await,
        Route::Preflight => {
            let h = headers("text/plain; charset=utf-8", "public, max-age=7200")?;
            cors(&h, &req, &env)?;
            Ok(Response::empty()?.with_status(204).with_headers(h))
        }
        Route::Health => text("ok\n", 200, "no-store"),
        Route::Info => {
            let feedback_swept_on = recorder::swept_on(&env).await;
            let current = odds::current(&env).await;
            let odds_tally = oddsmaker::tally(&env).await;
            let injuries = injuries::tally(&env).await;
            let reply_check = reply_check(&env).await;
            let visit_days_kept = visits::days_kept(&env).await;
            json(
                serde_json::json!({
                    "project": "bear_down/live",
                    "format": FORMAT,
                    "problems": watch::problems(
                        &env,
                        odds_tally.as_ref(),
                        current.as_ref(),
                        injuries.as_ref(),
                        now(),
                    )
                    .await,
                    "source": var(&env, "SOURCE"),
                    "second_source": var(&env, "SECOND_SOURCE"),
                    "daily_cap": DAILY_CAP,
                    "client_daily_share": CLIENT_DAILY_SHARE,
                    "client_reads_per_minute": READS_PER_MINUTE,
                    "access": "site",
                    "feedback_kept_days": feedback_worker::retention::KEEP_DAYS,
                    "feedback_swept_on": feedback_swept_on,
                    "live_push": var(&env, "LIVE_PUSH"),
                    "legacy_open": gate::legacy_open(&var(&env, "LEGACY_OPEN")),
                    "odds_inputs": current.map(|row| row.inputs),
                    "odds_seat": crate::oddsmaker::Seat::named(&var(&env, "ODDS_SEAT")).name(),
                    "odds_tally": odds_tally,
                    "injuries": injuries,
                    "reply_check": reply_check,
                    "visit_days_kept": visit_days_kept,
                })
                .to_string(),
                "public, max-age=30",
            )
        }
        Route::Version => {
            // The deploy reads this right after it ships, so it also wakes
            // the recorder and the injury reports (their alarms then keep
            // themselves going).
            recorder::wake(&env).await;
            injuries::wake(&env).await;
            json(
                crate::version_json(|n| env.var(n).ok().map(|v| v.to_string())),
                "no-store",
            )
        }
        Route::MethodNotAllowed => text("method not allowed\n", 405, "no-store"),
        Route::NotFound => text("not found\n", 404, "no-store"),
    }
}

/// What the score adapter understood of the real replies, for `/infoz`;
/// `None` when it can't be read. Counts only: no game, no score.
async fn reply_check(env: &Env) -> Option<Tally> {
    let read = async {
        scoreboard_stub(env)?
            .fetch_with_str("https://scoreboard/reply_check")
            .await?
            .json()
            .await
    };
    match read.await {
        Ok(tally) => Some(tally),
        Err(e) => {
            console_log!("reply check read failed: {e}");
            None
        }
    }
}

/// 16 or 32 bytes from the runtime's `crypto.getRandomValues`.
fn random<const N: usize>() -> Result<[u8; N]> {
    let mut buf = [0u8; N];
    getrandom::getrandom(&mut buf).map_err(|e| worker::Error::RustError(e.to_string()))?;
    Ok(buf)
}

/// The seat a var names, with its key from the Worker secret
/// `BALLDONTLIE_API_KEY` (never a var, never logged).
fn seat_named(env: &Env, var_name: &str) -> Option<Box<dyn Source>> {
    let key = env.secret(KEY_SECRET).ok().map(|s| s.to_string());
    source::named(&var(env, var_name), key)
}

/// Fetches one seat's reply, as it came. A seat that doesn't answer in time
/// (`src/deadline.rs`) is a failed fetch like any other.
#[expect(
    clippy::disallowed_methods,
    reason = "fetches live scores from the score seat's URL"
)]
async fn fetch_reply(seat: &dyn Source, now: u64) -> std::result::Result<String, SourceError> {
    let fail = |e: worker::Error| SourceError(e.to_string());
    let body = match seat.url(now) {
        None => seat.built_in().to_owned(),
        Some(url) => {
            let h = Headers::new();
            h.set("User-Agent", USER_AGENT).map_err(fail)?;
            for (name, value) in seat.headers() {
                h.set(name, &value).map_err(fail)?;
            }
            let mut init = RequestInit::new();
            init.with_headers(h);
            let req = Request::new_with_init(&url, &init).map_err(fail)?;
            let answer = ask::ask(req).await.map_err(fail)?;
            if answer.status != 200 {
                return Err(SourceError(format!("HTTP {}", answer.status)));
            }
            answer.body
        }
    };
    Ok(body)
}

/// Fetches one seat's reply and reads it.
async fn poll(
    seat: &dyn Source,
    now: u64,
) -> std::result::Result<Vec<crate::format::Game>, SourceError> {
    seat.parse(&fetch_reply(seat, now).await?)
}

/// `429 slow_down`, from the Durable Object.
fn slow_down() -> Result<Response> {
    let body = serde_json::json!({ "error": "slow_down" }).to_string();
    Ok(Response::ok(body)?.with_status(429))
}

/// The one poller (decision 0015, point 2), and what holds the pages'
/// sockets (`glue/push.rs`). The attribute is bare because naming `alarm`
/// would leave the socket handlers out.
#[durable_object]
pub struct Scoreboard {
    state: State,
    env: Env,
    /// Calls per pass id, in memory only.
    limiter: RefCell<Limiter>,
    /// Each client's share of the day, in memory only (`src/clients.rs`).
    clients: RefCell<Clients>,
    /// The day's count, written at most once a minute (`src/budget.rs`);
    /// `None` until the stored one is read.
    served: RefCell<Option<Counter>>,
}

impl Scoreboard {
    /// The pass keys, with a new current key when one is due.
    async fn keys(&self, now: u64) -> Result<Keys> {
        let keys: Keys = self.load(PASS_KEYS).await?.unwrap_or_default();
        if !keys.due(now) {
            return Ok(keys);
        }
        let fresh = pass::Key::from_bytes(&random::<32>()?)
            .ok_or_else(|| worker::Error::RustError("pass key".into()))?;
        let keys = keys.rotate(&fresh, now);
        self.save(PASS_KEYS, &keys).await?;
        Ok(keys)
    }

    async fn mint(&self, client: &Client, now: u64) -> Result<Response> {
        let keys = self.keys(now).await?;
        let key = keys
            .signing(now)
            .ok_or_else(|| worker::Error::RustError("no pass key".into()))?;
        let aud = var(&self.env, "PASS_AUDIENCE");
        let (token, minted) = pass::mint(&key, &aud, client, now, random::<16>()?);
        Response::ok(answer::pass(&token, &minted))
    }

    /// `429 slow_down` when the checked pass the request names is past its
    /// rate; `None` when it is within it, or the request names none.
    fn too_fast(&self, req: &Request, now: u64) -> Result<Option<Response>> {
        match req.headers().get(PASS_ID_HEADER)? {
            Some(id) if !self.limiter.borrow_mut().allow(&id, now) => slow_down().map(Some),
            _ => Ok(None),
        }
    }

    /// Counts one served read against the day's cap, in memory, and writes
    /// the count at most once a minute.
    async fn count(&self, now: u64) -> Result<Allowance> {
        if self.served.borrow().is_none() {
            let stored: Budget = self.load(BUDGET).await?.unwrap_or_default();
            self.served
                .borrow_mut()
                .get_or_insert_with(|| Counter::new(stored));
        }
        let (allowance, write) = self
            .served
            .borrow_mut()
            .get_or_insert_with(|| Counter::new(Budget::default()))
            .take(now);
        if let Some(budget) = write {
            self.save(BUDGET, &budget).await?;
        }
        Ok(allowance)
    }

    /// Today's client counts, with a fresh salt when a new UTC day starts.
    fn clients(&self, now: u64) -> Result<std::cell::RefMut<'_, Clients>> {
        let mut c = self.clients.borrow_mut();
        if c.due(now) {
            c.start_day(now, random::<32>()?);
        }
        Ok(c)
    }

    async fn load<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        match self.state.storage().get::<String>(key).await? {
            Some(text) => Ok(serde_json::from_str(&text).ok()),
            None => Ok(None),
        }
    }

    async fn save<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let text =
            serde_json::to_string(value).map_err(|e| worker::Error::RustError(e.to_string()))?;
        self.state.storage().put(key, text).await
    }

    /// Keeps a real reply while the one-game-day switch is on
    /// (`src/sample.rs`), and drops every kept reply once it is off. A
    /// failure is only logged: keeping replies never stops the scores.
    async fn sample(&self, seat: &dyn Source, body: Option<&str>, now: u64) {
        let day = var(&self.env, SAMPLE_DAY);
        let kept = if sample::on(&day, now) && seat.url(now).is_some() {
            match body {
                Some(body) => self.keep_sample(&day, body, now).await,
                None => Ok(()),
            }
        } else {
            self.drop_samples().await
        };
        if let Err(e) = kept {
            console_log!("keeping the seat's reply failed: {e}");
        }
    }

    async fn keep_sample(&self, day: &str, body: &str, now: u64) -> Result<()> {
        let mut samples: Samples = self.load(SAMPLES).await?.unwrap_or_default();
        if samples.day != day {
            self.drop_samples().await?;
        }
        let Some(keep) = samples.keep(day, body, now) else {
            return Ok(());
        };
        if let Some(slot) = keep.slot {
            self.save(&format!("{SAMPLE_SLOT}{slot}"), &keep.latest)
                .await?;
        }
        self.save(SAMPLE_LATEST, &keep.latest).await?;
        self.save(SAMPLES, &samples).await
    }

    async fn drop_samples(&self) -> Result<()> {
        let Some(samples) = self.load::<Samples>(SAMPLES).await? else {
            return Ok(());
        };
        let storage = self.state.storage();
        for slot in 0..samples.kept {
            storage.delete(&format!("{SAMPLE_SLOT}{slot}")).await?;
        }
        storage.delete(SAMPLE_LATEST).await?;
        storage.delete(SAMPLES).await?;
        Ok(())
    }

    /// Counts what the adapter understood of a real reply, for `/infoz`
    /// (`src/reply_check.rs`). A failure is only logged: checking never
    /// stops the scores.
    async fn check_reply(&self, seat: &dyn Source, body: Option<&str>, now: u64) {
        let Some(body) = body.filter(|_| seat.url(now).is_some()) else {
            return;
        };
        if let Err(e) = self.count_reply(seat, body, now).await {
            console_log!("checking the seat's reply failed: {e}");
        }
    }

    async fn count_reply(&self, seat: &dyn Source, body: &str, now: u64) -> Result<()> {
        let before: ReplyCheck = self.load(REPLY_CHECK).await?.unwrap_or_default();
        let mut check = before.clone();
        match seat.readings(body) {
            Ok(readings) => {
                check.read(&readings, now);
                if check.due(&readings, now) {
                    let played = odds::played(&self.env).await;
                    check.compare(&readings, &played, now);
                }
            }
            Err(_) => check.unreadable(now),
        }
        if check == before {
            return Ok(());
        }
        self.save(REPLY_CHECK, &check).await
    }

    /// `/samples`: the kept replies while the switch is on, else 404.
    async fn serve_samples(&self, now: u64) -> Result<Response> {
        let day = var(&self.env, SAMPLE_DAY);
        if !sample::on(&day, now) {
            self.drop_samples().await?;
            return Ok(Response::ok("not found")?.with_status(404));
        }
        let samples: Samples = self
            .load::<Samples>(SAMPLES)
            .await?
            .filter(|s| s.day == day)
            .unwrap_or_default();
        let latest: Option<Kept> = self.load(SAMPLE_LATEST).await?;
        let mut kept = Vec::with_capacity(samples.kept);
        for slot in 0..samples.kept {
            if let Some(k) = self.load::<Kept>(&format!("{SAMPLE_SLOT}{slot}")).await? {
                kept.push(k);
            }
        }
        Response::from_json(&sample::answer(&samples, latest.as_ref(), &kept))
    }
}

impl DurableObject for Scoreboard {
    fn new(state: State, env: Env) -> Self {
        Self {
            state,
            env,
            limiter: RefCell::new(Limiter::default()),
            clients: RefCell::new(Clients::new(LIMITS)),
            served: RefCell::new(None),
        }
    }

    /// Internal only, reached through the `SCOREBOARD` binding by the
    /// Worker above, which has already checked the pass. `/keys` answers the
    /// pass keys for that check; `/reply_check` counts what the adapter
    /// understood, for `/infoz`; `/pass` mints a site pass bound to the
    /// client; `/check` counts a call by a pass without touching the
    /// scoreboard's budget (used by `/v1/odds/`); `/socket` opens a
    /// pushed connection (`glue/push.rs`); `/serve` counts one request
    /// against the pass, the client and the day's cap, and answers the file. A client past its share of the day (`src/clients.rs`) costs
    /// no budget: it is told "paused" alone. A client asking faster than the
    /// page does, or past its passes for the hour, gets `429 slow_down`.
    /// `/watch` says what is wrong, for `/infoz` (`src/watch.rs`).
    async fn fetch(&self, req: Request) -> Result<Response> {
        let now = now();
        let path = req.path();
        if path == "/watch" {
            let stored: Option<File> = self.load(BOARD).await?;
            let source = seat_named(&self.env, "SOURCE").is_some();
            return Response::from_json(&crate::watch::board(stored.as_ref(), source, now));
        }
        if path == "/keys" {
            return Response::from_json(&self.keys(now).await?);
        }
        if path == "/reply_check" {
            let check: ReplyCheck = self.load(REPLY_CHECK).await?.unwrap_or_default();
            return Response::from_json(&check.tally);
        }
        let client = Client::of(req.headers().get(CLIENT_HEADER)?.as_deref());
        if path == "/pass" {
            if !self.clients(now)?.mint(&client, now) {
                return slow_down();
            }
            return self.mint(&client, now).await;
        }
        if let Some(refusal) = self.too_fast(&req, now)? {
            return Ok(refusal);
        }
        if path == "/socket" {
            return self.socket(&req, &client, now).await;
        }
        if path == "/check" {
            return Response::ok("ok");
        }
        if path == "/samples" {
            return self.serve_samples(now).await;
        }
        let share = self.clients(now)?.serve(&client, now);
        let allowance = match share {
            Share::Serve => self.count(now).await?,
            Share::SlowDown => return slow_down(),
            Share::DayDone => Allowance::Paused {
                until_midnight: crate::time::until_midnight(now),
            },
        };
        let seat = seat_named(&self.env, "SOURCE");
        let stored: File = match (self.load(BOARD).await?, &seat) {
            (Some(file), Some(_)) => file,
            (_, Some(s)) => File::empty(FeedState::Idle, s.seat()),
            (_, None) => File::empty(FeedState::NoSource, "none"),
        };
        // The first request after a deploy (or a lost alarm) starts the poller.
        if seat.is_some() && self.state.storage().get_alarm().await?.is_none() {
            self.state.storage().set_alarm(0).await?;
        }
        let mut out = board::serve(&stored, allowance, now);
        if out.state != FeedState::Paused {
            out.push = crate::push::offer(push::mode(&self.env), &out.games, now);
        }
        Response::from_json(&out)
    }

    async fn alarm(&self) -> Result<Response> {
        let now = now();
        let Some(seat) = seat_named(&self.env, "SOURCE") else {
            // No source: no polling, and no alarm until a deploy names one.
            self.save(BOARD, &File::empty(FeedState::NoSource, "none"))
                .await?;
            return Response::ok("no source");
        };
        let previous: Option<File> = self.load(BOARD).await?;
        let reply = fetch_reply(seat.as_ref(), now).await;
        self.sample(seat.as_ref(), reply.as_deref().ok(), now).await;
        self.check_reply(seat.as_ref(), reply.as_deref().ok(), now)
            .await;
        let fetched = reply.and_then(|body| seat.parse(&body));
        if let Err(e) = &fetched {
            // The source's failure only: nothing about any fan.
            console_log!("{} poll failed: {e}", seat.seat());
        }
        let mut file = board::refresh(previous.as_ref(), seat.seat(), fetched, now);
        if let Some(second) = seat_named(&self.env, "SECOND_SOURCE")
            && crosscheck::wanted(&file.games)
        {
            let last: u64 = self.load(SECOND_AT).await?.unwrap_or_default();
            if now >= last + SECOND_EVERY {
                self.save(SECOND_AT, &now).await?;
                match poll(second.as_ref(), now).await {
                    Ok(theirs) => crosscheck::apply(&mut file.games, &theirs),
                    Err(e) => console_log!("{} check failed: {e}", second.seat()),
                }
            }
        }
        let (confirmed, withdrawn) = crate::oddsmaker::confirmations(previous.as_ref(), &file);
        let handoff = crate::oddsmaker::Handoff {
            games: crate::oddsmaker::finals(previous.as_ref(), &file),
            confirmed,
            withdrawn,
        };
        self.save(BOARD, &file).await?;
        if let Err(e) = self.push_all(&file, now) {
            console_log!("pushing the scores failed: {e}");
        }
        // Games that just went final start the odds (decision 0019 point 7);
        // finals both sources agree on carry their scores (fast-guide-refresh
        // step 4).
        oddsmaker::hand_off(&self.env, handoff).await;
        let wait = schedule::next_alarm(&file.games, now, seat.poll_seconds());
        let wait_ms = i64::try_from(wait * 1000).unwrap_or(i64::MAX);
        self.state.storage().set_alarm(wait_ms).await?;
        Response::ok("polled")
    }

    fn websocket_message(
        &self,
        ws: WebSocket,
        _: WebSocketIncomingMessage,
    ) -> impl Future<Output = Result<()>> {
        ready(push::spoke(&ws))
    }

    /// Nothing to do: the runtime answers the close and forgets the socket.
    fn websocket_close(
        &self,
        _: WebSocket,
        _: usize,
        _: String,
        _: bool,
    ) -> impl Future<Output = Result<()>> {
        ready(Ok(()))
    }

    fn websocket_error(&self, _: WebSocket, _: Error) -> impl Future<Output = Result<()>> {
        ready(Ok(()))
    }
}
