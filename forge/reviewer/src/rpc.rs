//! The fallback sweep as a Workers RPC method, `sweep`, on this Worker's
//! default entrypoint. It is not a route, so nothing on the internet can
//! call it: only a Worker with a service binding to `jimhillr-forge-reviewer`
//! can (today `forge/merger`, every 10 minutes). No shared secret is needed
//! (Jim, 2026-12-08: "can't we restrict this more cleanly through
//! infrastructure").
//!
//! `worker-build` turns every exported function into a method of the default
//! entrypoint; the method reads `env` from `cloudflare:workers`, since an
//! exported function gets no `this`.

use wasm_bindgen::prelude::*;
use worker::Env;

use crate::glue::{evaluate_targets, secret_non_empty};

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    static WORKER_ENV: JsValue;
}

/// How much of the sweep's JSON answer goes back to the caller's log.
const ANSWER_CHARS: usize = 400;

/// Sweeps the open pull requests auto-review could approve. Answers
/// `"<status> <start of the JSON body>"` for the caller to log.
///
/// # Errors
///
/// A Workers runtime error while sweeping, as a string.
#[wasm_bindgen]
pub async fn sweep() -> Result<String, JsValue> {
    let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
    let Some(app_key) = secret_non_empty(&env, "GITHUB_APP_KEY") else {
        return Ok("503 reviewer not configured: GITHUB_APP_KEY is missing".into());
    };
    let mut answer = evaluate_targets(&env, &app_key, None, None)
        .await
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    let body = answer
        .text()
        .await
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    let start: String = body.chars().take(ANSWER_CHARS).collect();
    Ok(format!("{} {start}", answer.status_code()))
}
