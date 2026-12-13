//! The record's Workers side (BEAR-016, Bear Down decision 0016): the
//! `Recorder` Durable Object wakes every 15 minutes, and when the site
//! shows a build it hasn't kept yet, reads all 32 guides and adds one row
//! to Bear Down's own D1 database. `GET /v1/record/entries.jsonl` serves
//! the rows from the database, through the edge cache.

use bear_down_core::Team;
use bear_down_core::record as published;
use product_db::ProductDb;
use worker::{
    Cache, DurableObject, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result,
    State, console_log, durable_object,
};

use super::{USER_AGENT, headers, text, var};
use crate::record::{self, EntryRow, RECORD_EVERY, StampRow, Step};

/// The last build the recorder handled (recorded, or past the season).
const LAST: &str = "last_published_at";

fn recorder_stub(env: &Env) -> Result<worker::Stub> {
    env.durable_object("RECORDER")?
        .id_from_name("record")?
        .get_stub()
}

/// `GET /v1/record/entries.jsonl`. Each miss of the edge cache also makes
/// sure the recorder is awake, so the first read after a deploy starts it.
pub async fn entries(req: &Request, env: &Env) -> Result<Response> {
    let mut url = req.url()?;
    url.set_query(None);
    let key = url.to_string();
    let cache = Cache::default();
    let get = req.method() == Method::Get;
    if get && let Some(hit) = cache.get(key.as_str(), false).await? {
        return Ok(hit);
    }
    if let Err(e) = recorder_stub(env)?
        .fetch_with_str("https://recorder/wake")
        .await
    {
        console_log!("recorder wake failed: {e}");
    }
    let rows: Vec<EntryRow> = match ProductDb::open(env) {
        Ok(db) => match db.all(&record::entries()).await {
            Ok(rows) => rows,
            Err(e) => {
                console_log!("record read failed: {e}");
                return text("the record can't be read right now\n", 503, "no-store");
            }
        },
        Err(e) => {
            console_log!("record database: {e}");
            return text("the record can't be read right now\n", 503, "no-store");
        }
    };
    let h = headers("application/x-ndjson; charset=utf-8", "public, max-age=300")?;
    if record::truncated(rows.len()) {
        h.set("X-Jimhillr-Record-Truncated", "true")?;
    }
    let mut res = Response::ok(record::json_lines(&rows))?.with_headers(h);
    if get {
        // The edge cache isn't there on workers.dev; then every read asks D1.
        let _ = cache.put(key.as_str(), res.cloned()?).await;
    }
    Ok(res)
}

/// A file from the site, or why not.
async fn site_text(url: &str) -> std::result::Result<String, String> {
    let fail = |e: worker::Error| format!("{url}: {e}");
    let h = Headers::new();
    h.set("User-Agent", USER_AGENT).map_err(fail)?;
    let mut init = RequestInit::new();
    init.with_headers(h);
    let req = Request::new_with_init(url, &init).map_err(fail)?;
    let mut res = Fetch::Request(req).send().await.map_err(fail)?;
    if res.status_code() != 200 {
        return Err(format!("{url}: HTTP {}", res.status_code()));
    }
    res.text().await.map_err(fail)
}

/// Keeps what the site published, one row a build.
#[durable_object(alarm)]
pub struct Recorder {
    state: State,
    env: Env,
}

impl Recorder {
    /// One look at the site: records a new build, or says why not.
    async fn record(&self) -> std::result::Result<&'static str, String> {
        let site = var(&self.env, "ALLOWED_ORIGIN");
        let storage = self.state.storage();
        let last: Option<String> = storage.get(LAST).await.map_err(|e| e.to_string())?;
        let bears = site_text(&format!("{site}/rooting.json")).await.ok();
        let stamp = match record::step(bears.as_deref(), last.as_deref()) {
            Step::Unreadable => return Err("the site's guide couldn't be read".into()),
            Step::Same => return Ok("same build"),
            Step::New(stamp) => stamp,
        };
        let mut guides = Vec::with_capacity(32);
        for team in Team::all() {
            match (team == Team::BEARS, &bears) {
                (true, Some(guide)) => guides.push(guide.clone()),
                _ => {
                    guides
                        .push(site_text(&format!("{site}{}", published::guide_path(team))).await?);
                }
            }
        }
        let commit = site_text(&format!("{site}/version.json"))
            .await
            .ok()
            .and_then(|v| published::commit(&v));
        // A half-deployed site (guides from two builds) is an error: the
        // stamp isn't kept, so the next look tries again.
        if let Some(entry) = published::from_guides(&guides, commit)? {
            let db = ProductDb::open(&self.env).map_err(|e| e.to_string())?;
            let kept: Vec<StampRow> = db
                .all(&record::recorded(&entry.published_at))
                .await
                .map_err(|e| e.to_string())?;
            if kept.is_empty() {
                db.write(&[record::insert(&entry)?.into()])
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
        storage.put(LAST, stamp).await.map_err(|e| e.to_string())?;
        Ok("recorded")
    }
}

impl DurableObject for Recorder {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    /// Internal only, reached through the `RECORDER` binding: starts the
    /// alarm when there is none (after a deploy, or a lost alarm).
    async fn fetch(&self, _req: Request) -> Result<Response> {
        if self.state.storage().get_alarm().await?.is_none() {
            self.state.storage().set_alarm(0).await?;
        }
        Response::ok("awake")
    }

    async fn alarm(&self) -> Result<Response> {
        let outcome = self.record().await;
        if let Err(e) = &outcome {
            // The site's or the database's failure only: nothing about fans.
            console_log!("record: {e}");
        }
        let wait_ms = i64::try_from(RECORD_EVERY * 1000).unwrap_or(i64::MAX);
        self.state.storage().set_alarm(wait_ms).await?;
        Response::ok(outcome.unwrap_or("not recorded"))
    }
}
