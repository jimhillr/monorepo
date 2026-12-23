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
use worker::{
    Date, Env, Headers, Method, Request, RequestInit, Response, Result, Storage, console_log,
};

use crate::change_feed::{self, Record};
use crate::changes::{Change, Review};
use crate::glue::{budget_call, json_err};
use crate::thread_events::{self, Outbox, Owner};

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
/// The `changes` object's side: `get`, `apply`, `seed` and `stale` on a
/// branch's record, `own` (who owns a branch), `events` (the thread events
/// feed). An `apply` or `seed` that approves, lands or closes a change adds
/// a thread event and, with a routine set, an alarm to push it.
pub async fn change_op(storage: &Storage, env: &Env, op: &str, body: &Value) -> Result<Response> {
    if op == "events" {
        let ob: Outbox = storage.get(OUTBOX).await?.unwrap_or_default();
        let since = body["since"].as_u64().unwrap_or(0);
        return Response::from_json(&json!({
            "events": thread_events::since(&ob, since),
            "pushing": routine(env).is_some(),
            "pending": ob.pending.len(),
            "last_result": ob.last_result,
        }));
    }
    let branch = body["branch"].as_str().unwrap_or_default();
    if !crate::git_relay::branch_allowed(branch) {
        return json_err(400, "not a claude/* branch");
    }
    let key = format!("change:{branch}");
    let owner_key = format!("owner:{branch}");
    if op == "own" {
        let owner = match thread_events::parse_owner(&body["owner"]) {
            Ok(o) => o,
            Err(why) => return json_err(400, &why),
        };
        storage.put(&owner_key, &owner).await?;
        return Response::from_json(&json!({ "ok": true, "owner": owner }));
    }
    let rec: Option<Record> = storage.get(&key).await?;
    let now = now_ms();
    let next = match op {
        "get" => {
            let owner: Option<Owner> = storage.get(&owner_key).await?;
            return Response::from_json(&json!({ "record": rec, "owner": owner }));
        }
        "apply" => {
            let Ok(ev) = serde_json::from_value(body["event"].clone()) else {
                return json_err(400, "not a feed event");
            };
            Some(change_feed::apply(rec.clone(), ev, now))
        }
        "seed" => {
            let Some(change) = read_change(&body["change"]) else {
                return json_err(400, "not a change");
            };
            let next = change_feed::seed_change(rec.clone(), branch, &change, now);
            let next = match body["checks"].is_object() {
                true => change_feed::seed_checks(next, &change.head_sha, &body["checks"], now),
                false => next,
            };
            match serde_json::from_value::<Vec<Review>>(body["reviews"].clone()) {
                Ok(reviews) => change_feed::seed_reviews(next, reviews, now),
                Err(_) => next,
            }
        }
        "stale" => change_feed::stale(rec.clone()),
        _ => return json_err(404, "unknown change op"),
    };
    if let Some(r) = &next {
        storage.put(&key, r).await?;
        let owner: Option<Owner> = storage.get(&owner_key).await?;
        let events = thread_events::happened(branch, rec.as_ref(), r, owner.as_ref(), now);
        if !events.is_empty() {
            let push = routine(env).is_some();
            let ob: Outbox = storage.get(OUTBOX).await?.unwrap_or_default();
            let ob = thread_events::add(ob, events, push);
            storage.put(OUTBOX, &ob).await?;
            schedule(storage, &ob, now).await?;
        }
    }
    Response::from_json(&json!({ "ok": true }))
}

/// Where the outbox lives in the `changes` object.
const OUTBOX: &str = "thread-events";

/// The routine to fire and its token, when both are set: the var
/// `PR_EVENTS_ROUTINE` (`trig_...`, in `wrangler.toml`) and the secret
/// `PR_EVENTS_TOKEN` (set by Jim). Either missing: no pushes, feed only.
fn routine(env: &Env) -> Option<(String, String)> {
    let id = env.var("PR_EVENTS_ROUTINE").ok()?.to_string();
    let token = env.secret("PR_EVENTS_TOKEN").ok()?.to_string();
    (thread_events::routine_ok(&id) && !token.is_empty()).then_some((id, token))
}

/// Sets the object's alarm for the next fire, unless one is already set
/// sooner.
async fn schedule(storage: &Storage, ob: &Outbox, now: u64) -> Result<()> {
    let Some(at) = thread_events::next_fire_at(ob) else {
        return Ok(());
    };
    let set = storage.get_alarm().await?;
    if set.is_some_and(|s| u64::try_from(s).unwrap_or(0) <= at) {
        return Ok(());
    }
    let wait = at.saturating_sub(now).max(1_000);
    storage
        .set_alarm(std::time::Duration::from_millis(wait))
        .await
}

/// The `changes` object's alarm: fire the pending events at the routine,
/// then set the next alarm if any are left (a failed fire waits).
pub async fn fire_pending(storage: &Storage, env: &Env) -> Result<Response> {
    let mut ob: Outbox = storage.get(OUTBOX).await?.unwrap_or_default();
    let now = now_ms();
    if ob.pending.is_empty() {
        return Response::ok("nothing pending");
    }
    let Some((id, token)) = routine(env) else {
        // The routine was taken away: keep the feed, drop the queue.
        ob.pending.clear();
        storage.put(OUTBOX, &ob).await?;
        return Response::ok("no routine");
    };
    if thread_events::next_fire_at(&ob).is_some_and(|at| at > now) {
        schedule(storage, &ob, now).await?;
        return Response::ok("not yet");
    }
    let n = ob.pending.len();
    let (status, retry) = send_fire(&id, &token, &thread_events::fire_body(&ob.pending)).await;
    console_log!("thread events: fired {n} at the routine, answer {status}");
    let ob = thread_events::fired(ob, now, status, retry);
    storage.put(OUTBOX, &ob).await?;
    schedule(storage, &ob, now).await?;
    Response::ok("fired")
}

/// One `POST` to the Claude Code routines API. Answers the status (0 if
/// the request failed) and any `Retry-After` seconds; never the token.
#[expect(
    clippy::disallowed_methods,
    reason = "fires the PR events routine on the Claude Code routines API"
)]
async fn send_fire(id: &str, token: &str, body: &Value) -> (u16, Option<u64>) {
    let run = async {
        let h = Headers::new();
        h.set("Authorization", &format!("Bearer {token}"))?;
        h.set("anthropic-version", "2023-06-01")?;
        h.set("Content-Type", "application/json")?;
        let mut init = RequestInit::new();
        init.with_method(Method::Post)
            .with_headers(h)
            .with_body(Some(body.to_string().into()));
        let url = format!("{ROUTINES_API}/{id}/fire");
        let req = Request::new_with_init(&url, &init)?;
        let r = worker::Fetch::Request(req).send().await?;
        let retry = r
            .headers()
            .get("retry-after")?
            .and_then(|v| v.trim().parse().ok());
        Ok::<_, worker::Error>((r.status_code(), retry))
    };
    run.await.unwrap_or((0, None))
}

/// The Claude Code routines API (experimental; platform.claude.com docs
/// "Trigger a routine through the API").
const ROUTINES_API: &str = "https://api.anthropic.com/v1/claude_code/routines";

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
