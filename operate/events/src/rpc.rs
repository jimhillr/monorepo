//! The hub's Workers RPC methods, on its default entrypoint: `publish`,
//! `read` and `health`. They are not routes, and the Worker has no public
//! address, so only a Worker with a service binding to the hub, added by a
//! reviewed PR, can call them.
//!
//! Each answers JSON. `{"refused": why}` means the call was wrong and
//! trying again won't help; a thrown error is worth another try.

use events_envelope::Event;
use serde_json::json;
use wasm_bindgen::prelude::*;
use worker::Env;

use crate::glue::{Ask, ask};

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    static WORKER_ENV: JsValue;
}

async fn answer(question: Ask) -> Result<String, JsValue> {
    let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
    ask(&env, &question)
        .await
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Adds one event (`Event::to_json`) to the log. Answers its place,
/// `{"seq": 41, "duplicate": false}`; an ID the log already holds is a
/// duplicate and adds nothing, so a sender that isn't sure sends again.
///
/// # Errors
///
/// The log could not take it now: keep the event and try again.
#[wasm_bindgen]
pub async fn publish(event: String) -> Result<String, JsValue> {
    match Event::from_json(&event) {
        Ok(event) => answer(Ask::Publish(event)).await,
        Err(why) => Ok(json!({ "refused": why }).to_string()),
    }
}

/// Up to `limit` (at most 100) events for `subscription`
/// (`<project>/<name>`) after `after`, as
/// `{"events": [...], "next": 41, "more": false, "missed": 0}`. Passing the
/// last answer's `next` as `after` says those are done with; with no
/// `after` it reads from the subscription's place and moves nothing.
///
/// # Errors
///
/// The log could not answer now.
#[wasm_bindgen]
pub async fn read(
    subscription: String,
    after: Option<f64>,
    limit: Option<u32>,
) -> Result<String, JsValue> {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a place in the log is a whole number far below 2^53"
    )]
    let after = after.map(|a| a as i64);
    answer(Ask::Read {
        subscription,
        after,
        limit: limit.unwrap_or(crate::log::MAX_READ),
    })
    .await
}

/// How the hub and every subscription are doing (`crate::report`).
///
/// # Errors
///
/// The log could not answer now.
#[wasm_bindgen]
pub async fn health() -> Result<String, JsValue> {
    answer(Ask::Health).await
}
