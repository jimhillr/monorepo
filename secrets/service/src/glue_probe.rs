//! The git 429 probe's side of secret management (forge issue
//! `github-git-429-probe`, the `forge/probe` Worker). Built only for wasm.
//!
//! - `probe_token`, a Workers RPC method on this Worker's default
//!   entrypoint. It is not a route, so only a Worker bound to
//!   `jimhillr-secrets` can call it: the probe. It answers a read-only
//!   agent App token for `jimhillr/monorepo`
//!   ([`github::probe_token_request`]), or a refusal while github.com is
//!   stopped here (forge decision 0019 rule 3). The token never leaves
//!   Cloudflare and is never logged.
//! - `GET /probe` and `POST /probe`, agent-authorized routes (the
//!   `fetch` handler in `glue`): a session reads the probe's rows, or
//!   starts one run now, over the `PROBE` service binding. A run started
//!   here is the probe's "request" trigger, which tests whether a header
//!   Cloudflare adds for the caller matters (the research's H7).

use serde_json::json;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use worker::{Env, Request, Response, Result, console_log};

use crate::github::{self, Minted};
use crate::glue::{RATE_LIMITED, budget_call, json_err, mint_github_with, now_secs};
use crate::glue_feed::WORKER_ENV;
use crate::policy;

thread_local! {
    /// The probe's read-only token, kept in this isolate only.
    static PROBE_TOKEN: std::cell::RefCell<Option<(u64, Minted)>> = const { std::cell::RefCell::new(None) };
}

/// A read-only agent App token for the probe, as JSON: `{"token",
/// "expires_at"}`, or `{"refuse": why}` while github.com is stopped or the
/// mint failed. Never throws, so the probe always has an answer to record.
///
/// # Errors
///
/// None in practice; the signature is what Workers RPC needs.
#[wasm_bindgen]
pub async fn probe_token() -> std::result::Result<String, JsValue> {
    let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
    let now = now_secs();
    if let Ok(b) = budget_call(&env, policy::GITHUB, "status", json!({})).await {
        let until = b["stopped_until"].as_u64().unwrap_or(0);
        if until > now {
            let why = b["reason"].as_str().unwrap_or("stopped");
            return Ok(
                json!({ "refuse": format!("github.com is stopped until {until}: {why}") })
                    .to_string(),
            );
        }
    }
    let cached = PROBE_TOKEN.with_borrow(|t| {
        t.as_ref()
            .filter(|(exp, _)| github::reusable(*exp, now, github::RELAY_MARGIN_SECS))
            .map(|(_, m)| m.clone())
    });
    let minted = match cached {
        Some(m) => Ok(m),
        None => mint_github_with(&env, &github::probe_token_request()).await,
    };
    match minted {
        Ok(m) => {
            if let Some(exp) = github::expires_secs(&m.expires_at) {
                PROBE_TOKEN.set(Some((exp, m.clone())));
            }
            Ok(json!(m).to_string())
        }
        Err(e) => {
            console_log!("probe mint failed: {e}");
            if e.contains(RATE_LIMITED) {
                let body = json!({ "host": policy::GITHUB, "reason": "rate limit while minting for the probe" });
                if budget_call(&env, policy::GITHUB, "stop", body)
                    .await
                    .is_err()
                {
                    console_log!("recording the github.com stop failed");
                }
            }
            Ok(json!({ "refuse": e }).to_string())
        }
    }
}

#[wasm_bindgen]
extern "C" {
    /// The probe Worker's default entrypoint, seen over RPC
    /// (`forge/probe/src/rpc.rs`).
    #[wasm_bindgen(extends = js_sys::Object)]
    type Probe;

    #[wasm_bindgen(method, catch)]
    fn run_now(this: &Probe) -> std::result::Result<js_sys::Promise, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn rows(this: &Probe, limit: u32) -> std::result::Result<js_sys::Promise, JsValue>;
}

/// How many rows `GET /probe` returns unless `?limit=` says otherwise.
const ROWS: u32 = 200;

/// `GET /probe[?limit=n]` reads the probe's state, summary and latest rows;
/// `POST /probe` runs it once now. The caller is already authorized.
pub async fn handle(req: Request, env: &Env) -> Result<Response> {
    let Ok(binding) = env.service("PROBE") else {
        return json_err(404, "the git 429 probe is not bound (forge/probe)");
    };
    let probe: Probe = binding.into_rpc();
    let call = if req.method() == worker::Method::Post {
        probe.run_now()
    } else {
        let limit = req
            .url()?
            .query_pairs()
            .find(|(k, _)| k == "limit")
            .and_then(|(_, v)| v.parse().ok())
            .unwrap_or(ROWS);
        probe.rows(limit)
    };
    let answer = match call {
        Ok(promise) => JsFuture::from(promise).await,
        Err(e) => Err(e),
    };
    match answer {
        Ok(text) => {
            let text = text.as_string().unwrap_or_default();
            let mut r = Response::ok(text)?;
            r.headers_mut().set("Content-Type", "application/json")?;
            Ok(r)
        }
        Err(e) => json_err(502, &format!("the probe failed: {e:?}")),
    }
}
