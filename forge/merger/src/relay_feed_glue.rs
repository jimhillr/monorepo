//! Sends [`crate::relay_feed::compact`] events to the relay's
//! `change_event` Workers RPC method over the `RELAY` service binding
//! (today `jimhillr-secrets`, `secrets/service/src/glue_feed.rs`; the
//! binding moves to `forge/relay` with forge decision 0015, phase 2). The
//! method is not a route, so no shared secret is needed. Without the
//! binding the forward is skipped.

use serde_json::Value;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use worker::{Env, console_log};

#[wasm_bindgen]
extern "C" {
    /// The relay Worker's default entrypoint, seen over RPC.
    #[wasm_bindgen(extends = js_sys::Object)]
    type Relay;

    #[wasm_bindgen(method, catch)]
    fn change_event(this: &Relay, event: String) -> Result<js_sys::Promise, JsValue>;
}

/// Forwards a verified webhook if it is about a `claude/*` branch; logs the
/// answer, never fails the webhook.
pub async fn forward(env: &Env, event: &str, payload: &Value) {
    let repo = env
        .var("GITHUB_REPO")
        .map(|v| v.to_string())
        .unwrap_or_default();
    let Some(ev) = crate::relay_feed::compact(event, payload, &repo) else {
        return;
    };
    let Ok(binding) = env.service("RELAY") else {
        return;
    };
    let relay: Relay = binding.into_rpc();
    let answer = match relay.change_event(ev.to_string()) {
        Ok(promise) => JsFuture::from(promise).await,
        Err(e) => Err(e),
    };
    match answer {
        Ok(text) => console_log!("relay feed: {}", text.as_string().unwrap_or_default()),
        Err(e) => console_log!("relay feed failed: {e:?}"),
    }
}
