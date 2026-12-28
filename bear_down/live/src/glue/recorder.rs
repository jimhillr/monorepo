//! The record's Workers side (BEAR-016, Bear Down decision 0016): the
//! `Recorder` Durable Object wakes every 15 minutes, and when the site
//! shows a build it hasn't kept yet, reads all 32 guides and adds one row
//! to Bear Down's own D1 database, unless a kept build has the same inputs
//! key (decision 0019 point 3). Nothing here serves the record: the
//! site's deploy reads it from D1 with its own token (decision 0016).
//!
//! On its first look of a UTC day it also deletes the feedback fans sent
//! over 2 years ago (`src/fans.rs`) and the requests for access nobody
//! answered in 30 days (`src/staff.rs`), so neither needs a schedule of its
//! own.

use bear_down_core::Team;
use bear_down_core::record as published;
use product_db::ProductDb;
use worker::{
    DurableObject, Env, Headers, Request, RequestInit, Response, Result, State, console_log,
    durable_object,
};

use super::ask::ask;
use super::{USER_AGENT, now, staff, var};
use crate::fans;
use crate::record::{self, RECORD_EVERY, StampRow, Step};

/// The last build the recorder handled (recorded, or past the season).
const LAST: &str = "last_published_at";
/// The UTC day (since 1970-01-01) the last daily sweep finished, of old
/// feedback and old requests for access.
const SWEPT: &str = "feedback_swept_day";

fn recorder_stub(env: &Env) -> Result<worker::Stub> {
    env.durable_object("RECORDER")?
        .id_from_name("record")?
        .get_stub()
}

/// Makes sure the recorder's alarm is set: after a deploy, or a lost
/// alarm. A failure is only logged; the next call tries again.
pub async fn wake(env: &Env) {
    let woken = match recorder_stub(env) {
        Ok(stub) => stub.fetch_with_str("https://recorder/wake").await.map(drop),
        Err(e) => Err(e),
    };
    if let Err(e) = woken {
        console_log!("recorder wake failed: {e}");
    }
}

/// The date the last daily sweep finished, for `/infoz`: the
/// Worker keeps no logs, so this is how anyone sees that it runs.
pub async fn swept_on(env: &Env) -> Option<String> {
    let read = async {
        recorder_stub(env)?
            .fetch_with_str("https://recorder/swept")
            .await?
            .json::<Option<u64>>()
            .await
    };
    match read.await {
        Ok(day) => fans::swept_date(day?),
        Err(e) => {
            console_log!("reading the last sweep failed: {e}");
            None
        }
    }
}

/// A file from the site, or why not.
#[expect(
    clippy::disallowed_methods,
    reason = "reads a published file from the Bear Down site"
)]
async fn site_text(url: &str) -> std::result::Result<String, String> {
    let fail = |e: worker::Error| format!("{url}: {e}");
    let h = Headers::new();
    h.set("User-Agent", USER_AGENT).map_err(fail)?;
    let mut init = RequestInit::new();
    init.with_headers(h);
    let req = Request::new_with_init(url, &init).map_err(fail)?;
    let answer = ask(req).await.map_err(fail)?;
    if answer.status != 200 {
        return Err(format!("{url}: HTTP {}", answer.status));
    }
    Ok(answer.body)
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
            let mut kept: Vec<StampRow> = db
                .all(&record::recorded(&entry.published_at))
                .await
                .map_err(|e| e.to_string())?;
            // A build whose inputs key is already kept published the same
            // odds (decision 0019 point 3): no second row for it.
            if let (true, Some(inputs)) = (kept.is_empty(), &entry.inputs) {
                kept = db
                    .all(&record::kept_inputs(inputs))
                    .await
                    .map_err(|e| e.to_string())?;
            }
            if kept.is_empty() {
                db.write(&[record::insert(&entry)?.into()])
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
        storage.put(LAST, stamp).await.map_err(|e| e.to_string())?;
        Ok("recorded")
    }

    /// Today's sweep of old feedback and old requests for access, unless it
    /// is done. One that failed or ran out of the day's writes goes on at
    /// the next look; neither half waits for the other.
    async fn sweep(&self) -> std::result::Result<(), String> {
        let storage = self.state.storage();
        let last: Option<u64> = storage.get(SWEPT).await.map_err(|e| e.to_string())?;
        let now = now();
        if !fans::sweep_due(last, now) {
            return Ok(());
        }
        let requests = staff::prune_requests(&self.env, now).await;
        let feedback = feedback_worker::sweep_feedback(&self.env, Some(fans::OLDER_PROMISE))
            .await
            .map_err(|e| e.to_string())?;
        requests?;
        if feedback {
            storage
                .put(SWEPT, now / crate::time::DAY)
                .await
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

impl DurableObject for Recorder {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    /// Internal only, reached through the `RECORDER` binding: starts the
    /// alarm when there is none (after a deploy, or a lost alarm). `/swept`
    /// only answers the day the last sweep finished, or `null`.
    async fn fetch(&self, req: Request) -> Result<Response> {
        if req.path() == "/swept" {
            let day: Option<u64> = self.state.storage().get(SWEPT).await?;
            return Response::from_json(&day);
        }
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
        if let Err(e) = self.sweep().await {
            console_log!("daily sweep: {e}");
        }
        let wait_ms = i64::try_from(RECORD_EVERY * 1000).unwrap_or(i64::MAX);
        self.state.storage().set_alarm(wait_ms).await?;
        Response::ok(outcome.unwrap_or("not recorded"))
    }
}
