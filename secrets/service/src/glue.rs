//! The workers-rs glue, built only for wasm. The decisions live in
//! `policy` and `github`, which `cargo test` checks natively.

use crate::github::{self, Minted};
use crate::policy::{self, Budget, MintRequest, Verdict};
use serde::Deserialize;
#[expect(
    clippy::disallowed_types,
    reason = "this module calls the forges and vendors; each call site has its own expect"
)]
use worker::Fetch;
use worker::js_sys::{self, Array, Function, Object, Promise, Reflect, Uint8Array};
use worker::wasm_bindgen::{JsCast, JsValue};
use worker::wasm_bindgen_futures::JsFuture;
use worker::{
    Context, Date, DurableObject, Env, Headers, Method, Request, RequestInit, Response, Result,
    State, console_log, durable_object, event,
};

/// Overridable by the `GITHUB_API` var, for a local test against a fake.
const API: &str = "https://api.github.com";
const UA: &str = "jimhillr-secrets";
/// Overridable by the `GITLAB_API` var, like `GITHUB_API`.
const GITLAB_API: &str = "https://gitlab.com/api/v4";
/// Marks a mint error that was a rate limit, so the caller stops github.com.
pub(crate) const RATE_LIMITED: &str = "rate limited";

pub(crate) fn now_secs() -> u64 {
    Date::now().as_millis() / 1000
}

pub(crate) fn json_err(status: u16, msg: &str) -> Result<Response> {
    Ok(Response::from_json(&serde_json::json!({ "error": msg }))?.with_status(status))
}

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let path = req.path();
    let now = now_secs();
    match (req.method(), path.as_str()) {
        (Method::Get, "/health") => Response::ok("ok"),
        (Method::Get, "/version.json") => {
            let body = crate::version_json(|n| env.var(n).ok().map(|v| v.to_string()));
            let mut r = Response::ok(body)?;
            r.headers_mut().set("Content-Type", "application/json")?;
            Ok(r)
        }
        (Method::Post, "/device/start") => crate::glue_sessions::handle_start(req, &env).await,
        (Method::Post, "/device/poll") => crate::glue_sessions::handle_poll(req, &env).await,
        (Method::Post, "/device/refresh") => crate::glue_sessions::handle_refresh(req, &env).await,
        (Method::Get, "/admin/approve") => {
            crate::glue_sessions::handle_approve_get(req, &env, now).await
        }
        (Method::Post, "/admin/approve") => {
            crate::glue_sessions::handle_approve_post(req, &env, now).await
        }
        (Method::Get, "/admin/sessions") => {
            crate::glue_sessions::handle_sessions_get(req, &env, now).await
        }
        (Method::Post, "/admin/sessions/revoke") => {
            crate::glue_sessions::handle_revoke_post(req, &env, now).await
        }
        (Method::Post, "/mint") | (Method::Post, "/stop") => {
            let Some(caller) = authorize_agent(&req, &env).await? else {
                return json_err(401, "agent key or session token missing or invalid");
            };
            console_log!("{path} authorized for {caller}");
            let body: serde_json::Value = req.json().await.unwrap_or_default();
            if path == "/mint" {
                mint(body, &env).await
            } else {
                stop(body, &env).await
            }
        }
        (Method::Get, "/gate") => {
            let Some(caller) = authorize_agent(&req, &env).await? else {
                return json_err(401, "agent key or session token missing or invalid");
            };
            console_log!("{path} authorized for {caller}");
            crate::glue_gate::handle(req, &env).await
        }
        (Method::Get | Method::Post, "/probe") => {
            let Some(caller) = authorize_agent(&req, &env).await? else {
                return json_err(401, "agent key or session token missing or invalid");
            };
            console_log!("{path} authorized for {caller}");
            crate::glue_probe::handle(req, &env).await
        }
        (_, p) if p == "/runs" || p.starts_with("/runs/") => {
            let Some(caller) = authorize_agent(&req, &env).await? else {
                return json_err(401, "agent key or session token missing or invalid");
            };
            console_log!("{path} authorized for {caller}");
            crate::glue_runs::handle(req, &env).await
        }
        (_, p) if crate::lfs_relay::below(p).is_some() => {
            let Some(caller) = authorize_agent(&req, &env).await? else {
                return json_err(401, "agent key or session token missing or invalid");
            };
            console_log!("lfs relay authorized for {caller}");
            let rest = crate::lfs_relay::below(p).unwrap_or_default();
            crate::glue_lfs::handle(req, &env, rest).await
        }
        (_, p) if p == "/changes" || p.starts_with("/changes/") => {
            let Some(caller) = authorize_agent(&req, &env).await? else {
                return json_err(401, "agent key or session token missing or invalid");
            };
            console_log!("{path} authorized for {caller}");
            crate::glue_relay::handle_changes(req, &env).await
        }
        (m, p) if p.starts_with("/git/") => {
            let query = req.url()?.query().map(str::to_string);
            let copy = crate::gitlab_copy::route(m.as_ref(), p, query.as_deref());
            let to_copy = copy.is_some();
            let Some(route) =
                copy.or_else(|| crate::git_relay::route(m.as_ref(), p, query.as_deref()))
            else {
                return json_err(
                    404,
                    "not a relay route: fetch from /git/monorepo.git, push claude/* branches to /git/push/<branch>.git",
                );
            };
            let Some(caller) = authorize_agent(&req, &env).await? else {
                return json_err(401, "agent key or session token missing or invalid");
            };
            console_log!("git relay authorized for {caller}");
            if to_copy {
                return crate::glue_gitlab_copy::handle(req, &env, route).await;
            }
            crate::glue_relay::handle_git(req, &env, route).await
        }
        _ => json_err(404, "not found"),
    }
}

/// A token for one forge, for the relay. It never leaves the Worker.
pub(crate) async fn forge_token(
    env: &Env,
    forge: crate::routing::Forge,
) -> std::result::Result<String, String> {
    match forge {
        crate::routing::Forge::GitHub => {
            mint_github(env, GithubToken::Relay, github::RELAY_MARGIN_SECS)
                .await
                .map(|m| m.token)
        }
        crate::routing::Forge::GitLab => gitlab_token(env).await.map(|m| m.token),
    }
}

/// Authorize `/mint` or `/stop` via static `AGENT_KEY` (network secret or Bearer)
/// or an approved 24-hour session Bearer token.
async fn authorize_agent(req: &Request, env: &Env) -> Result<Option<String>> {
    let expected = env
        .secret("AGENT_KEY")
        .map(|s| s.to_string())
        .unwrap_or_default();
    let auth = req.headers().get("Authorization")?;
    let key_header = req.headers().get(policy::KEY_HEADER)?;
    let given = policy::presented_key(key_header.as_deref(), auth.as_deref());
    if given.is_some_and(|k| policy::key_matches(k, &expected)) {
        return Ok(Some("agent-key".to_string()));
    }
    if let Some(bearer) = policy::bearer(auth.as_deref())
        && let Some(session_id) = crate::glue_sessions::verify_session_bearer(bearer, env).await
    {
        return Ok(Some(format!("session:{session_id}")));
    }
    Ok(None)
}

/// Ask the host's `Budget` object, then mint.
async fn mint(body: serde_json::Value, env: &Env) -> Result<Response> {
    let Ok(want) = serde_json::from_value::<MintRequest>(body.clone()) else {
        return json_err(
            400,
            "body must be {\"host\": \"github.com\" or \"gitlab.com\"}",
        );
    };
    let verdict = budget_call(env, &want.host, "decide", body).await?;
    if let Some(why) = verdict.get("refuse").and_then(|v| v.as_str()) {
        console_log!("refused {} for {}: {why}", want.identity, want.host);
        return json_err(429, why);
    }
    let minted = if want.host == policy::GITLAB {
        gitlab_token(env).await
    } else {
        mint_github(env, GithubToken::Session, github::SESSION_MARGIN_SECS).await
    };
    match minted {
        Ok(m) => {
            console_log!(
                "minted {} for {}, expires {}",
                want.identity,
                want.host,
                m.expires_at
            );
            Response::from_json(&m)
        }
        Err(e) => {
            console_log!("mint failed for {}: {e}", want.host);
            json_err(502, &e)
        }
    }
}

#[derive(Deserialize)]
struct StopRequest {
    host: String,
    #[serde(default)]
    reason: String,
}

async fn stop(body: serde_json::Value, env: &Env) -> Result<Response> {
    let Ok(s) = serde_json::from_value::<StopRequest>(body.clone()) else {
        return json_err(400, "body must be {\"host\", \"reason\"}");
    };
    console_log!("stop for {}: {}", s.host, s.reason);
    let b = budget_call(env, &s.host, "stop", body).await?;
    Response::from_json(&b)
}

#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the budget Durable Object (no network)"
)]
pub(crate) async fn budget_call(
    env: &Env,
    host: &str,
    op: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value> {
    let stub = env
        .durable_object("BUDGET")?
        .id_from_name(host)?
        .get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(body.to_string().into()));
    let req = Request::new_with_init(&format!("https://budget/{op}"), &init)?;
    stub.fetch_with_request(req).await?.json().await
}

// The installation id and the last installation token of each kind, kept
// in this isolate only (never in storage or a log). GitHub asks Apps to
// cache tokens: before this, every relayed git request and every `/changes`
// call spent two App API calls minting a fresh one.
thread_local! {
    static INSTALLATION: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
    static RELAY_TOKEN: std::cell::RefCell<Option<(u64, Minted)>> = const { std::cell::RefCell::new(None) };
    static SESSION_TOKEN: std::cell::RefCell<Option<(u64, Minted)>> = const { std::cell::RefCell::new(None) };
}

/// Which GitHub token: the relay's write token, which never leaves this
/// Worker, or the read-only one `/mint` hands sessions.
#[derive(Clone, Copy)]
enum GithubToken {
    Relay,
    Session,
}

impl GithubToken {
    fn cache(self) -> &'static std::thread::LocalKey<std::cell::RefCell<Option<(u64, Minted)>>> {
        match self {
            GithubToken::Relay => &RELAY_TOKEN,
            GithubToken::Session => &SESSION_TOKEN,
        }
    }

    fn request(self) -> serde_json::Value {
        match self {
            GithubToken::Relay => github::relay_token_request(),
            GithubToken::Session => github::session_token_request(),
        }
    }
}

/// The cached token of `kind` while more than `margin` seconds are left,
/// else a new one. A rate-limit answer while minting stops github.com like
/// any other.
async fn mint_github(
    env: &Env,
    kind: GithubToken,
    margin: u64,
) -> std::result::Result<Minted, String> {
    let now = now_secs();
    let cached = kind.cache().with_borrow(|t| {
        t.as_ref()
            .filter(|(exp, _)| github::reusable(*exp, now, margin))
            .map(|(_, m)| m.clone())
    });
    if let Some(m) = cached {
        return Ok(m);
    }
    match mint_github_with(env, &kind.request()).await {
        Ok(m) => {
            if let Some(exp) = github::expires_secs(&m.expires_at) {
                kind.cache().set(Some((exp, m.clone())));
            }
            Ok(m)
        }
        Err(e) => {
            // A reinstalled App has a new installation id.
            INSTALLATION.set(None);
            if e.contains(RATE_LIMITED) {
                let body = serde_json::json!({ "host": policy::GITHUB, "reason": "rate limit while minting" });
                if budget_call(env, policy::GITHUB, "stop", body)
                    .await
                    .is_err()
                {
                    console_log!("recording the github.com stop failed");
                }
            }
            Err(e)
        }
    }
}

/// Sign the App JWT, find the installation on jimhillr/monorepo (once per
/// isolate), and make a token limited to that repo and `body`'s
/// permissions: the relay's, a session's ([`github::session_token_request`])
/// or the git 429 probe's ([`github::probe_token_request`]).
pub(crate) async fn mint_github_with(
    env: &Env,
    body: &serde_json::Value,
) -> std::result::Result<Minted, String> {
    // The App ID isn't secret, but Jim sets it beside the key in the
    // dashboard, so no MR is needed between making the App and using it.
    let app_id = env
        .secret("GITHUB_APP_ID")
        .map(|v| v.to_string())
        .or_else(|_| env.var("GITHUB_APP_ID").map(|v| v.to_string()))
        .map_err(|_| "GITHUB_APP_ID not set".to_string())?;
    let pem = env
        .secret("GITHUB_APP_KEY")
        .map(|s| s.to_string())
        .map_err(|_| "GITHUB_APP_KEY not set".to_string())?;
    app_token(env, &app_id, &pem, &INSTALLATION, body).await
}

/// A token of the App `app_id` with key `pem`, limited to `body`.
/// `installation` keeps that App's installation id, so two Apps never use
/// each other's.
pub(crate) async fn app_token(
    env: &Env,
    app_id: &str,
    pem: &str,
    installation: &'static std::thread::LocalKey<std::cell::Cell<Option<u64>>>,
    body: &serde_json::Value,
) -> std::result::Result<Minted, String> {
    let der = github::pkcs8_der(pem)?;
    let input = github::jwt_signing_input(app_id, now_secs());
    let sig = sign_rs256(&der, input.as_bytes())
        .await
        .map_err(|_| "signing the App JWT failed".to_string())?;
    let jwt = github::jwt(&input, &sig);
    let path = format!("/repos/{}/{}/installation", github::OWNER, github::REPO);
    let api = env
        .var("GITHUB_API")
        .map(|v| v.to_string())
        .unwrap_or_else(|_| API.to_string());
    let id = match installation.get() {
        Some(id) => id,
        None => {
            let inst: serde_json::Value = call(&api, Method::Get, &path, &jwt, None).await?;
            let id = inst["id"].as_u64().ok_or("no installation on the repo")?;
            installation.set(Some(id));
            id
        }
    };
    let path = format!("/app/installations/{id}/access_tokens");
    let m: serde_json::Value = call(&api, Method::Post, &path, &jwt, Some(body)).await?;
    serde_json::from_value(m).map_err(|_| "unexpected token response".to_string())
}

/// The jimhillr-agt GitLab service account token, held as the Worker secret
/// `GITLAB_AGT_TOKEN`. GitLab can't mint short-lived tokens for it, so the
/// secret management hands out the one token and checks with GitLab that it is still
/// active, returning its expiry. A session then holds it only in its token
/// cache, never in an environment variable.
async fn gitlab_token(env: &Env) -> std::result::Result<Minted, String> {
    let token = env
        .secret("GITLAB_AGT_TOKEN")
        .map(|s| s.to_string())
        .map_err(|_| "GITLAB_AGT_TOKEN not set".to_string())?;
    let api = env
        .var("GITLAB_API")
        .map(|v| v.to_string())
        .unwrap_or_else(|_| GITLAB_API.to_string());
    let (status, v, why_token) = gitlab_get(&api, "/personal_access_tokens/self", &token).await?;
    if status == 200 {
        if v["active"] != serde_json::Value::Bool(true) {
            return Err("GITLAB_AGT_TOKEN is not active".to_string());
        }
        let expires_at = v["expires_at"].as_str().unwrap_or_default().to_string();
        return Ok(Minted { token, expires_at });
    }
    // Some token types (a service account's, a project access token) may not
    // read /personal_access_tokens/self and get 403 there. Then the token is
    // live if it can read the monorepo project itself.
    let path = format!("/projects/{}", github::GITLAB_PROJECT);
    let (project, _, why_project) = gitlab_get(&api, &path, &token).await?;
    if project == 200 {
        return Ok(Minted {
            token,
            expires_at: String::new(),
        });
    }
    Err(format!(
        "GITLAB_AGT_TOKEN is not usable (token record: {why_token}; project: {why_project})"
    ))
}

/// GET from the GitLab API with `PRIVATE-TOKEN`. Errors carry no token.
#[expect(
    clippy::disallowed_methods,
    reason = "calls the GitLab API with the token it checks"
)]
async fn gitlab_get(
    api: &str,
    path: &str,
    token: &str,
) -> std::result::Result<(u16, serde_json::Value, String), String> {
    let run = async {
        let h = Headers::new();
        h.set("PRIVATE-TOKEN", token)?;
        h.set("User-Agent", UA)?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get).with_headers(h);
        let req = Request::new_with_init(&format!("{api}{path}"), &init)?;
        let mut r = Fetch::Request(req).send().await?;
        let status = r.status_code();
        let server = r.headers().get("server")?.unwrap_or_default();
        let text = r.text().await.unwrap_or_default();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        let why = crate::policy::gitlab_why(status, &server, &text);
        Ok::<_, worker::Error>((status, v, why))
    };
    run.await.map_err(|e| format!("gitlab: {e}"))
}

/// RS256 with the runtime's WebCrypto (`crypto.subtle`): import the PKCS#8
/// key, not extractable, and sign. Errors carry no key material.
#[expect(
    clippy::disallowed_methods,
    reason = "signs with WebCrypto, looked up on the global crypto.subtle"
)]
async fn sign_rs256(pkcs8: &[u8], data: &[u8]) -> std::result::Result<Vec<u8>, JsValue> {
    let crypto = Reflect::get(&js_sys::global(), &"crypto".into())?;
    let subtle = Reflect::get(&crypto, &"subtle".into())?;
    let algo = Object::new();
    Reflect::set(&algo, &"name".into(), &"RSASSA-PKCS1-v1_5".into())?;
    Reflect::set(&algo, &"hash".into(), &"SHA-256".into())?;
    let usages = Array::of1(&"sign".into());
    let import: Function = Reflect::get(&subtle, &"importKey".into())?.dyn_into()?;
    let args = Array::of5(
        &"pkcs8".into(),
        &Uint8Array::from(pkcs8).into(),
        &algo,
        &JsValue::FALSE,
        &usages,
    );
    let key = JsFuture::from(Promise::from(import.apply(&subtle, &args)?)).await?;
    let sign: Function = Reflect::get(&subtle, &"sign".into())?.dyn_into()?;
    let args = Array::of3(&algo, &key, &Uint8Array::from(data).into());
    let sig = JsFuture::from(Promise::from(sign.apply(&subtle, &args)?)).await?;
    Ok(Uint8Array::new(&sig).to_vec())
}

#[expect(
    clippy::disallowed_methods,
    reason = "calls the GitHub API with the App's JWT or installation token"
)]
async fn call(
    api: &str,
    method: Method,
    path: &str,
    jwt: &str,
    body: Option<&serde_json::Value>,
) -> std::result::Result<serde_json::Value, String> {
    let run = async {
        let h = Headers::new();
        h.set("Authorization", &format!("Bearer {jwt}"))?;
        h.set("Accept", "application/vnd.github+json")?;
        h.set("X-GitHub-Api-Version", "2022-11-28")?;
        h.set("User-Agent", UA)?;
        let mut init = RequestInit::new();
        if let Some(b) = body {
            h.set("Content-Type", "application/json")?;
            init.with_body(Some(b.to_string().into()));
        }
        init.with_method(method).with_headers(h);
        let req = Request::new_with_init(&format!("{api}{path}"), &init)?;
        let mut r = Fetch::Request(req).send().await?;
        let status = r.status_code();
        let remaining = r.headers().get("x-ratelimit-remaining")?;
        let text = r.text().await.unwrap_or_default();
        Ok::<_, worker::Error>((status, remaining, text))
    };
    let (status, remaining, text) = run.await.map_err(|e| format!("{path}: {e}"))?;
    if crate::changes::is_rate_limit(status, remaining.as_deref(), &text) {
        console_log!("{path}: GitHub answered {status}, {RATE_LIMITED}");
        return Err(format!("{path}: GitHub answered {status}, {RATE_LIMITED}"));
    }
    if (200..300).contains(&status) {
        Ok(serde_json::from_str(&text).unwrap_or_default())
    } else {
        Err(format!("{path}: GitHub answered {status}"))
    }
}

/// One object per host: the hourly mint count and any stop.
#[durable_object(fetch)]
pub struct BudgetObject {
    state: State,
    env: Env,
}

impl DurableObject for BudgetObject {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let storage = self.state.storage();
        let path = req.path();
        let body: serde_json::Value = req.json().await.unwrap_or_default();
        let now = now_secs();
        if path.starts_with("/sessions/") {
            return crate::glue_sessions::handle_do_request(&storage, &path, body, now).await;
        }
        if let Some(op) = path.strip_prefix("/route/") {
            return route_op(&storage, op, &body).await;
        }
        if let Some(op) = path.strip_prefix("/change/") {
            return crate::glue_feed::change_op(&storage, op, &body).await;
        }
        let b: Budget = storage.get("budget").await?.unwrap_or_default();
        if path == "/status" {
            return Response::from_json(&b);
        }
        if path == "/writes" {
            // The relay's write budget, kept apart from mints so a push
            // never eats a session's mint allowance.
            let max = self
                .env
                .var("RELAY_WRITES_PER_HOUR")
                .ok()
                .and_then(|v| v.to_string().parse().ok())
                .unwrap_or(150);
            let want = MintRequest {
                host: body["host"].as_str().unwrap_or_default().to_string(),
                identity: policy::AGENT.to_string(),
            };
            let (verdict, b) = policy::decide(&want, b, now, max);
            storage.put("budget", &b).await?;
            return Response::from_json(&match verdict {
                Verdict::Mint => serde_json::json!({ "ok": true }),
                Verdict::Refuse(why) => serde_json::json!({ "refuse": why }),
            });
        }
        if path == "/content" {
            // GitHub content the relay makes through the API (blobs, trees,
            // commits, ref moves): 300 an hour and, through the queue, one
            // write every 1.5 s across all pushes (forge decision 0019).
            let max = self
                .env
                .var("GITHUB_CONTENT_PER_HOUR")
                .ok()
                .and_then(|v| v.to_string().parse().ok())
                .unwrap_or(300);
            let n = u32::try_from(body["n"].as_u64().unwrap_or(1)).unwrap_or(u32::MAX);
            let (wait, queued) = match policy::queue(
                b.clone(),
                now,
                n,
                crate::github_push::PACE_MS,
                crate::github_push::MAX_QUEUE_WAIT_SECS,
            ) {
                Ok(q) => q,
                Err(why) => return Response::from_json(&serde_json::json!({ "refuse": why })),
            };
            let (verdict, mut b) = policy::spend(b, now, n, max);
            if verdict == Verdict::Mint {
                b.busy_until = queued.busy_until;
            }
            storage.put("budget", &b).await?;
            return Response::from_json(&match verdict {
                Verdict::Mint => serde_json::json!({ "ok": true, "wait": wait }),
                Verdict::Refuse(why) => serde_json::json!({ "refuse": why }),
            });
        }
        if path == "/stop" {
            let reason = body["reason"].as_str().unwrap_or("rate limit");
            let b = policy::stop(b, now, reason);
            storage.put("budget", &b).await?;
            return Response::from_json(&b);
        }
        if path == "/stop-for" {
            // Only the relay calls this (no route reaches it from outside):
            // a stop as long as the forge's Retry-After.
            let reason = body["reason"].as_str().unwrap_or("rate limit");
            let secs = body["secs"].as_u64().unwrap_or(policy::STOP_SECS);
            let b = policy::stop_for(b, now, reason, secs);
            storage.put("budget", &b).await?;
            return Response::from_json(&b);
        }
        let max = self
            .env
            .var("MINTS_PER_HOUR")
            .ok()
            .and_then(|v| v.to_string().parse().ok())
            .unwrap_or(30);
        let want: MintRequest = serde_json::from_value(body).unwrap_or(MintRequest {
            host: String::new(),
            identity: String::new(),
        });
        let (verdict, b) = policy::decide(&want, b, now, max);
        storage.put("budget", &b).await?;
        match verdict {
            Verdict::Mint => Response::from_json(&serde_json::json!({ "mint": true })),
            Verdict::Refuse(why) => Response::from_json(&serde_json::json!({ "refuse": why })),
        }
    }
}

/// The relay's branch-to-forge records, in the object named `routes`:
/// `get` reads one, `set` writes it only if absent and answers with the
/// forge that is recorded (one change, one forge; forge decision 0014).
async fn route_op(
    storage: &worker::Storage,
    op: &str,
    body: &serde_json::Value,
) -> Result<Response> {
    let branch = body["branch"].as_str().unwrap_or_default();
    if !crate::git_relay::branch_allowed(branch) {
        return json_err(400, "not a claude/* branch");
    }
    let key = format!("route:{branch}");
    let known: Option<String> = storage.get(&key).await?;
    let forge = match (op, known) {
        (_, Some(f)) => Some(f),
        ("set", None) => {
            let f = body["forge"].as_str().unwrap_or_default().to_string();
            if crate::routing::Forge::parse(&f).is_none() {
                return json_err(400, "unknown forge");
            }
            storage.put(&key, &f).await?;
            Some(f)
        }
        _ => None,
    };
    Response::from_json(&serde_json::json!({ "forge": forge }))
}
