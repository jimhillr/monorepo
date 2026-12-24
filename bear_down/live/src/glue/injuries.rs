//! The `Injuries` Durable Object (BEAR-020; the rules are in
//! `src/injuries.rs`): each morning in season it asks the `Oddsmaker` for
//! the injuries page as the odds Container writes it now, and keeps the last
//! good one for `GET /api/injuries`. With `ODDS_SEAT` off there is no
//! Container, so it asks nothing. It logs only failures.

use worker::{DurableObject, Env, Request, Response, Result, State, console_log, durable_object};

use super::{fans, headers, now, oddsmaker, text};
use crate::injuries::{self, Page, Tally};

const PAGE: &str = "page";
const TALLY: &str = "tally";

fn stub(env: &Env) -> Result<worker::Stub> {
    env.durable_object("INJURIES")?
        .id_from_name("nfl")?
        .get_stub()
}

/// Makes sure the alarm is set: after a deploy, or a lost alarm. A failure
/// is only logged; the next call tries again.
pub async fn wake(env: &Env) {
    let woken = match stub(env) {
        Ok(stub) => stub.fetch_with_str("https://injuries/wake").await.map(drop),
        Err(e) => Err(e),
    };
    if let Err(e) = woken {
        console_log!("injuries wake failed: {e}");
    }
}

/// How the looks went, for `/infoz`; `None` when it can't be read.
pub async fn tally(env: &Env) -> Option<Tally> {
    let read = async {
        stub(env)?
            .fetch_with_str("https://injuries/tally")
            .await?
            .json()
            .await
    };
    match read.await {
        Ok(tally) => Some(tally),
        Err(e) => {
            console_log!("injuries tally read failed: {e}");
            None
        }
    }
}

/// `GET /api/injuries` on the site's own host: the kept page as JSON, or
/// `204` when there is none.
pub async fn serve(req: &Request, env: &Env) -> Result<Response> {
    if !fans::on_the_site(req, env)? {
        return text("not found\n", 404, "no-store");
    }
    let mut kept = stub(env)?.fetch_with_str("https://injuries/page").await?;
    if kept.status_code() != 200 {
        let h = headers("text/plain; charset=utf-8", "no-store")?;
        return Ok(Response::empty()?.with_status(204).with_headers(h));
    }
    // It changes about once a day.
    let h = headers("application/json", "public, max-age=300")?;
    Ok(Response::ok(kept.text().await?)?.with_headers(h))
}

/// Keeps the newest injuries page, one object for everyone.
#[durable_object(alarm)]
pub struct Injuries {
    state: State,
    env: Env,
}

impl Injuries {
    async fn load_tally(&self) -> Result<Tally> {
        let text: Option<String> = self.state.storage().get(TALLY).await?;
        Ok(text
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default())
    }

    async fn save<T: serde::Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let text =
            serde_json::to_string(value).map_err(|e| worker::Error::RustError(e.to_string()))?;
        self.state.storage().put(key, text).await
    }

    /// One look: the page as nflverse has it now, checked and kept.
    async fn look(&self) -> std::result::Result<Page, String> {
        let answer = oddsmaker::injuries(&self.env).await?;
        let page = injuries::check(&answer)?;
        self.save(PAGE, &page).await.map_err(|e| e.to_string())?;
        Ok(page)
    }
}

impl DurableObject for Injuries {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    /// Internal only, reached through the `INJURIES` binding: `/page` reads
    /// the kept page (404 when there is none), `/tally` the counts, and
    /// `/wake` starts the alarm when there is none (after a deploy, or a
    /// lost alarm).
    async fn fetch(&self, req: Request) -> Result<Response> {
        let storage = self.state.storage();
        match req.path().as_str() {
            "/page" => match storage.get::<String>(PAGE).await? {
                Some(page) => Response::ok(page),
                None => Ok(Response::ok("none kept")?.with_status(404)),
            },
            "/tally" => Response::from_json(&self.load_tally().await?),
            _ => {
                if storage.get_alarm().await?.is_none() {
                    storage.set_alarm(0).await?;
                }
                Response::ok("awake")
            }
        }
    }

    async fn alarm(&self) -> Result<Response> {
        let mut tally = self.load_tally().await?;
        let next = if oddsmaker::is_on(&self.env) && injuries::in_season(now()) {
            let looked = self.look().await;
            if let Err(e) = &looked {
                // The Container's, nflverse's or our storage's failure only.
                console_log!("injuries: {e}");
            }
            tally.looked(looked.as_ref().ok(), now())
        } else {
            tally.wait(now())
        };
        self.save(TALLY, &tally).await?;
        let wait_ms = next.saturating_sub(now()) * 1000;
        self.state
            .storage()
            .set_alarm(i64::try_from(wait_ms).unwrap_or(i64::MAX))
            .await?;
        Response::ok("looked")
    }
}
