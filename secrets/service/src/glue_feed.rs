//! The workers-rs glue for [`crate::change_feed`], built only for wasm.
//!
//! - `change_event`, a Workers RPC method on this Worker's default
//!   entrypoint. It is not a route, so only a Worker bound to
//!   `jimhillr-secrets` can call it: today the forge merger, which forwards
//!   the `jimhillr-gate` App's webhooks for `claude/*` branches
//!   (`forge/merger/src/relay_feed.rs`). No shared secret is needed.
//! - The records live in the `BUDGET` Durable Object named `changes`, one
//!   storage key per branch, so each update is one read and one write
//!   inside the object (never two callers at once).
//! - [`cached`], [`seed`], [`seed_reviews`] and [`mark_stale`] are what
//!   `glue_relay` calls.

use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
use worker::{Date, Env, Response, Result, Storage, console_log};

use crate::change_feed::{self, Record};
use crate::changes::{Change, Review};
use crate::glue::{budget_call, json_err};

/// The object in the `BUDGET` namespace that holds the records.
const CHANGES: &str = "changes";

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    pub(crate) static WORKER_ENV: JsValue;
}

pub(crate) fn now_ms() -> u64 {
    Date::now().as_millis()
}

/// Records one forwarded webhook. Answers `"kept <branch>"` or why not,
/// for the caller's log; never throws for a bad event, so a malformed
/// forward can't fail the merger's webhook.
///
/// # Errors
///
/// A Workers runtime error reaching the Durable Object, as a string.
#[wasm_bindgen]
pub async fn change_event(event: String) -> std::result::Result<String, JsValue> {
    let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
    let ev = match change_feed::parse_event(&event) {
        Ok(ev) => ev,
        Err(why) => return Ok(format!("refused: {why}")),
    };
    let branch = ev.branch().to_string();
    let body = json!({ "branch": branch, "event": ev });
    budget_call(&env, CHANGES, "change/apply", body)
        .await
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    Ok(format!("kept {branch}"))
}

/// The branch's record, or `None` (missing, or the object unreachable).
pub async fn cached(env: &Env, branch: &str) -> Option<Record> {
    let v = budget_call(env, CHANGES, "change/get", json!({ "branch": branch }))
        .await
        .ok()?;
    serde_json::from_value(v["record"].clone()).ok()
}

/// Writes a GitHub read back into the record: the change, and its head's
/// checks when `checks` is the `check-runs` answer.
pub async fn seed(env: &Env, branch: &str, change: &Change, checks: Option<&Value>) {
    let mut c = json!(change);
    // `Change` skips its GraphQL id when serialized for sessions.
    c["node_id"] = json!(change.node_id);
    let body = json!({ "branch": branch, "change": c, "checks": checks });
    if budget_call(env, CHANGES, "change/seed", body)
        .await
        .is_err()
    {
        console_log!("relay: keeping {branch}'s GitHub read failed");
    }
}

/// Writes a forge read of the change's whole review list into the record,
/// with the change it is for.
pub async fn seed_reviews(env: &Env, branch: &str, change: &Change, reviews: &[Review]) {
    let mut c = json!(change);
    c["node_id"] = json!(change.node_id);
    let body = json!({ "branch": branch, "change": c, "reviews": reviews });
    if budget_call(env, CHANGES, "change/seed", body)
        .await
        .is_err()
    {
        console_log!("relay: keeping {branch}'s reviews failed");
    }
}

/// After a push moves the branch: the next read goes to GitHub.
pub async fn mark_stale(env: &Env, branch: &str) {
    let body = json!({ "branch": branch });
    if budget_call(env, CHANGES, "change/stale", body)
        .await
        .is_err()
    {
        console_log!("relay: marking {branch}'s record stale failed");
    }
}

/// The `changes` object's side: `get`, `apply`, `seed` and `stale`.
pub async fn change_op(storage: &Storage, op: &str, body: &Value) -> Result<Response> {
    let branch = body["branch"].as_str().unwrap_or_default();
    if !crate::git_relay::branch_allowed(branch) {
        return json_err(400, "not a claude/* branch");
    }
    let key = format!("change:{branch}");
    let rec: Option<Record> = storage.get(&key).await?;
    let now = now_ms();
    let next = match op {
        "get" => return Response::from_json(&json!({ "record": rec })),
        "apply" => {
            let Ok(ev) = serde_json::from_value(body["event"].clone()) else {
                return json_err(400, "not a feed event");
            };
            Some(change_feed::apply(rec, ev, now))
        }
        "seed" => {
            let Some(change) = read_change(&body["change"]) else {
                return json_err(400, "not a change");
            };
            let rec = change_feed::seed_change(rec, branch, &change, now);
            let rec = match body["checks"].is_object() {
                true => change_feed::seed_checks(rec, &change.head_sha, &body["checks"], now),
                false => rec,
            };
            match serde_json::from_value::<Vec<Review>>(body["reviews"].clone()) {
                Ok(reviews) => change_feed::seed_reviews(rec, reviews, now),
                Err(_) => rec,
            }
        }
        "stale" => change_feed::stale(rec),
        _ => return json_err(404, "unknown change op"),
    };
    if let Some(r) = &next {
        storage.put(&key, r).await?;
    }
    Response::from_json(&json!({ "ok": true }))
}

fn read_change(v: &Value) -> Option<Change> {
    let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    Some(Change {
        forge: crate::routing::Forge::parse(v["forge"].as_str()?)?,
        number: v["number"].as_u64()?,
        url: s("url"),
        state: s("state"),
        draft: v["draft"].as_bool().unwrap_or(false),
        title: s("title"),
        head_sha: s("head_sha"),
        node_id: s("node_id"),
    })
}
