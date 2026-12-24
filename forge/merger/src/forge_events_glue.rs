//! Tells the event hub what a GitHub webhook said ([`crate::forge_events`]),
//! over the same `EVENTS` binding as a landing ([`crate::outbox_glue`]).
//!
//! It runs beside the webhook's own work (`Context::wait_until`), never in
//! it: the read that lands a change doesn't wait for it, and the webhook's
//! answer is the same whatever happens here. One try each; a failure is only
//! logged. GitHub is read only for checks, after the gate's own reads.

use serde_json::{Value, json};
use worker::{Env, Method, Result, Storage, console_log};

use crate::coord_glue::call_do;
use crate::forge_events::{Awaited, CheckDone, Heard, ended, from_github};
use crate::github_glue::Hub;
use crate::outbox::Told;
use events_envelope::event::ChecksState;
use events_envelope::{CommitId, Event};

/// Where the coordinator's object keeps the [`Awaited`] commits: beside the
/// gate's state, not in it, so nothing here can keep that from loading.
const AWAITED_KEY: &str = "checks-awaited";

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

/// What the webhook means for the hub, if anything.
pub fn hear(env: &Env, event: &str, payload: &Value) -> Option<Heard> {
    let repo = env.var("GITHUB_REPO").ok()?.to_string();
    from_github(event, payload, &repo).unwrap_or_else(|why| {
        console_log!("events: a {event} webhook can't be an event: {why}");
        None
    })
}

/// Tells the hub what was heard; logs why not, and never fails.
pub async fn tell(env: Env, heard: Heard) {
    let told = match heard {
        Heard::Change { head, event } => publish(&env, &head, &event).await,
        Heard::Check(check) => checks(&env, &check).await,
    };
    if let Err(e) = told {
        console_log!("events: not told: {e}");
    }
}

/// Publishes `event`, unless the gate landed the change: it tells of that
/// itself, and the forge's own webhook about it comes later.
async fn publish(env: &Env, head: &CommitId, event: &Event) -> Result<()> {
    let name = event.kind().name();
    let mut r = call_do(
        env,
        Method::Post,
        "/gate-landed",
        Some(&json!({ "sha": head.as_str() })),
    )
    .await?;
    // No answer is no event: a landed change told as closed is worse.
    let landed = r.json::<Value>().await?["landed"]
        .as_bool()
        .ok_or_else(|| err("the coordinator didn't say whether it landed"))?;
    if landed {
        console_log!("events: {head} is the gate's own landing, no {name}");
        return Ok(());
    }
    match crate::outbox_glue::send(env, event.to_json().map_err(err)?).await {
        Ok(Told::Yes) => {
            console_log!("events: told the hub {name} for {}", event.subject());
            Ok(())
        }
        Ok(Told::Refused(why)) => Err(err(format!("{name} refused: {why}"))),
        Ok(Told::Unclear) => Err(err(format!("{name}: an answer we don't know"))),
        Err(why) => Err(err(format!("{name}: {why}"))),
    }
}

/// Reads every check on the commit once its `CI result` is in, and tells
/// the hub when all have finished. The commit is marked as awaited before
/// the read, so a check that finishes during it starts a read of its own.
async fn checks(env: &Env, check: &CheckDone) -> Result<()> {
    let head = check.head.as_str();
    let ask = json!({ "head": head, "last_job": check.last_job });
    let mut r = call_do(env, Method::Post, "/check-done", Some(&ask)).await?;
    if r.json::<Value>().await?["read"] != true || !crate::github_glue::enabled(env) {
        return Ok(());
    }
    let mut hub = Hub::sign_in_with(env, json!({"checks": "read", "metadata": "read"})).await?;
    let runs = hub
        .get(&format!("commits/{head}/check-runs?per_page=100"))
        .await?;
    let state = match ended(&runs) {
        Ok(state) => state,
        Err(why) => {
            console_log!("events: checks on {head} aren't finished: {why}");
            return Ok(());
        }
    };
    publish(env, &check.head, &check.event(state, &runs).map_err(err)?).await?;
    if state == ChecksState::Passed {
        let body = json!({ "head": head });
        call_do(env, Method::Post, "/checks-passed", Some(&body)).await?;
    }
    Ok(())
}

/// The coordinator object's side of [`checks`]: `None` for another route.
/// It never reads or writes the gate's own state.
pub async fn object(storage: &Storage, path: &str, body: &Value) -> Result<Option<Value>> {
    if !matches!(path, "/check-done" | "/checks-passed") {
        return Ok(None);
    }
    let saved = storage.get::<String>(AWAITED_KEY).await?;
    let before: Awaited = saved
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let mut awaited = before.clone();
    let head = body["head"].as_str().unwrap_or_default();
    let mut read = false;
    if path == "/check-done" {
        read = awaited.worth_a_read(head, body["last_job"] == true);
    } else {
        awaited.passed(head);
    }
    if awaited != before {
        let text = serde_json::to_string(&awaited).map_err(err)?;
        storage.put(AWAITED_KEY, text).await?;
    }
    Ok(Some(json!({ "read": read })))
}
