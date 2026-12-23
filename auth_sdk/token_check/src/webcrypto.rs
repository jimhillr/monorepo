//! RS256 signature checks with the Workers runtime's WebCrypto, and the
//! tenant's signing keys, fetched from its JWKS and kept for ten minutes
//! per isolate. No RSA crate: WebCrypto does the maths, so the Worker
//! carries none of `rsa`'s advisories (RUSTSEC-2023-0071).

use std::cell::RefCell;

use js_sys::{Array, Object, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{CryptoKey, SubtleCrypto, WorkerGlobalScope};

use crate::sign_in::RecentSignIn;
use crate::token::{self, Jwk, Policy, Rejection, User, Verified};

/// How long a fetched JWKS is reused before it is fetched again.
const JWKS_TTL_MS: u64 = 10 * 60 * 1000;

thread_local! {
    /// The last JWKS document and when it was fetched (ms since the epoch).
    static JWKS: RefCell<Option<(String, u64)>> = const { RefCell::new(None) };
}

fn now_ms() -> u64 {
    worker::Date::now().as_millis()
}

#[expect(
    clippy::disallowed_methods,
    reason = "fetches the tenant's signing keys from the policy's JWKS URL"
)]
async fn fetch_jwks(policy: &Policy) -> Result<String, Rejection> {
    let mut response = worker::Fetch::Url(
        policy
            .jwks_url()
            .parse()
            .map_err(|_| Rejection::KeysUnavailable)?,
    )
    .send()
    .await
    .map_err(|_| Rejection::KeysUnavailable)?;
    if response.status_code() != 200 {
        return Err(Rejection::KeysUnavailable);
    }
    response
        .text()
        .await
        .map_err(|_| Rejection::KeysUnavailable)
}

/// The tenant key `kid`: from the cached JWKS while it is fresh, and
/// fetched again when it is stale or doesn't have that key (Auth0 rotated).
pub async fn key(policy: &Policy, kid: &str) -> Result<Jwk, Rejection> {
    let cached = JWKS.with(|c| c.borrow().clone());
    if let Some((jwks, at)) = cached
        && now_ms().saturating_sub(at) < JWKS_TTL_MS
        && let Ok(key) = token::find_key(&jwks, kid)
    {
        return Ok(key);
    }
    let jwks = fetch_jwks(policy).await?;
    let key = token::find_key(&jwks, kid);
    JWKS.with(|c| *c.borrow_mut() = Some((jwks, now_ms())));
    key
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
fn object(pairs: &[(&str, JsValue)]) -> Option<Object> {
    let object = Object::new();
    for (key, value) in pairs {
        Reflect::set(&object, &JsValue::from_str(key), value).ok()?;
    }
    Some(object)
}

fn algorithm() -> Option<Object> {
    object(&[
        ("name", "RSASSA-PKCS1-v1_5".into()),
        ("hash", "SHA-256".into()),
    ])
}

async fn import(subtle: &SubtleCrypto, key: &Jwk) -> Option<CryptoKey> {
    let jwk = object(&[
        ("kty", "RSA".into()),
        ("n", key.n.as_str().into()),
        ("e", key.e.as_str().into()),
        ("alg", "RS256".into()),
        ("ext", true.into()),
    ])?;
    let usages = Array::of1(&"verify".into());
    let promise = subtle
        .import_key_with_object("jwk", &jwk, &algorithm()?, false, &usages)
        .ok()?;
    JsFuture::from(promise).await.ok()?.dyn_into().ok()
}

/// Whether `signature` is `key`'s RS256 signature over `data`. Any failure
/// (a key WebCrypto won't import, a runtime error) counts as a bad
/// signature, so it can only ever refuse.
pub async fn verify_rs256(key: &Jwk, data: &[u8], signature: &[u8]) -> bool {
    let Some(subtle) = subtle() else {
        return false;
    };
    let (Some(crypto_key), Some(algorithm)) = (import(&subtle, key).await, algorithm()) else {
        return false;
    };
    let signature = Uint8Array::from(signature);
    let data = Uint8Array::from(data);
    let Ok(promise) = subtle.verify_with_object_and_buffer_source_and_buffer_source(
        &algorithm,
        &crypto_key,
        &signature,
        &data,
    ) else {
        return false;
    };
    matches!(JsFuture::from(promise).await, Ok(value) if value.as_bool() == Some(true))
}

/// Checks the `Authorization` header of a request under `policy`: a bearer
/// RS256 token, its signature against the tenant's published key, then the
/// claims at the Worker's clock.
///
/// # Errors
///
/// The first rule the token breaks, as a [`Rejection`] to answer with.
pub async fn check(policy: &Policy, authorization: Option<&str>) -> Result<User, Rejection> {
    let token = token::bearer(authorization)?;
    signed(policy, token).await?.check(policy, now_ms() / 1000)
}

/// Checks that `id_token` shows a recent sign-in by `who` (decision 0008):
/// its signature against the keys of `policy`'s tenant, then the rules of
/// [`RecentSignIn`]. Answers when they signed in, in seconds.
///
/// # Errors
///
/// The first rule the token breaks, as a [`Rejection`] to answer with.
pub async fn check_sign_in(
    policy: &Policy,
    id_token: &str,
    who: &RecentSignIn<'_>,
) -> Result<u64, Rejection> {
    signed(policy, id_token)
        .await?
        .signed_in_recently(who, now_ms() / 1000)
}

/// `token` once its signature checks out against the tenant's keys.
async fn signed(policy: &Policy, token: &str) -> Result<Verified, Rejection> {
    let unverified = token::parse(token)?;
    let key = key(policy, &unverified.kid).await?;
    let ok = verify_rs256(
        &key,
        unverified.signing_input.as_bytes(),
        &unverified.signature,
    )
    .await;
    unverified.verified(ok)
}
