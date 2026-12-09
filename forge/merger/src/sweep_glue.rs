//! Calls the reviewer bot's `sweep` Workers RPC method over the `REVIEWER`
//! service binding (`crate::sweep`, `forge/reviewer/src/rpc.rs`). The sweep
//! is not a route on the reviewer, so only a Worker bound to it can start one
//! and no shared secret is needed. Without the binding the call is skipped.

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use worker::{Env, console_log};

#[wasm_bindgen]
extern "C" {
    /// The reviewer Worker's default entrypoint, seen over RPC.
    #[wasm_bindgen(extends = js_sys::Object)]
    type Reviewer;

    #[wasm_bindgen(method, catch)]
    fn sweep(this: &Reviewer) -> Result<js_sys::Promise, JsValue>;
}

/// Asks the reviewer to sweep the open PRs; logs the answer, never fails
/// the cron run.
pub async fn run(env: &Env) {
    let Ok(binding) = env.service("REVIEWER") else {
        return;
    };
    let reviewer: Reviewer = binding.into_rpc();
    let answer = match reviewer.sweep() {
        Ok(promise) => JsFuture::from(promise).await,
        Err(e) => Err(e),
    };
    match answer {
        Ok(text) => console_log!("reviewer sweep: {}", text.as_string().unwrap_or_default()),
        Err(e) => console_log!("reviewer sweep failed: {e:?}"),
    }
}
