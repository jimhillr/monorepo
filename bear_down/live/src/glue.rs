//! The Workers runtime side: the public Worker routes requests, and the
//! `Scoreboard` Durable Object polls the source on alarms, stores the file
//! and counts what it serves. No `console_log!` of anything about a fan:
//! the Worker keeps no per-fan logs.

use std::cell::RefCell;

use pay_gate::{answer, pass, turnstile};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use worker::{
    Context, DurableObject, Env, Fetch, Headers, Request, RequestInit, Response, Result, State,
    console_log, durable_object, event,
};

use crate::board;
use crate::budget::{Budget, DAILY_CAP};
use crate::crosscheck;
use crate::format::{FORMAT, FeedState, Scoreboard as File};
use crate::gate::{self, Keys, Limiter};
use crate::routes::{self, Route, SECURITY_HEADERS};
use crate::schedule;
use crate::source::{self, Source, SourceError};

mod odds;
mod oddsmaker;
mod recorder;
mod retired_oddsmaker;

const BOARD: &str = "board";
const BUDGET: &str = "budget";
const SECOND_AT: &str = "second_at";
/// The least time between two asks of the second source, in seconds, so a
/// keyed free plan's limit holds whatever its seat is.
const SECOND_EVERY: u64 = 60;
const USER_AGENT: &str = "jimhillr-bear-down-live";
/// The Worker secret holding BALLDONTLIE's API key.
const KEY_SECRET: &str = "BALLDONTLIE_API_KEY";
/// The Worker secret holding the Turnstile widget's secret key, made by
/// Infra Mint (`infra/docs/secrets.toml`, `bear-down-turnstile`). Without
/// it `POST /v1/pass` answers `pass_unavailable`.
const TURNSTILE_SECRET: &str = "TURNSTILE_SECRET_KEY";
const PASS_KEYS: &str = "pass_keys";
/// The pass travels from the Worker to the Durable Object in this header.
const PASS_HEADER: &str = "X-Jimhillr-Pass";
/// The most a pass request body may be: a Turnstile token and its JSON.
const MAX_PASS_BODY: usize = 4096;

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

/// Asks the Durable Object at `path`, with a pass when there is one, and
/// relays its answer and status with the page's CORS headers.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the scoreboard Durable Object (no network)"
)]
async fn from_board(
    req: &Request,
    env: &Env,
    path: &str,
    pass: Option<&str>,
    cache: &str,
) -> Result<Response> {
    let h = Headers::new();
    if let Some(p) = pass {
        h.set(PASS_HEADER, p)?;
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
    reason = "verifies a Turnstile token with Cloudflare siteverify"
)]
async fn mint_pass(mut req: Request, env: &Env) -> Result<Response> {
    let allowed = var(env, "ALLOWED_ORIGIN");
    let site_host = allowed.strip_prefix("https://").unwrap_or_default();
    let origin = req.headers().get("Origin")?;
    if !pay_gate::origin_is(origin.as_deref(), site_host) {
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
    let verified = match Request::new_with_init(turnstile::SITEVERIFY_URL, &init) {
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
    if turnstile::check(&verified, site_host).is_err() {
        return site_only(&req, env);
    }
    from_board(&req, env, "/pass", None, "no-store").await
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
            let header = req.headers().get("Authorization")?;
            let Some(token) = pay_gate::bearer(header.as_deref()) else {
                return site_only(&req, &env);
            };
            // Per pass, so never a shared cache.
            from_board(&req, &env, "/serve", Some(token), "private, max-age=5").await
        }
        Route::OddsCurrent { team } => odds::serve_current(&req, &env, team).await,
        Route::OddsAt { team, inputs } => odds::serve_at(&req, &env, team, inputs).await,
        Route::Pass => mint_pass(req, &env).await,
        Route::Preflight => {
            let h = headers("text/plain; charset=utf-8", "public, max-age=7200")?;
            cors(&h, &req, &env)?;
            Ok(Response::empty()?.with_status(204).with_headers(h))
        }
        Route::Health => text("ok\n", 200, "no-store"),
        Route::Info => {
            let odds_inputs = odds::current_inputs(&env).await;
            json(
                serde_json::json!({
                    "project": "bear_down/live",
                    "format": FORMAT,
                    "source": var(&env, "SOURCE"),
                    "second_source": var(&env, "SECOND_SOURCE"),
                    "daily_cap": DAILY_CAP,
                    "access": "site",
                    "legacy_open": gate::legacy_open(&var(&env, "LEGACY_OPEN")),
                    "odds_inputs": odds_inputs,
                    "odds_seat": crate::oddsmaker::Seat::named(&var(&env, "ODDS_SEAT")).name(),
                })
                .to_string(),
                "public, max-age=30",
            )
        }
        Route::Version => {
            // The deploy reads this right after it ships, so it also wakes
            // the recorder (its alarm then keeps itself going).
            recorder::wake(&env).await;
            json(
                crate::version_json(|n| env.var(n).ok().map(|v| v.to_string())),
                "no-store",
            )
        }
        Route::MethodNotAllowed => text("method not allowed\n", 405, "no-store"),
        Route::NotFound => text("not found\n", 404, "no-store"),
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

/// Fetches one seat's reply and reads it.
#[expect(
    clippy::disallowed_methods,
    reason = "fetches live scores from the score seat's URL"
)]
async fn poll(
    seat: &dyn Source,
    now: u64,
) -> std::result::Result<Vec<crate::format::Game>, SourceError> {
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
            let mut res = Fetch::Request(req).send().await.map_err(fail)?;
            if res.status_code() != 200 {
                return Err(SourceError(format!("HTTP {}", res.status_code())));
            }
            res.text().await.map_err(fail)?
        }
    };
    seat.parse(&body)
}

/// The one poller (decision 0015, point 2).
#[durable_object(alarm)]
pub struct Scoreboard {
    state: State,
    env: Env,
    /// Calls per pass id, in memory only.
    limiter: RefCell<Limiter>,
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

    async fn mint(&self, now: u64) -> Result<Response> {
        let keys = self.keys(now).await?;
        let key = keys
            .signing()
            .ok_or_else(|| worker::Error::RustError("no pass key".into()))?;
        let (token, minted) =
            pass::mint(&key, &var(&self.env, "PASS_AUDIENCE"), now, random::<16>()?);
        Response::ok(answer::pass(&token, &minted))
    }

    /// `None` for a valid pass within its rate; otherwise the answer.
    async fn refuse(&self, token: &str, now: u64) -> Result<Option<Response>> {
        let keys: Keys = self.load(PASS_KEYS).await?.unwrap_or_default();
        let aud = var(&self.env, "PASS_AUDIENCE");
        let Ok(valid) = pass::check(token, &keys.usable(), &aud, now) else {
            let docs = format!("{}/", var(&self.env, "ALLOWED_ORIGIN"));
            return Ok(Some(
                Response::ok(answer::site_only(&docs))?.with_status(403),
            ));
        };
        if !self.limiter.borrow_mut().allow(&valid.id, now) {
            let body = serde_json::json!({ "error": "slow_down" }).to_string();
            return Ok(Some(Response::ok(body)?.with_status(429)));
        }
        Ok(None)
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
}

impl DurableObject for Scoreboard {
    fn new(state: State, env: Env) -> Self {
        Self {
            state,
            env,
            limiter: RefCell::new(Limiter::default()),
        }
    }

    /// Internal only, reached through the `SCOREBOARD` binding. `/pass`
    /// mints a site pass; `/check` verifies a pass and its rate limit without
    /// touching the scoreboard's budget (used by `/v1/odds/`); `/serve` checks
    /// the pass when the Worker sent one, then counts one request against the
    /// day's cap and answers the file. A refused pass costs no budget.
    async fn fetch(&self, req: Request) -> Result<Response> {
        let now = now();
        let path = req.path();
        if path == "/pass" {
            return self.mint(now).await;
        }
        if path == "/check" {
            let Some(token) = req.headers().get(PASS_HEADER)? else {
                let docs = format!("{}/", var(&self.env, "ALLOWED_ORIGIN"));
                return Ok(Response::ok(answer::site_only(&docs))?.with_status(403));
            };
            if let Some(refusal) = self.refuse(&token, now).await? {
                return Ok(refusal);
            }
            return Response::ok("ok");
        }
        if let Some(token) = req.headers().get(PASS_HEADER)?
            && let Some(refusal) = self.refuse(&token, now).await?
        {
            return Ok(refusal);
        }
        let mut budget: Budget = self.load(BUDGET).await?.unwrap_or_default();
        let allowance = budget.take(now);
        self.save(BUDGET, &budget).await?;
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
        let out = board::serve(&stored, allowance, now);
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
        let fetched = poll(seat.as_ref(), now).await;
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
        let finals = crate::oddsmaker::finals(previous.as_ref(), &file);
        self.save(BOARD, &file).await?;
        // Games that just went final start the odds (decision 0019 point 7).
        oddsmaker::hand_off(&self.env, finals).await;
        let wait = schedule::next_alarm(&file.games, now, seat.poll_seconds());
        let wait_ms = i64::try_from(wait * 1000).unwrap_or(i64::MAX);
        self.state.storage().set_alarm(wait_ms).await?;
        Response::ok("polled")
    }
}
