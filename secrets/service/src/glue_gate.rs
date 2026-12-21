//! `GET /gate[?head=<sha>]`, an agent-authorized route (the `fetch`
//! handler in `glue`): the merge gate's coordinator state, or only one
//! head's queue entry, read over the `GATE` service binding from the
//! merger's `gate_state` Workers RPC method
//! (`forge/merger/src/gate_rpc.rs`, forge issue
//! `agents-read-coordinator-state`). A session sees why the gate holds an
//! approved, green change (`blocked`, `waits_for`, `ready_since`, each
//! forge's `checks_ok` and `verdict`) without asking Jim to open the
//! merger's Access-protected `GET /v1/coordinator`. Read only, built only
//! for wasm.

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use worker::{Env, Request, Response, Result};

use crate::glue::json_err;

#[wasm_bindgen]
extern "C" {
    /// The merger Worker's default entrypoint, seen over RPC.
    #[wasm_bindgen(extends = js_sys::Object)]
    type Merger;

    #[wasm_bindgen(method, catch)]
    fn gate_state(this: &Merger, head: String) -> std::result::Result<js_sys::Promise, JsValue>;
}

/// The caller is already authorized. A bad head is a 400; the merger
/// checks it.
pub async fn handle(req: Request, env: &Env) -> Result<Response> {
    let Ok(binding) = env.service("GATE") else {
        return json_err(404, "the merge gate is not bound (forge/merger)");
    };
    let head = req
        .url()?
        .query_pairs()
        .find(|(k, _)| k == "head")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    let merger: Merger = binding.into_rpc();
    let answer = match merger.gate_state(head) {
        Ok(promise) => JsFuture::from(promise).await,
        Err(e) => Err(e),
    };
    match answer {
        Ok(text) => {
            let text = text.as_string().unwrap_or_default();
            let refused = serde_json::from_str::<serde_json::Value>(&text)
                .is_ok_and(|v| v.get("error").is_some());
            let mut r = Response::ok(text)?.with_status(if refused { 400 } else { 200 });
            r.headers_mut().set("Content-Type", "application/json")?;
            r.headers_mut().set("Cache-Control", "no-store")?;
            Ok(r)
        }
        Err(e) => json_err(502, &format!("the merge gate failed: {e:?}")),
    }
}
