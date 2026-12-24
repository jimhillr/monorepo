//! `gate_state`, a Workers RPC method on this Worker's default entrypoint
//! (forge issue `agents-read-coordinator-state`). It is not a route, so
//! nothing on the internet can call it: only a Worker bound to
//! `jimhillr-forge-merger` can, today secret management, which serves it
//! to authorized agent sessions as `GET /gate[?head=<sha>]`
//! (`secrets/service/src/glue_gate.rs`). The merger's public
//! `GET /v1/coordinator` stays behind Cloudflare Access.
//!
//! `worker-build` turns every exported function into a method of the default
//! entrypoint; the method reads `env` from `cloudflare:workers`, since an
//! exported function gets no `this`. Read only: one Durable Object read.

use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
use worker::{Env, Method};

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    static WORKER_ENV: JsValue;
}

fn js(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

/// The coordinator's state as JSON, or only what concerns `head` (a SHA or
/// a prefix of at least 7 hex characters) when it isn't empty
/// ([`crate::gate_view::view`]). A bad head answers `{"error": why}`.
///
/// # Errors
///
/// A Workers runtime error reaching the coordinator, as a string.
#[wasm_bindgen]
pub async fn gate_state(head: String) -> Result<String, JsValue> {
    let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
    // A bad head is refused before the Durable Object read.
    if !head.trim().is_empty()
        && let Err(why) = crate::gate_view::parse_head(&head)
    {
        return Ok(json!({ "error": why }).to_string());
    }
    let mut r = crate::coord_glue::call_do(&env, Method::Get, "/state", None)
        .await
        .map_err(js)?;
    let mut state: Value = r.json().await.map_err(js)?;
    // Only in the whole state: the public key and the signed sample
    // (forge decision 0022).
    state["signing"] = crate::signing::view(
        crate::signing_glue::on(&env),
        crate::signing_glue::key(&env).as_ref(),
    );
    match crate::gate_view::view(&state, Some(&head)) {
        Ok(v) => Ok(v.to_string()),
        Err(why) => Ok(json!({ "error": why }).to_string()),
    }
}
