//! The probe's Workers RPC methods on its default entrypoint, `run_now`
//! and `rows`. They are not routes (the Worker has no public host), so only
//! a Worker bound to it can call them: secret management, for an
//! authorized session's `POST /probe` and `GET /probe`
//! (`secrets/service/src/glue_probe.rs`).
//!
//! `run_now` measures here, in the invocation the session's request
//! started, not in the Durable Object, so its rows show what Cloudflare
//! adds to a request a caller started (the research's H7).

use wasm_bindgen::prelude::*;
use worker::Env;

use crate::Trigger;
use crate::glue::object;

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    static WORKER_ENV: JsValue;
}

fn env() -> Env {
    WORKER_ENV.with(|e| e.clone().unchecked_into())
}

fn js(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

/// Runs the probe once now, unless its week is over or GitHub asked it to
/// wait; starts the week on the first call. Answers the row as JSON, or
/// `{"refuse": why}`.
///
/// # Errors
///
/// A Workers runtime error reaching the Durable Object, as a string.
#[wasm_bindgen]
pub async fn run_now() -> Result<String, JsValue> {
    let env = env();
    let begin = object(
        &env,
        "begin",
        &serde_json::json!({ "trigger": Trigger::Request }),
    )
    .await
    .map_err(js)?;
    if begin.get("refuse").is_some() {
        return Ok(begin.to_string());
    }
    let keep = begin["keep_headers"].as_bool().unwrap_or(true);
    let row = crate::measure::run(&env, Trigger::Request, keep).await;
    let body = serde_json::to_value(&row).map_err(js)?;
    object(&env, "record", &body).await.map_err(js)?;
    Ok(body.to_string())
}

/// The probe's state, the summary by address, site and trigger over every
/// row, and the latest `limit` rows, as JSON.
///
/// # Errors
///
/// A Workers runtime error reaching the Durable Object, as a string.
#[wasm_bindgen]
pub async fn rows(limit: u32) -> Result<String, JsValue> {
    let env = env();
    let v = object(&env, "rows", &serde_json::json!({ "limit": limit }))
        .await
        .map_err(js)?;
    Ok(v.to_string())
}
