//! `infra_read_token`, a Workers RPC method on this Worker's default
//! entrypoint for the weekly infra drift check (`operate/job_runner`, step
//! `infra-drift`). It is not a route, so only a Worker bound to
//! `jimhillr-secrets` can call it: the job runner. It answers an hour-long
//! token of the read-only `jimhillr-infra-read` App
//! ([`github::infra_read_token_request`]), or a refusal while github.com is
//! stopped here (forge decision 0019 rule 3). The App's key stays in this
//! Worker, where Infra Mint copies it (`GH_INFRA_READ_APP_KEY`,
//! infra/docs/secrets.toml); the token never leaves Cloudflare and is never
//! logged. Built only for wasm.

use serde_json::json;
use wasm_bindgen::prelude::*;
use worker::{Env, console_log};

use crate::glue::{RATE_LIMITED, app_token, budget_call, now_secs};
use crate::glue_feed::WORKER_ENV;
use crate::{github, policy};

thread_local! {
    /// This App's installation on the repository, apart from the agent App's.
    static INFRA_INSTALLATION: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// A read-only settings token as JSON: `{"token", "expires_at"}`, or
/// `{"refuse": why}`. Never throws, so the check can always say why it
/// couldn't run. Not cached: one weekly run uses one token.
///
/// # Errors
///
/// None in practice; the signature is what Workers RPC needs.
#[wasm_bindgen]
pub async fn infra_read_token() -> std::result::Result<String, JsValue> {
    let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
    Ok(match mint(&env).await {
        Ok(minted) => json!(minted).to_string(),
        Err(why) => {
            console_log!("infra read mint failed: {why}");
            json!({ "refuse": why }).to_string()
        }
    })
}

async fn mint(env: &Env) -> std::result::Result<github::Minted, String> {
    if let Ok(b) = budget_call(env, policy::GITHUB, "status", json!({})).await {
        let until = b["stopped_until"].as_u64().unwrap_or(0);
        if until > now_secs() {
            let why = b["reason"].as_str().unwrap_or("stopped");
            return Err(format!("github.com is stopped until {until}: {why}"));
        }
    }
    let secret = |name: &str| {
        env.secret(name)
            .map(|v| v.to_string())
            .map_err(|_| format!("{name} isn't set yet (Infra Mint writes it)"))
    };
    let app_id = secret("GH_INFRA_READ_APP_ID")?;
    let pem = secret("GH_INFRA_READ_APP_KEY")?;
    let body = github::infra_read_token_request();
    let minted = app_token(env, &app_id, &pem, &INFRA_INSTALLATION, &body).await;
    if let Err(e) = &minted {
        INFRA_INSTALLATION.set(None);
        if e.contains(RATE_LIMITED) {
            let body = json!({ "host": policy::GITHUB, "reason": "rate limit while minting for the drift check" });
            if budget_call(env, policy::GITHUB, "stop", body)
                .await
                .is_err()
            {
                console_log!("recording the github.com stop failed");
            }
        }
    }
    minted
}
