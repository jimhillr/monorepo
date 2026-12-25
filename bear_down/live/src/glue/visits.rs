//! The `Visits` Durable Object and its route (`src/visits.rs`): counts the
//! pages that open, and at midnight UTC keeps two numbers of the day and
//! deletes the rest. Logs only failures, never anything about a fan.

use pay_gate::client::{ADDRESS_HEADER, Client};
use serde::Serialize;
use serde::de::DeserializeOwned;
use worker::{
    DurableObject, Env, Headers, Request, RequestInit, Response, Result, State, console_log,
    durable_object,
};

use super::{CLIENT_HEADER, fans, now, random, text};
use crate::fans::EXPOSURE_LIMITER;
use crate::time;
use crate::visits::{self, Opened, Outcome, Past, Today};

const TODAY: &str = "today";
const PAST: &str = "past";
/// The browser's `User-Agent` travels to the object in this header, only to
/// be hashed with the address.
const BROWSER_HEADER: &str = "X-Jimhillr-Browser";

fn stub(env: &Env) -> Result<worker::Stub> {
    env.durable_object("VISITS")?
        .id_from_name("site")?
        .get_stub()
}

/// `POST /api/visit`, on the site's own host only.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the Visits Durable Object (no network)"
)]
pub(super) async fn opened(mut req: Request, env: &Env) -> Result<Response> {
    if !fans::on_the_site(&req, env)? {
        return text("not found\n", 404, "no-store");
    }
    let method = req.method().to_string();
    let origin = req.url()?.origin().ascii_serialization();
    let headers = req.headers().clone();
    let header = |name: &str| headers.get(name).ok().flatten();
    let body = if method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let opened = match visits::check(&method, &origin, header, &body) {
        Outcome::Refuse(status, words) => return text(&format!("{words}\n"), status, "no-store"),
        Outcome::Drop => return text("ok\n", 202, "no-store"),
        Outcome::Count(opened) => opened,
    };
    // One allowance with the exposures, which come from the same page.
    let client = Client::sent_by(header);
    let limiter = env.rate_limiter(EXPOSURE_LIMITER)?;
    if !limiter.limit(client.limiter_key().into()).await?.success {
        return text("too many, try again in a minute\n", 429, "no-store");
    }
    let h = Headers::new();
    for (from, to) in [
        (ADDRESS_HEADER, CLIENT_HEADER),
        ("user-agent", BROWSER_HEADER),
    ] {
        if let Some(value) = header(from) {
            h.set(to, &value)?;
        }
    }
    let mut init = RequestInit::new();
    init.with_headers(h);
    let path = if opened.starts { "starts" } else { "goes-on" };
    let count = Request::new_with_init(&format!("https://visits/{path}"), &init)?;
    match stub(env)?.fetch_with_request(count).await {
        Ok(answer) if answer.status_code() == 200 => text("ok\n", 202, "no-store"),
        Ok(_) => text("it couldn't be counted\n", 500, "no-store"),
        Err(e) => {
            console_log!("visit: {e}");
            text("it couldn't be counted\n", 500, "no-store")
        }
    }
}

/// The counts as JSON, for `GET /api/traffic` once the caller is known to be
/// the admin (`glue/staff.rs`).
pub(super) async fn traffic(env: &Env) -> Result<String> {
    stub(env)?
        .fetch_with_str("https://visits/traffic")
        .await?
        .text()
        .await
}

/// How many finished days are kept, for `/infoz`, which is open to anyone
/// and so never says the counts. `None` when it can't be read.
pub(super) async fn days_kept(env: &Env) -> Option<usize> {
    let read = async {
        stub(env)?
            .fetch_with_str("https://visits/kept")
            .await?
            .json()
            .await
    };
    match read.await {
        Ok(days) => Some(days),
        Err(e) => {
            console_log!("visits read failed: {e}");
            None
        }
    }
}

/// Counts every page that opens, one object for the site.
#[durable_object(alarm)]
pub struct Visits {
    state: State,
}

impl Visits {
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
        visits::keep(&mut past, today.close());
        self.save(PAST, &past).await?;
        self.state.storage().delete(TODAY).await?;
        Ok(None)
    }

    async fn count(&self, opened: Opened, req: &Request) -> Result<Response> {
        let now = now();
        let mut today = if let Some(today) = self.today(now).await? {
            today
        } else {
            // Closes the day even if nobody comes tomorrow.
            let wait_ms = time::until_midnight(now) * 1000;
            self.state
                .storage()
                .set_alarm(i64::try_from(wait_ms).unwrap_or(i64::MAX))
                .await?;
            Today::new(now, random::<32>()?)
        };
        let client = Client::of(req.headers().get(CLIENT_HEADER)?.as_deref());
        let browser = req.headers().get(BROWSER_HEADER)?.unwrap_or_default();
        if today.count(opened, &client, &browser) {
            self.save(TODAY, &today).await?;
        }
        Response::ok("ok")
    }
}

impl DurableObject for Visits {
    fn new(state: State, _env: Env) -> Self {
        Self { state }
    }

    /// Internal only, reached through the `VISITS` binding: `/starts` and
    /// `/goes-on` count a page, `/traffic` answers the counts and `/kept`
    /// how many finished days there are.
    async fn fetch(&self, req: Request) -> Result<Response> {
        match req.path().as_str() {
            "/starts" => self.count(Opened { starts: true }, &req).await,
            "/goes-on" => self.count(Opened { starts: false }, &req).await,
            "/kept" => Response::from_json(&self.past().await?.len()),
            _ => {
                let now = now();
                let today = self.today(now).await?;
                Response::from_json(&visits::traffic(today.as_ref(), &self.past().await?, now))
            }
        }
    }

    async fn alarm(&self) -> Result<Response> {
        let now = now();
        if self.today(now).await?.is_some() {
            // Woken early: the day isn't over yet.
            let wait_ms = time::until_midnight(now) * 1000;
            self.state
                .storage()
                .set_alarm(i64::try_from(wait_ms).unwrap_or(i64::MAX))
                .await?;
        }
        Response::ok("closed")
    }
}
