//! The RS256 half of the Access check, with the Workers runtime's
//! WebCrypto: the team's signing keys are fetched from its certs URL and
//! kept for ten minutes per isolate, so a page view with a cookie doesn't
//! fetch them every time. No RSA crate: WebCrypto does the maths.

use std::cell::RefCell;

use js_sys::{Array, Object, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{CryptoKey, SubtleCrypto, WorkerGlobalScope};

use crate::access::{self, AccessError, AccessPolicy};

/// How long fetched certs are reused before they are fetched again.
const CERTS_TTL_MS: u64 = 10 * 60 * 1000;

thread_local! {
    /// The last certs document and when it was fetched (ms since the epoch).
    static CERTS: RefCell<Option<(serde_json::Value, u64)>> = const { RefCell::new(None) };
}

fn now_ms() -> u64 {
    worker::Date::now().as_millis()
}

#[expect(
    clippy::disallowed_methods,
    reason = "fetches the team's Cloudflare Access signing keys"
)]
async fn fetch_certs(team: &str) -> Result<serde_json::Value, AccessError> {
    let url = access::certs_url(team)
        .parse()
        .map_err(|_| AccessError::bad_gateway("bad Access certs URL"))?;
    let mut response = worker::Fetch::Url(url)
        .send()
        .await
        .map_err(|e| AccessError::bad_gateway(format!("fetching Access certs: {e}")))?;
    if response.status_code() != 200 {
        return Err(AccessError::bad_gateway(
            "Cloudflare Access certs endpoint refused the request",
        ));
    }
    response
        .json()
        .await
        .map_err(|_| AccessError::bad_gateway("Access certs aren't JSON"))
}

/// The team's key `kid`: from the cached certs while they are fresh, and
/// fetched again when they are stale or lack that key (Access rotated).
async fn key(team: &str, kid: &str) -> Result<serde_json::Value, AccessError> {
    let cached = CERTS.with(|c| c.borrow().clone());
    if let Some((certs, at)) = cached
        && now_ms().saturating_sub(at) < CERTS_TTL_MS
        && let Some(key) = access::find_jwk(&certs, kid)
    {
        return Ok(key);
    }
    let certs = fetch_certs(team).await?;
    let key = access::find_jwk(&certs, kid);
    CERTS.with(|c| *c.borrow_mut() = Some((certs, now_ms())));
    key.ok_or_else(|| AccessError::unauthorized("Access JWT signing key not found"))
}

#[expect(
    clippy::disallowed_methods,
    reason = "reaches WebCrypto through the Worker global scope"
)]
fn subtle() -> Option<SubtleCrypto> {
    let scope: WorkerGlobalScope = js_sys::global().unchecked_into();
    scope.crypto().ok().map(|crypto| crypto.subtle())
}

#[expect(
    clippy::disallowed_methods,
    reason = "sets fields on an object it just made, for WebCrypto"
)]
fn algorithm() -> Option<Object> {
    let object = Object::new();
    Reflect::set(&object, &"name".into(), &"RSASSA-PKCS1-v1_5".into()).ok()?;
    Reflect::set(&object, &"hash".into(), &"SHA-256".into()).ok()?;
    Some(object)
}

async fn import(subtle: &SubtleCrypto, jwk: &serde_json::Value) -> Option<CryptoKey> {
    let jwk: Object = js_sys::JSON::parse(&jwk.to_string())
        .ok()?
        .dyn_into()
        .ok()?;
    let usages = Array::of1(&"verify".into());
    let promise = subtle
        .import_key_with_object("jwk", &jwk, &algorithm()?, false, &usages)
        .ok()?;
    JsFuture::from(promise).await.ok()?.dyn_into().ok()
}

/// Whether `signature` is `jwk`'s RS256 signature over `data`. Any failure
/// counts as a bad signature, so it can only ever refuse. Public so a Worker
/// can check another issuer's RS256 tokens (pane checks GitHub Actions
/// OIDC tokens) with the same code.
pub async fn verify_rs256(jwk: &serde_json::Value, data: &[u8], signature: &[u8]) -> bool {
    let Some(subtle) = subtle() else {
        return false;
    };
    let (Some(key), Some(algorithm)) = (import(&subtle, jwk).await, algorithm()) else {
        return false;
    };
    let Ok(promise) = subtle.verify_with_object_and_buffer_source_and_buffer_source(
        &algorithm,
        &key,
        &Uint8Array::from(signature),
        &Uint8Array::from(data),
    ) else {
        return false;
    };
    matches!(JsFuture::from(promise).await, Ok(value) if value == JsValue::TRUE)
}

/// Check an Access JWT (from [`access::ASSERTION_HEADER`] or the
/// [`access::COOKIE`] cookie) under `policy`, signature included, and
/// answer with who it belongs to.
///
/// # Errors
///
/// The [`AccessError`] to answer with: `401` for a missing or bad token,
/// `403` for an email `policy` doesn't allow, `502` when the team's keys
/// can't be fetched.
pub async fn verify(
    policy: &AccessPolicy,
    token: Option<&str>,
    now_secs: u64,
) -> Result<String, AccessError> {
    let (parsed, actor) = access::precheck_request(Ok(policy), token, now_secs)?;
    let jwk = key(&policy.team, &parsed.kid).await?;
    if !verify_rs256(&jwk, parsed.signing_input.as_bytes(), &parsed.signature).await {
        return Err(AccessError::unauthorized("invalid Access JWT signature"));
    }
    Ok(actor)
}
