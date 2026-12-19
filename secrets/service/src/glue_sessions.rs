//! Workers-rs glue for Cloudflare Access JWT verification and browser-approved
//! per-session tokens (24h access, 5-day rotating refresh cap). Built only for
//! wasm; all policy and state transitions live in `access`, `sessions`, and `ui`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
#[expect(
    clippy::disallowed_types,
    reason = "this module calls the forges and vendors; each call site has its own expect"
)]
use worker::Fetch;
use worker::js_sys::{self, Array, Function, JSON, Object, Promise, Reflect, Uint8Array};
use worker::wasm_bindgen::{JsCast, JsValue};
use worker::wasm_bindgen_futures::JsFuture;
use worker::{Env, Headers, Method, Request, RequestInit, Response, Result, Storage, console_log};

use crate::access::{self, AccessPolicy};
use crate::log_format;
use crate::sessions::{
    self, PENDING_TTL_SECS, PollOutcome, RefreshError, SessionStore, StartInput, TokenPair,
};
use crate::ui;

const SESSIONS_DO_NAME: &str = "__sessions__";
const SESSIONS_STORAGE_KEY: &str = "sessions";

fn json_err(status: u16, msg: &str) -> Result<Response> {
    Ok(Response::from_json(&serde_json::json!({ "error": msg }))?.with_status(status))
}

fn html_response(status: u16, body: String) -> Result<Response> {
    let mut r = Response::from_html(body)?.with_status(status);
    r.headers_mut().set("Cache-Control", "no-store")?;
    Ok(r)
}

#[expect(
    clippy::disallowed_methods,
    reason = "draws random bytes from WebCrypto getRandomValues"
)]
fn random_bytes(len: u32) -> std::result::Result<Vec<u8>, String> {
    let run = || -> std::result::Result<Vec<u8>, JsValue> {
        let crypto = Reflect::get(&js_sys::global(), &"crypto".into())?;
        let get_random: Function = Reflect::get(&crypto, &"getRandomValues".into())?.dyn_into()?;
        let buf = Uint8Array::new_with_length(len);
        let args = Array::of1(&buf.clone().into());
        let _ = get_random.apply(&crypto, &args)?;
        Ok(buf.to_vec())
    };
    run().map_err(|_| "WebCrypto getRandomValues failed".to_string())
}

fn random_token(byte_len: u32) -> std::result::Result<String, String> {
    Ok(URL_SAFE_NO_PAD.encode(random_bytes(byte_len)?))
}

#[expect(clippy::disallowed_methods, reason = "hashes with WebCrypto digest")]
async fn sha256_b64(input: &str) -> std::result::Result<String, String> {
    let run = async {
        let crypto = Reflect::get(&js_sys::global(), &"crypto".into())?;
        let subtle = Reflect::get(&crypto, &"subtle".into())?;
        let digest: Function = Reflect::get(&subtle, &"digest".into())?.dyn_into()?;
        let data = Uint8Array::from(input.as_bytes());
        let args = Array::of2(&"SHA-256".into(), &data.into());
        let out = JsFuture::from(Promise::from(digest.apply(&subtle, &args)?)).await?;
        Ok::<_, JsValue>(URL_SAFE_NO_PAD.encode(Uint8Array::new(&out).to_vec()))
    };
    run.await
        .map_err(|_| "WebCrypto SHA-256 digest failed".to_string())
}

async fn mint_token_pair() -> std::result::Result<TokenPair, String> {
    let access_token = random_token(32)?;
    let refresh_token = random_token(32)?;
    let access_hash = sha256_b64(&access_token).await?;
    let refresh_hash = sha256_b64(&refresh_token).await?;
    Ok(TokenPair {
        access_token,
        access_hash,
        refresh_token,
        refresh_hash,
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "verifies a signature with WebCrypto"
)]
async fn verify_rs256_jwk(
    jwk: &serde_json::Value,
    signing_input: &str,
    signature: &[u8],
) -> std::result::Result<bool, String> {
    let run = async {
        let crypto = Reflect::get(&js_sys::global(), &"crypto".into())?;
        let subtle = Reflect::get(&crypto, &"subtle".into())?;
        let algo = Object::new();
        Reflect::set(&algo, &"name".into(), &"RSASSA-PKCS1-v1_5".into())?;
        Reflect::set(&algo, &"hash".into(), &"SHA-256".into())?;
        let usages = Array::of1(&"verify".into());
        let jwk_js = JSON::parse(&jwk.to_string())?;
        let import: Function = Reflect::get(&subtle, &"importKey".into())?.dyn_into()?;
        let import_args = Array::of5(&"jwk".into(), &jwk_js, &algo, &JsValue::FALSE, &usages);
        let key = JsFuture::from(Promise::from(import.apply(&subtle, &import_args)?)).await?;
        let verify: Function = Reflect::get(&subtle, &"verify".into())?.dyn_into()?;
        let verify_args = Array::of4(
            &"RSASSA-PKCS1-v1_5".into(),
            &key,
            &Uint8Array::from(signature).into(),
            &Uint8Array::from(signing_input.as_bytes()).into(),
        );
        let ok = JsFuture::from(Promise::from(verify.apply(&subtle, &verify_args)?)).await?;
        Ok::<_, JsValue>(ok.as_bool().unwrap_or(false))
    };
    run.await
        .map_err(|_| "WebCrypto RS256 verification failed".to_string())
}

fn read_access_policy(env: &Env) -> std::result::Result<AccessPolicy, (u16, String)> {
    let team = env
        .var("ACCESS_TEAM")
        .ok()
        .map(|v| v.to_string())
        .unwrap_or_default();
    let aud = env
        .var("ACCESS_AUD")
        .ok()
        .map(|v| v.to_string())
        .unwrap_or_default();
    if team.trim().is_empty() || aud.trim().is_empty() {
        return Err((
            503,
            "Cloudflare Access is not configured (set ACCESS_TEAM and ACCESS_AUD)".to_string(),
        ));
    }
    let allowed_email = env
        .var("ACCESS_EMAIL")
        .ok()
        .map(|v| v.to_string())
        .filter(|e| !e.trim().is_empty());
    Ok(AccessPolicy {
        team,
        aud,
        allowed_email,
    })
}

async fn verify_access(
    req: &Request,
    env: &Env,
    now: u64,
) -> std::result::Result<String, (u16, String)> {
    let policy = read_access_policy(env)?;
    let assertion = req
        .headers()
        .get(access::ASSERTION_HEADER)
        .ok()
        .flatten()
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| (401, "missing Cloudflare Access JWT".to_string()))?;
    let parsed = access::parse_jwt(&assertion).map_err(|e| (401, e))?;
    let actor = access::validate_claims(&parsed.claims, &policy, now).map_err(|e| (401, e))?;
    let jwks = fetch_jwks(&access::certs_url(&policy.team))
        .await
        .map_err(|e| (502, e))?;
    let jwk = access::find_jwk(&jwks, &parsed.kid)
        .ok_or_else(|| (401, "Access JWT signing key not found".to_string()))?;
    let valid = verify_rs256_jwk(&jwk, &parsed.signing_input, &parsed.signature)
        .await
        .map_err(|e| (401, e))?;
    if !valid {
        return Err((401, "invalid Access JWT signature".to_string()));
    }
    Ok(actor)
}

fn verify_same_origin(req: &Request) -> std::result::Result<(), (u16, String)> {
    let expected = req
        .url()
        .map(|u| u.origin().ascii_serialization())
        .unwrap_or_else(|_| sessions::PUBLIC_ORIGIN.to_string());
    let site = req.headers().get("Sec-Fetch-Site").ok().flatten();
    let origin = req.headers().get("Origin").ok().flatten();
    access::check_same_origin(site.as_deref(), origin.as_deref(), &expected).map_err(|e| (403, e))
}

#[expect(
    clippy::disallowed_methods,
    reason = "fetches the team's Cloudflare Access signing keys"
)]
async fn fetch_jwks(url: &str) -> std::result::Result<serde_json::Value, String> {
    let run = async {
        let h = Headers::new();
        h.set("Accept", "application/json")?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get).with_headers(h);
        let req = Request::new_with_init(url, &init)?;
        let mut resp = Fetch::Request(req).send().await?;
        if !(200..300).contains(&resp.status_code()) {
            return Ok::<_, worker::Error>(None);
        }
        let v: serde_json::Value = resp.json().await.unwrap_or_default();
        Ok(Some(v))
    };
    run.await
        .map_err(|e| format!("fetching Access certs: {e}"))?
        .ok_or_else(|| "Cloudflare Access certs endpoint refused request".to_string())
}

#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the sessions Durable Object (no network)"
)]
async fn session_do_call(
    env: &Env,
    op: &str,
    body: serde_json::Value,
) -> Result<serde_json::Value> {
    let stub = env
        .durable_object("BUDGET")?
        .id_from_name(SESSIONS_DO_NAME)?
        .get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(body.to_string().into()));
    let req = Request::new_with_init(&format!("https://sessions/sessions/{op}"), &init)?;
    stub.fetch_with_request(req).await?.json().await
}

/// Verify a session bearer token for `/mint` or `/stop`. Returns `Some(session_id)`.
pub async fn verify_session_bearer(token: &str, env: &Env) -> Option<String> {
    let hash = sha256_b64(token).await.ok()?;
    let res = session_do_call(env, "verify", serde_json::json!({ "token_hash": hash }))
        .await
        .ok()?;
    res.get("session_id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

/// `POST /device/start`: create a pending device authorization.
pub async fn handle_start(mut req: Request, env: &Env) -> Result<Response> {
    let body: serde_json::Value = req.json().await.unwrap_or_default();
    let label = body["label"]
        .as_str()
        .unwrap_or("agent-session")
        .to_string();
    let Ok(id) = random_token(9) else {
        return json_err(500, "failed to generate session id");
    };
    let Ok(device_code) = random_token(32) else {
        return json_err(500, "failed to generate device code");
    };
    let Ok(code_bytes) = random_bytes(8) else {
        return json_err(500, "failed to generate user code");
    };
    let user_code = sessions::format_user_code(&code_bytes);
    let Ok(device_code_hash) = sha256_b64(&device_code).await else {
        return json_err(500, "failed to hash device code");
    };
    let res = session_do_call(
        env,
        "start",
        serde_json::json!({
            "id": id,
            "label": label,
            "device_code_hash": device_code_hash,
            "user_code": user_code,
        }),
    )
    .await?;
    if let Some(err) = res["error"].as_str() {
        return json_err(429, err);
    }
    let public_origin = env.var("PUBLIC_ORIGIN").ok().map(|v| v.to_string());
    let verification_url = sessions::approval_url(public_origin.as_deref(), &user_code);
    Response::from_json(&serde_json::json!({
        "session_id": id,
        "device_code": device_code,
        "user_code": user_code,
        "verification_url": verification_url,
        "expires_in": PENDING_TTL_SECS,
        "interval": 3,
    }))
}

/// `POST /device/poll`: claim an approved session once, or report pending.
pub async fn handle_poll(mut req: Request, env: &Env) -> Result<Response> {
    let body: serde_json::Value = req.json().await.unwrap_or_default();
    let Some(device_code) = body["device_code"].as_str().filter(|s| !s.is_empty()) else {
        return json_err(400, "body must include device_code");
    };
    let Ok(hash) = sha256_b64(device_code).await else {
        return json_err(500, "failed to hash device code");
    };
    let res = session_do_call(env, "poll", serde_json::json!({ "device_code_hash": hash })).await?;
    match res["status"].as_str() {
        Some("pending") => {
            Ok(Response::from_json(&serde_json::json!({ "status": "pending" }))?.with_status(202))
        }
        Some("approved") => Response::from_json(&res),
        _ => json_err(410, "device code expired or unknown"),
    }
}

/// `POST /device/refresh`: rotate refresh token and issue a fresh 24h access token.
pub async fn handle_refresh(mut req: Request, env: &Env) -> Result<Response> {
    let body: serde_json::Value = req.json().await.unwrap_or_default();
    let Some(refresh_token) = body["refresh_token"].as_str().filter(|s| !s.is_empty()) else {
        return json_err(400, "body must include refresh_token");
    };
    let Ok(refresh_hash) = sha256_b64(refresh_token).await else {
        return json_err(500, "failed to hash refresh token");
    };
    let Ok(next) = mint_token_pair().await else {
        return json_err(500, "failed to mint rotated tokens");
    };
    let res = session_do_call(
        env,
        "refresh",
        serde_json::json!({
            "refresh_hash": refresh_hash,
            "access_token": next.access_token,
            "access_hash": next.access_hash,
            "refresh_token": next.refresh_token,
            "refresh_hash_next": next.refresh_hash,
        }),
    )
    .await?;
    if let Some(err) = res["error"].as_str() {
        let code = if res["replayed"].as_bool() == Some(true) {
            console_log!("revoked session after refresh token replay");
            403
        } else {
            401
        };
        return json_err(code, err);
    }
    Response::from_json(&res)
}

/// `GET /admin/approve`: Cloudflare Access-protected approval page.
pub async fn handle_approve_get(req: Request, env: &Env, now: u64) -> Result<Response> {
    let approver = match verify_access(&req, env, now).await {
        Ok(a) => a,
        Err((status, msg)) => return json_err(status, &msg),
    };
    let code = req
        .url()
        .ok()
        .and_then(|u| u.query().and_then(|q| ui::form_field(q, "code")))
        .unwrap_or_default();
    let pending = if code.is_empty() {
        None
    } else {
        let res = session_do_call(env, "pending", serde_json::json!({ "code": code })).await?;
        res.get("id")
            .and_then(serde_json::Value::as_str)
            .map(|id| sessions::PendingView {
                id: id.to_string(),
                label: res["label"].as_str().unwrap_or_default().to_string(),
                user_code: res["user_code"].as_str().unwrap_or(&code).to_string(),
                expires_at: res["expires_at"].as_u64().unwrap_or(0),
            })
    };
    html_response(
        200,
        ui::render_approve_page(&code, &approver, pending.as_ref(), None),
    )
}

/// `POST /admin/approve`: Cloudflare Access-protected approval submission.
pub async fn handle_approve_post(mut req: Request, env: &Env, now: u64) -> Result<Response> {
    let approver = match verify_access(&req, env, now).await {
        Ok(a) => a,
        Err((status, msg)) => return json_err(status, &msg),
    };
    if let Err((status, msg)) = verify_same_origin(&req) {
        return json_err(status, &msg);
    }
    let text = req.text().await.unwrap_or_default();
    let code = ui::form_field(&text, "code")
        .or_else(|| {
            serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| v["code"].as_str().map(str::to_string))
        })
        .unwrap_or_default();
    let Ok(tokens) = mint_token_pair().await else {
        return json_err(500, "failed to generate session tokens");
    };
    let res = session_do_call(
        env,
        "approve",
        serde_json::json!({
            "code": code,
            "approver": approver,
            "access_token": tokens.access_token,
            "access_hash": tokens.access_hash,
            "refresh_token": tokens.refresh_token,
            "refresh_hash": tokens.refresh_hash,
        }),
    )
    .await?;
    if let Some(err) = res["error"].as_str() {
        return html_response(
            400,
            ui::render_approve_page(&code, &approver, None, Some(err)),
        );
    }
    let id = res["session_id"].as_str().unwrap_or_default();
    console_log!("{}", log_format::session_approved(id));
    let msg = format!("Approved session {id}. You can return to your terminal.");
    html_response(
        200,
        ui::render_approve_page("", &approver, None, Some(&msg)),
    )
}

/// `GET /admin/sessions`: Cloudflare Access-protected list of secret management sessions.
pub async fn handle_sessions_get(req: Request, env: &Env, now: u64) -> Result<Response> {
    let approver = match verify_access(&req, env, now).await {
        Ok(a) => a,
        Err((status, msg)) => return json_err(status, &msg),
    };
    let list = fetch_session_summaries(env).await?;
    html_response(200, ui::render_sessions_page(&approver, &list, None))
}

/// `POST /admin/sessions/revoke`: Cloudflare Access-protected revocation of one session.
pub async fn handle_revoke_post(mut req: Request, env: &Env, now: u64) -> Result<Response> {
    let approver = match verify_access(&req, env, now).await {
        Ok(a) => a,
        Err((status, msg)) => return json_err(status, &msg),
    };
    if let Err((status, msg)) = verify_same_origin(&req) {
        return json_err(status, &msg);
    }
    let text = req.text().await.unwrap_or_default();
    let id = ui::form_field(&text, "id")
        .or_else(|| {
            serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| v["id"].as_str().map(str::to_string))
        })
        .unwrap_or_default();
    let res = session_do_call(
        env,
        "revoke",
        serde_json::json!({ "id": id, "reason": format!("revoked by {approver}") }),
    )
    .await?;
    let ok = res["revoked"].as_bool() == Some(true);
    let msg = if ok {
        console_log!("{}", log_format::session_revoked(&id));
        format!("Revoked session {id}.")
    } else {
        format!("Session {id} not found.")
    };
    let list = fetch_session_summaries(env).await?;
    html_response(200, ui::render_sessions_page(&approver, &list, Some(&msg)))
}

async fn fetch_session_summaries(env: &Env) -> Result<Vec<sessions::SessionSummary>> {
    let res = session_do_call(env, "list", serde_json::json!({})).await?;
    let items = res["sessions"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|v| sessions::SessionSummary {
            id: v["id"].as_str().unwrap_or_default().to_string(),
            label: v["label"].as_str().unwrap_or_default().to_string(),
            status: v["status"].as_str().unwrap_or_default().to_string(),
            approved_by: v["approved_by"].as_str().map(str::to_string),
            created_at: v["created_at"].as_u64().unwrap_or(0),
            access_expires_at: v["access_expires_at"].as_u64(),
            hard_expires_at: v["hard_expires_at"].as_u64(),
            last_used_at: v["last_used_at"].as_u64(),
        })
        .collect();
    Ok(items)
}

/// Handle internal `/sessions/*` operations inside the Durable Object.
pub async fn handle_do_request(
    storage: &Storage,
    path: &str,
    body: serde_json::Value,
    now: u64,
) -> Result<Response> {
    let mut store: SessionStore = storage.get(SESSIONS_STORAGE_KEY).await?.unwrap_or_default();
    let mut dirty = true;
    let resp = match path {
        "/sessions/start" => do_start(&mut store, &body, now),
        "/sessions/pending" => {
            dirty = false;
            do_pending(&store, &body, now)
        }
        "/sessions/approve" => do_approve(&mut store, &body, now),
        "/sessions/poll" => do_poll(&mut store, &body, now),
        "/sessions/verify" => do_verify(&mut store, &body, now),
        "/sessions/refresh" => do_refresh(&mut store, &body, now),
        "/sessions/revoke" => do_revoke(&mut store, &body, now),
        "/sessions/list" => {
            dirty = false;
            serde_json::json!({ "sessions": sessions::list_sessions(&store, now) })
        }
        _ => {
            dirty = false;
            serde_json::json!({ "error": "unknown session op" })
        }
    };
    if dirty {
        storage.put(SESSIONS_STORAGE_KEY, &store).await?;
    }
    Response::from_json(&resp)
}

fn do_start(store: &mut SessionStore, body: &serde_json::Value, now: u64) -> serde_json::Value {
    let input = StartInput {
        id: body["id"].as_str().unwrap_or_default().to_string(),
        label: body["label"].as_str().unwrap_or_default().to_string(),
        device_code_hash: body["device_code_hash"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        user_code: body["user_code"].as_str().unwrap_or_default().to_string(),
    };
    match sessions::start_session(store, input, now) {
        Ok(expires_at) => serde_json::json!({ "expires_at": expires_at }),
        Err(e) => serde_json::json!({ "error": e }),
    }
}

fn do_pending(store: &SessionStore, body: &serde_json::Value, now: u64) -> serde_json::Value {
    let code = body["code"].as_str().unwrap_or_default();
    match sessions::find_pending(store, code, now) {
        Some(p) => serde_json::json!({
            "id": p.id,
            "label": p.label,
            "user_code": p.user_code,
            "expires_at": p.expires_at,
        }),
        None => serde_json::json!({}),
    }
}

fn do_approve(store: &mut SessionStore, body: &serde_json::Value, now: u64) -> serde_json::Value {
    let code = body["code"].as_str().unwrap_or_default();
    let approver = body["approver"].as_str().unwrap_or_default();
    let tokens = TokenPair {
        access_token: body["access_token"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        access_hash: body["access_hash"].as_str().unwrap_or_default().to_string(),
        refresh_token: body["refresh_token"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        refresh_hash: body["refresh_hash"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    };
    match sessions::approve_session(store, code, approver, tokens, now) {
        Ok(session_id) => serde_json::json!({ "session_id": session_id }),
        Err(e) => serde_json::json!({ "error": e }),
    }
}

fn do_poll(store: &mut SessionStore, body: &serde_json::Value, now: u64) -> serde_json::Value {
    let hash = body["device_code_hash"].as_str().unwrap_or_default();
    match sessions::poll_session(store, hash, now) {
        PollOutcome::Pending => serde_json::json!({ "status": "pending" }),
        PollOutcome::Approved(issued) => serde_json::json!({
            "status": "approved",
            "session_id": issued.session_id,
            "access_token": issued.access_token,
            "access_expires_at": issued.access_expires_at,
            "refresh_token": issued.refresh_token,
            "hard_expires_at": issued.hard_expires_at,
        }),
        PollOutcome::ExpiredOrUnknown => serde_json::json!({ "status": "expired" }),
    }
}

fn do_verify(store: &mut SessionStore, body: &serde_json::Value, now: u64) -> serde_json::Value {
    let hash = body["token_hash"].as_str().unwrap_or_default();
    match sessions::verify_access_token(store, hash, now) {
        Some(id) => serde_json::json!({ "session_id": id }),
        None => serde_json::json!({}),
    }
}

fn do_refresh(store: &mut SessionStore, body: &serde_json::Value, now: u64) -> serde_json::Value {
    let hash = body["refresh_hash"].as_str().unwrap_or_default();
    let next = TokenPair {
        access_token: body["access_token"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        access_hash: body["access_hash"].as_str().unwrap_or_default().to_string(),
        refresh_token: body["refresh_token"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        refresh_hash: body["refresh_hash_next"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    };
    match sessions::refresh_session(store, hash, next, now) {
        Ok(issued) => serde_json::json!({
            "session_id": issued.session_id,
            "access_token": issued.access_token,
            "access_expires_at": issued.access_expires_at,
            "refresh_token": issued.refresh_token,
            "hard_expires_at": issued.hard_expires_at,
        }),
        Err(RefreshError::Expired) => {
            serde_json::json!({ "error": "session reached its 5-day maximum lifetime; run chores creds login again" })
        }
        Err(RefreshError::Replayed(_)) => {
            serde_json::json!({ "error": "refresh token replay detected; session revoked", "replayed": true })
        }
        Err(RefreshError::Invalid) => {
            serde_json::json!({ "error": "invalid or revoked refresh token" })
        }
    }
}

fn do_revoke(store: &mut SessionStore, body: &serde_json::Value, now: u64) -> serde_json::Value {
    let id = body["id"].as_str().unwrap_or_default();
    let reason = body["reason"].as_str().unwrap_or("revoked");
    let revoked = sessions::revoke_session(store, id, reason, now);
    serde_json::json!({ "revoked": revoked })
}
