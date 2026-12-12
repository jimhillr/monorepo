//! The Workers runtime side: the public Worker routes requests, and the
//! `Scoreboard` Durable Object polls the source on alarms, stores the file
//! and counts what it serves. No `console_log!` of anything about a fan:
//! the Worker keeps no per-fan logs.

use serde::Serialize;
use serde::de::DeserializeOwned;
use worker::{
    Context, DurableObject, Env, Fetch, Headers, Request, RequestInit, Response, Result, State,
    console_log, durable_object, event,
};

use crate::board;
use crate::budget::{Budget, DAILY_CAP};
use crate::crosscheck;
use crate::format::{FORMAT, FeedState, Scoreboard as File};
use crate::routes::{self, Route, SECURITY_HEADERS};
use crate::schedule;
use crate::source::{self, Source, SourceError};

const BOARD: &str = "board";
const BUDGET: &str = "budget";
const SECOND_AT: &str = "second_at";
/// The least time between two asks of the second source, in seconds, so a
/// keyed free plan's limit holds whatever its seat is.
const SECOND_EVERY: u64 = 60;
const USER_AGENT: &str = "jimhillr-bear-down-live";
/// The Worker secret holding BALLDONTLIE's API key.
const KEY_SECRET: &str = "BALLDONTLIE_API_KEY";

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
        h.set("Access-Control-Allow-Methods", "GET, HEAD")?;
        h.set("Vary", "Origin")?;
    }
    Ok(())
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let method = req.method().to_string();
    match routes::route(&method, &req.path()) {
        Route::Scoreboard => {
            let stub = env
                .durable_object("SCOREBOARD")?
                .id_from_name("nfl")?
                .get_stub()?;
            let mut inner = stub.fetch_with_str("https://scoreboard/serve").await?;
            let body = inner.text().await?;
            // The file's age is in it; browsers may reuse it for 5 seconds.
            let h = headers("application/json", "public, max-age=5")?;
            cors(&h, &req, &env)?;
            Ok(Response::ok(body)?.with_headers(h))
        }
        Route::Preflight => {
            let h = headers("text/plain; charset=utf-8", "public, max-age=86400")?;
            cors(&h, &req, &env)?;
            Ok(Response::empty()?.with_status(204).with_headers(h))
        }
        Route::Health => text("ok\n", 200, "no-store"),
        Route::Info => json(
            serde_json::json!({
                "project": "bear_down/live",
                "format": FORMAT,
                "source": var(&env, "SOURCE"),
                "second_source": var(&env, "SECOND_SOURCE"),
                "daily_cap": DAILY_CAP,
            })
            .to_string(),
            "public, max-age=300",
        ),
        Route::Version => json(
            crate::version_json(|n| env.var(n).ok().map(|v| v.to_string())),
            "no-store",
        ),
        Route::MethodNotAllowed => text("method not allowed\n", 405, "no-store"),
        Route::NotFound => text("not found\n", 404, "no-store"),
    }
}

/// The seat a var names, with its key from the Worker secret
/// `BALLDONTLIE_API_KEY` (never a var, never logged).
fn seat_named(env: &Env, var_name: &str) -> Option<Box<dyn Source>> {
    let key = env.secret(KEY_SECRET).ok().map(|s| s.to_string());
    source::named(&var(env, var_name), key)
}

/// Fetches one seat's reply and reads it.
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
}

impl Scoreboard {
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
        Self { state, env }
    }

    /// Internal only, reached through the `SCOREBOARD` binding: counts one
    /// request against the day's cap and answers the file.
    async fn fetch(&self, _req: Request) -> Result<Response> {
        let now = now();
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
        self.save(BOARD, &file).await?;
        let wait = schedule::next_alarm(&file.games, now, seat.poll_seconds());
        let wait_ms = i64::try_from(wait * 1000).unwrap_or(i64::MAX);
        self.state.storage().set_alarm(wait_ms).await?;
        Response::ok("polled")
    }
}
