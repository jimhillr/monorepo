//! RS256 signature checks with the Workers runtime's WebCrypto, and the
//! tenant's signing keys, fetched from its JWKS when [`crate::keys`] says
//! so. No RSA crate: WebCrypto does the maths, so the Worker carries none of
//! `rsa`'s advisories (RUSTSEC-2023-0071).

use std::cell::RefCell;

use js_sys::{Array, Object, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{CryptoKey, SubtleCrypto, WorkerGlobalScope};
use worker::AbortSignal;
#[expect(
    clippy::disallowed_types,
    reason = "fetches the tenant's signing keys from the policy's JWKS URL"
)]
use worker::Fetch;

use crate::keys::{FETCH_TIMEOUT_MS, KeyCache, Lookup};
use crate::sign_in::RecentSignIn;
use crate::token::{self, Jwk, Policy, Rejection, Unverified, User, Verified};

thread_local! {
    /// The keys this isolate holds.
    static KEYS: RefCell<KeyCache> = const { RefCell::new(KeyCache::new()) };
}

fn now_ms() -> u64 {
    worker::Date::now().as_millis()
}

/// The tenant's JWKS document, or `None` when it can't be had within
/// [`FETCH_TIMEOUT_MS`], which covers the body too.
async fn fetch_jwks(policy: &Policy) -> Option<String> {
    let deadline = AbortSignal::from(web_sys::AbortSignal::timeout_with_u32(FETCH_TIMEOUT_MS));
    let mut response = Fetch::Url(policy.jwks_url().parse().ok()?)
        .send_with_signal(&deadline)
        .await
        .ok()?;
    if response.status_code() != 200 {
        return None;
    }
    response.text().await.ok()
}

/// The tenant key `kid`, from the keys this isolate holds, or from the
/// tenant when [`KeyCache::look_up`] says it may be asked.
pub async fn key(policy: &Policy, kid: &str) -> Result<Jwk, Rejection> {
    let asked_at = now_ms();
    match KEYS.with_borrow(|keys| keys.look_up(kid, asked_at)) {
        Lookup::Found(key) => return Ok(key),
        Lookup::Refused(why) => return Err(why),
        Lookup::Fetch => KEYS.with_borrow_mut(|keys| keys.asking(asked_at)),
    }
    let jwks = fetch_jwks(policy).await;
    let now = now_ms();
    KEYS.with_borrow_mut(|keys| keys.answered(jwks.as_deref(), now))?;
    match KEYS.with_borrow(|keys| keys.look_up(kid, now)) {
        Lookup::Found(key) => Ok(key),
        Lookup::Refused(why) => Err(why),
        // The fetch itself took longer than the wait: still one per request.
        Lookup::Fetch => Err(Rejection::UnknownKey),
    }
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
/// RS256 token whose claims could pass at the Worker's clock, its signature
/// against the tenant's published key, then the claims again, now signed.
///
/// # Errors
///
/// The first rule the token breaks, as a [`Rejection`] to answer with.
pub async fn check(policy: &Policy, authorization: Option<&str>) -> Result<User, Rejection> {
    let token = token::parse(token::bearer(authorization)?)?;
    token.check_claims(policy, now_ms() / 1000)?;
    signed(policy, token).await?.check(policy, now_ms() / 1000)
}

/// Checks that `id_token` shows a recent sign-in by `who` (decision 0008):
/// the rules of [`RecentSignIn`], its signature against the keys of
/// `policy`'s tenant, then the rules again, now signed. Answers when they signed in, in seconds.
///
/// # Errors
///
/// The first rule the token breaks, as a [`Rejection`] to answer with.
pub async fn check_sign_in(
    policy: &Policy,
    id_token: &str,
    who: &RecentSignIn<'_>,
) -> Result<u64, Rejection> {
    let token = token::parse(id_token)?;
    token.check_sign_in_claims(who, now_ms() / 1000)?;
    signed(policy, token)
        .await?
        .signed_in_recently(who, now_ms() / 1000)
}

/// `unverified` once its signature checks out against the tenant's keys.
async fn signed(policy: &Policy, unverified: Unverified) -> Result<Verified, Rejection> {
    let key = key(policy, &unverified.kid).await?;
    let ok = verify_rs256(
        &key,
        unverified.signing_input.as_bytes(),
        &unverified.signature,
    )
    .await;
    unverified.verified(ok)
}
