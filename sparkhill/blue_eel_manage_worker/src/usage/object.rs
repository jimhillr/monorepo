//! The `Usage` Durable Object and its routes (`../usage.rs`): counts the
//! pages that open and the crashes, and at midnight UTC keeps two numbers
//! of the day and deletes the rest. Logs only failures, never anything
//! about who sent what.

use pay_gate::client::{ADDRESS_HEADER, Client};
use serde::Serialize;
use serde::de::DeserializeOwned;
use telemetry_visits::count::{self, Opened, Past, Today};
use worker::{
    DurableObject, Env, Headers, Request, RequestInit, Response, Result, State, console_log,
    durable_object,
};

use super::crash::{self, Crash, Kept};
use super::{Counted, LIMITER, Outcome, Post, Total};
use crate::guard;
use crate::retention::DAY;
use crate::worker_glue::random;

const TODAY: &str = "today";
const PAST: &str = "past";
const TOTALS: &str = "adults";
const CRASHES: &str = "crashes";
/// The caller's address and browser travel to the object in these headers,
/// only to be hashed together.
const CLIENT_HEADER: &str = "X-Jimhillr-Client";
const BROWSER_HEADER: &str = "X-Jimhillr-Browser";

fn now() -> u64 {
    worker::Date::now().as_millis() / 1000
}

fn stub(env: &Env) -> Result<worker::Stub> {
    env.durable_object("USAGE")?
        .id_from_name("site")?
        .get_stub()
}

fn text(words: &str, status: u16) -> Result<Response> {
    let headers = Headers::new();
    headers.set("content-type", "text/plain; charset=utf-8")?;
    headers.set("cache-control", "no-store")?;
    for (name, value) in guard::SECURITY_HEADERS {
        headers.set(name, value)?;
    }
    Ok(Response::ok(format!("{words}\n"))?
        .with_status(status)
        .with_headers(headers))
}

/// Asks the object for `path`, with `headers` and nothing else of a call's.
async fn ask(env: &Env, path: &str, headers: Headers) -> Result<Response> {
    let mut init = RequestInit::new();
    init.with_headers(headers);
    let ask = Request::new_with_init(&format!("https://usage/{path}"), &init)?;
    stub(env)?.fetch_with_request(ask).await
}

/// `POST /api/visit` and `POST /api/crash`, from Blue Eel's own pages.
///
/// # Errors
///
/// The Workers runtime's own, such as a missing binding.
pub async fn posted(mut req: Request, env: &Env, post: Post) -> Result<Response> {
    let method = req.method().to_string();
    let origin = req.url()?.origin().ascii_serialization();
    let headers = req.headers().clone();
    let header = |name: &str| headers.get(name).ok().flatten();
    let body = if method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let outcome = super::check(post, &method, &origin, header, &body);
    match outcome {
        Outcome::Refuse(status, words) => return text(words, status),
        Outcome::Drop => return text("ok", 202),
        Outcome::Visit(_) | Outcome::Crash(_) => {}
    }
    let client = Client::sent_by(header);
    let limiter = env.rate_limiter(LIMITER)?;
    if !limiter.limit(client.limiter_key().into()).await?.success {
        return text(guard::TOO_MANY, 429);
    }
    let to = Headers::new();
    let path = match &outcome {
        Outcome::Visit(opened) => {
            for (from, name) in [
                (ADDRESS_HEADER, CLIENT_HEADER),
                ("user-agent", BROWSER_HEADER),
            ] {
                if let Some(value) = header(from) {
                    to.set(name, &value)?;
                }
            }
            if opened.starts { "starts" } else { "goes-on" }.to_owned()
        }
        // Checked, so it holds nothing an address can't: letters, digits
        // and `_-./:`.
        Outcome::Crash(Crash {
            page,
            place,
            version,
        }) => format!("crash?page={page}&place={place}&version={version}"),
        _ => return text("ok", 202),
    };
    match ask(env, &path, to).await {
        Ok(answer) if answer.status_code() == 200 => text("ok", 202),
        Ok(_) => text("it couldn't be counted", 500),
        Err(e) => {
            console_log!("usage: {e}");
            text("it couldn't be counted", 500)
        }
    }
}

/// Everything counted, for the admin.
///
/// # Errors
///
/// Why the object couldn't be read.
pub async fn read(env: &Env) -> Result<Counted> {
    ask(env, "read", Headers::new()).await?.json().await
}

/// The day's first hourly run: drops old crashes and, when adults are
/// counted, keeps how many there were in the 30 days that ended yesterday.
///
/// # Errors
///
/// Why the object couldn't be reached.
pub async fn day_over(env: &Env, adults: Option<u32>) -> Result<()> {
    let path = adults.map_or_else(|| "tidy".to_owned(), |n| format!("tidy?adults={n}"));
    ask(env, &path, Headers::new()).await?;
    Ok(())
}

/// Counts for the whole of Blue Eel: one object.
#[durable_object(alarm)]
pub struct Usage {
    state: State,
}

impl Usage {
    async fn load<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let text: Option<String> = self.state.storage().get(key).await?;
        Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
    }

    async fn save<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let text =
            serde_json::to_string(value).map_err(|e| worker::Error::RustError(e.to_string()))?;
        self.state.storage().put(key, text).await
    }

    async fn past(&self) -> Result<Vec<Past>> {
        Ok(self.load(PAST).await?.unwrap_or_default())
    }

    /// Closes the day even if nobody comes tomorrow.
    async fn wake_at_midnight(&self, now: u64) -> Result<()> {
        let wait_ms = count::until_midnight(now) * 1000;
        let wait_ms = i64::try_from(wait_ms).unwrap_or(i64::MAX);
        self.state.storage().set_alarm(wait_ms).await
    }

    /// The day being counted; one that is over is closed first: its two
    /// numbers are kept, and its salt and sketch deleted.
    async fn today(&self, now: u64) -> Result<Option<Today>> {
        let Some(today) = self.load::<Today>(TODAY).await? else {
            return Ok(None);
        };
        if !today.over(now) {
            return Ok(Some(today));
        }
        let mut past = self.past().await?;
        count::keep(&mut past, today.close());
        self.save(PAST, &past).await?;
        self.state.storage().delete(TODAY).await?;
        Ok(None)
    }

    async fn count(&self, opened: Opened, req: &Request) -> Result<Response> {
        let now = now();
        let mut today = if let Some(today) = self.today(now).await? {
            today
        } else {
            let Some(salt) = random() else {
                return Response::error("no random salt", 500);
            };
            self.wake_at_midnight(now).await?;
            Today::new(now, salt)
        };
        let client = Client::of(req.headers().get(CLIENT_HEADER)?.as_deref());
        let browser = req.headers().get(BROWSER_HEADER)?.unwrap_or_default();
        if today.count(opened, &client, &browser) {
            self.save(TODAY, &today).await?;
        }
        Response::ok("ok")
    }

    async fn crash(&self, req: &Request) -> Result<Response> {
        let crash: Crash = req.query()?;
        let mut kept: Vec<Kept> = self.load(CRASHES).await?.unwrap_or_default();
        if crash::keep(&mut kept, crash, now() / DAY) {
            self.save(CRASHES, &kept).await?;
        }
        Response::ok("ok")
    }

    async fn tidy(&self, req: &Request) -> Result<Response> {
        let today = now() / DAY;
        let mut kept: Vec<Kept> = self.load(CRASHES).await?.unwrap_or_default();
        if crash::drop_old(&mut kept, today) {
            self.save(CRASHES, &kept).await?;
        }
        let query = req.url()?;
        let adults = query.query_pairs().find(|(name, _)| name == "adults");
        if let Some(adults) = adults.and_then(|(_, n)| n.parse().ok()) {
            let mut totals: Vec<Total> = self.load(TOTALS).await?.unwrap_or_default();
            let day = today.saturating_sub(1);
            super::keep_total(&mut totals, Total { day, adults });
            self.save(TOTALS, &totals).await?;
        }
        Response::ok("ok")
    }

    async fn read(&self) -> Result<Response> {
        let now = now();
        let today = self.today(now).await?;
        Response::from_json(&Counted {
            traffic: count::traffic(today.as_ref(), &self.past().await?, now),
            totals: self.load(TOTALS).await?.unwrap_or_default(),
            crashes: self.load(CRASHES).await?.unwrap_or_default(),
        })
    }
}

impl DurableObject for Usage {
    fn new(state: State, _env: Env) -> Self {
        Self { state }
    }

    /// Internal only, reached through the `USAGE` binding.
    async fn fetch(&self, req: Request) -> Result<Response> {
        match req.path().as_str() {
            "/starts" => self.count(Opened { starts: true }, &req).await,
            "/goes-on" => self.count(Opened { starts: false }, &req).await,
            "/crash" => self.crash(&req).await,
            "/tidy" => self.tidy(&req).await,
            "/read" => self.read().await,
            _ => Response::error("no such count", 404),
        }
    }

    async fn alarm(&self) -> Result<Response> {
        let now = now();
        if self.today(now).await?.is_some() {
            // Woken early: the day isn't over yet.
            self.wake_at_midnight(now).await?;
        }
        Response::ok("closed")
    }
}
