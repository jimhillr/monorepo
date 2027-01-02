//! Gathers what one `OpenTofu` step runs with ([`TofuAsk`]): the stack's state
//! from the state Worker, and its read-only credentials from this Worker's
//! secrets and secret management. Everything here is read, over service
//! bindings or HTTPS, and nothing of it is logged. Built only for wasm.

use std::collections::BTreeMap;

use serde_json::Value;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use worker::{Env, Fetch, Headers, Method, Request, RequestInit, js_sys};

use crate::tofu::{PASSPHRASE, REPOSITORY, Ruleset, Stack, TofuAsk};

const CLOUDFLARE: &str = "https://api.cloudflare.com/client/v4";
const GITHUB: &str = "https://api.github.com";

#[wasm_bindgen]
extern "C" {
    /// The state Worker's default entrypoint, seen over RPC
    /// (`tofu_state/src/lib.rs`).
    #[wasm_bindgen(extends = js_sys::Object)]
    type StateWorker;

    #[wasm_bindgen(method, catch)]
    fn read_state(
        this: &StateWorker,
        stack: String,
    ) -> std::result::Result<js_sys::Promise, JsValue>;

    /// Secret management's (`secrets/service/src/glue_infra_read.rs`).
    #[wasm_bindgen(extends = js_sys::Object)]
    type SecretManagement;

    #[wasm_bindgen(method, catch)]
    fn infra_read_token(this: &SecretManagement) -> std::result::Result<js_sys::Promise, JsValue>;
}

/// The JSON a method answered, or its `{"refuse": why}` as the error.
async fn answered(
    who: &str,
    call: std::result::Result<js_sys::Promise, JsValue>,
) -> Result<Value, String> {
    let failed = |e: JsValue| format!("{who} failed: {}", crate::glue::js_text(&e));
    let text = JsFuture::from(call.map_err(failed)?)
        .await
        .map_err(failed)?
        .as_string()
        .unwrap_or_default();
    // Never the text itself: it holds a state or a token.
    let answer: Value =
        serde_json::from_str(&text).map_err(|_| format!("{who} didn't answer JSON"))?;
    match answer["refuse"].as_str() {
        Some(why) => Err(format!("{who}: {why}")),
        None => Ok(answer),
    }
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_string()
}

fn secret(env: &Env, name: &str) -> Result<String, String> {
    env.secret(name)
        .map(|v| v.to_string())
        .map_err(|_| format!("{name} isn't set yet (Infra Mint writes it)"))
}

#[expect(
    clippy::disallowed_methods,
    reason = "GET on Cloudflare's and GitHub's APIs with the check's own read-only tokens"
)]
async fn get(url: &str, token: &str) -> Result<Value, String> {
    let said = |e: worker::Error| format!("GET {url}: {e}");
    let headers = Headers::new();
    for (name, value) in [
        ("Authorization", format!("Bearer {token}").as_str()),
        ("Accept", "application/json"),
        ("User-Agent", "jimhillr-job-runner"),
    ] {
        headers.set(name, value).map_err(said)?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(headers);
    let request = Request::new_with_init(url, &init).map_err(said)?;
    let mut response = Fetch::Request(request).send().await.map_err(said)?;
    let status = response.status_code();
    if status != 200 {
        return Err(format!("GET {url}: HTTP {status}"));
    }
    response.json().await.map_err(said)
}

/// The one account `token` reaches, so the Worker keeps no account id.
async fn account(token: &str) -> Result<String, String> {
    let listed = get(&format!("{CLOUDFLARE}/accounts?per_page=2"), token).await?;
    match listed["result"].as_array().map(Vec::as_slice) {
        Some([only]) => Ok(text(only, "id")),
        _ => Err("the Cloudflare token doesn't reach exactly one account".to_string()),
    }
}

/// Everything the check of `stack` runs with.
///
/// # Errors
///
/// Naming what couldn't be read, never a value.
pub(crate) async fn gather(env: &Env, stack: Stack) -> Result<TofuAsk, String> {
    let mut vars = BTreeMap::from([(
        PASSPHRASE.to_string(),
        secret(env, "TOFU_STATE_PASSPHRASE")?,
    )]);
    let mut rulesets = None;
    let mut private_reporting = None;
    match stack {
        Stack::Auth0 => {
            for (name, slot) in [
                ("AUTH0_DOMAIN", "AUTH0_INFRA_READ_DOMAIN"),
                ("AUTH0_CLIENT_ID", "AUTH0_INFRA_READ_CLIENT_ID"),
                ("AUTH0_CLIENT_SECRET", "AUTH0_INFRA_READ_CLIENT_SECRET"),
            ] {
                vars.insert(name.to_string(), secret(env, slot)?);
            }
        }
        Stack::Cloudflare => {
            let token = secret(env, "CLOUDFLARE_INFRA_DRIFT_READ_TOKEN")?;
            vars.insert(
                "TF_VAR_cloudflare_account_id".to_string(),
                account(&token).await?,
            );
            vars.insert("CLOUDFLARE_API_TOKEN".to_string(), token);
        }
        Stack::Github => {
            let secrets: SecretManagement = env
                .service("SECRETS")
                .map_err(|e| e.to_string())?
                .into_rpc();
            let minted = answered("secret management", secrets.infra_read_token()).await?;
            let token = text(&minted, "token");
            let url = format!("{GITHUB}/repos/{REPOSITORY}/rulesets?per_page=100");
            let listed = get(&url, &token).await?;
            rulesets = Some(
                serde_json::from_value::<Vec<Ruleset>>(listed)
                    .map_err(|_| "GitHub didn't list the rulesets".to_string())?,
            );
            let url = format!("{GITHUB}/repos/{REPOSITORY}/private-vulnerability-reporting");
            let on = get(&url, &token).await?["enabled"].as_bool();
            private_reporting =
                Some(on.ok_or("GitHub didn't say whether private vulnerability reporting is on")?);
            vars.insert("GITHUB_TOKEN".to_string(), token);
        }
    }
    // Last, so the state is as new as what it is compared with.
    let states: StateWorker = env
        .service("TOFU_STATE")
        .map_err(|e| e.to_string())?
        .into_rpc();
    let stored = answered(
        "the state Worker",
        states.read_state(stack.name().to_string()),
    )
    .await?;
    let ask = TofuAsk {
        state: text(&stored, "state"),
        written_at: text(&stored, "written_at"),
        env: vars,
        rulesets,
        private_reporting,
    };
    ask.check(stack)?;
    Ok(ask)
}
