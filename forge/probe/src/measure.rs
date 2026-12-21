//! One run of the probe, from wherever it was started: the Durable
//! Object's alarm (a timer run) or the `run_now` RPC method (a run started
//! by a session's request). Built only for wasm.
//!
//! In order: Cloudflare's trace page (the site), the echo host (the
//! address, and the headers it received), a token from secret management,
//! the git read, the echo host again, and after a limit answer one
//! `GET /rate_limit`. Nothing reaches GitHub without a token.

use std::collections::BTreeMap;

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
#[expect(
    clippy::disallowed_types,
    reason = "the probe's whole job is a few outbound reads; each call site has its own expect"
)]
use worker::Fetch;
use worker::{Date, Env, Headers, Request, RequestInit};

use crate::{
    Answer, ApiAnswer, GIT_URL, RATE_LIMIT_URL, Row, Token, Trigger, USER_AGENT, api_headers,
    body_prefix, echo_headers, git_headers, is_limit, parse_echo, parse_trace,
};

/// Cloudflare's trace page, for the site a run is in. Overridable by the
/// `TRACE_URL` var.
const TRACE_URL: &str = "https://www.cloudflare.com/cdn-cgi/trace";
/// An echo host for the headers a Worker's request carries. Overridable by
/// `ECHO_URL`. httpbin turned out to be behind Cloudflare (2026-12-21), so
/// it shows what Cloudflare adds but not the address GitHub sees.
const ECHO_URL: &str = "https://httpbin.org/anything";
/// An address host that is not on Cloudflare (AWS) and answers over IPv4
/// only, as github.com does: the address a request to GitHub leaves from.
/// Overridable by `ADDRESS_URL`.
const ADDRESS_URL: &str = "https://checkip.amazonaws.com/";

#[wasm_bindgen]
extern "C" {
    /// Secret management's default entrypoint, seen over RPC
    /// (`secrets/service/src/glue_probe.rs`).
    #[wasm_bindgen(extends = js_sys::Object)]
    type Secrets;

    #[wasm_bindgen(method, catch)]
    fn probe_token(this: &Secrets) -> Result<js_sys::Promise, JsValue>;
}

/// What a GET answered: status, headers and body.
struct Got {
    status: u16,
    headers: Headers,
    body: String,
}

fn var(env: &Env, name: &str, default: &str) -> String {
    env.var(name)
        .map(|v| v.to_string())
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string())
}

#[expect(
    clippy::disallowed_methods,
    reason = "the probe's reads: the trace page, the echo host and GitHub"
)]
async fn get(url: &str, headers: &[(&'static str, String)]) -> Result<Got, String> {
    let fail = |e: worker::Error| format!("{url}: {e}");
    let h = Headers::new();
    for (k, v) in headers {
        h.set(k, v).map_err(fail)?;
    }
    let mut init = RequestInit::new();
    init.with_headers(h);
    let req = Request::new_with_init(url, &init).map_err(fail)?;
    let mut res = Fetch::Request(req).send().await.map_err(fail)?;
    let status = res.status_code();
    let headers = res.headers().clone();
    let body = res.text().await.unwrap_or_default();
    Ok(Got {
        status,
        headers,
        body,
    })
}

fn header(h: &Headers, name: &str) -> Option<String> {
    h.get(name).ok().flatten()
}

/// The address the echo host saw, its `server` header, and the headers it
/// received.
async fn echo(env: &Env) -> (Option<String>, Option<String>, BTreeMap<String, String>) {
    match get(&var(env, "ECHO_URL", ECHO_URL), &echo_headers()).await {
        Ok(g) => {
            let (origin, headers) = parse_echo(&g.body);
            (origin, header(&g.headers, "server"), headers)
        }
        Err(_) => (None, None, BTreeMap::new()),
    }
}

/// The outgoing address the address host saw.
async fn address(env: &Env) -> Option<String> {
    let g = get(
        &var(env, "ADDRESS_URL", ADDRESS_URL),
        &[("User-Agent", USER_AGENT.into())],
    )
    .await
    .ok()?;
    crate::parse_address(&g.body)
}

/// A read-only token from secret management, or why not.
async fn token(env: &Env) -> Result<Token, String> {
    let binding = env
        .service("SECRETS")
        .map_err(|_| "no SECRETS binding".to_string())?;
    let secrets: Secrets = binding.into_rpc();
    let answer = match secrets.probe_token() {
        Ok(p) => JsFuture::from(p).await,
        Err(e) => Err(e),
    }
    .map_err(|e| format!("secret management failed: {e:?}"))?;
    let v: serde_json::Value =
        serde_json::from_str(&answer.as_string().unwrap_or_default()).unwrap_or_default();
    if let Some(why) = v["refuse"].as_str() {
        return Err(format!("no token: {why}"));
    }
    Token::new(v["token"].as_str().unwrap_or_default())
        .ok_or_else(|| "no token: secret management answered none".to_string())
}

fn git_answer(g: &Got) -> Answer {
    Answer {
        status: g.status,
        request_id: header(&g.headers, "x-github-request-id").is_some(),
        retry_after: header(&g.headers, "retry-after"),
        server: header(&g.headers, "server"),
        cf_ray: header(&g.headers, "cf-ray"),
        content_type: header(&g.headers, "content-type"),
        body: body_prefix(&g.body),
    }
}

/// One run. Never fails: what went wrong is in the row's `error`.
pub async fn run(env: &Env, trigger: Trigger, keep_headers: bool) -> Row {
    let mut row = Row {
        at_ms: Date::now().as_millis(),
        trigger: Some(trigger),
        ..Row::default()
    };
    if let Ok(g) = get(
        &var(env, "TRACE_URL", TRACE_URL),
        &[("User-Agent", USER_AGENT.into())],
    )
    .await
    {
        (row.colo, row.trace_ip) = parse_trace(&g.body);
    }
    let (_, server, headers) = echo(env).await;
    row.address_before = address(env).await;
    row.echo_server = server;
    if keep_headers && !headers.is_empty() {
        row.echo_headers = Some(headers);
    }
    let token = match token(env).await {
        Ok(t) => t,
        Err(why) => {
            row.error = Some(why);
            return row;
        }
    };
    match get(GIT_URL, &git_headers(&token)).await {
        Ok(g) => row.git = Some(git_answer(&g)),
        Err(e) => row.error = Some(e),
    }
    row.address_after = address(env).await;
    if row.git.as_ref().is_some_and(is_limit) {
        row.api = get(RATE_LIMIT_URL, &api_headers(&token))
            .await
            .ok()
            .map(|g| ApiAnswer {
                status: g.status,
                request_id: header(&g.headers, "x-github-request-id").is_some(),
                remaining: header(&g.headers, "x-ratelimit-remaining"),
            });
    }
    row
}
