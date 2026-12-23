//! Checks a CI job's OIDC token (`crate::oidc` has the rules): the issuer's
//! keys (1 subrequest), then the RS256 signature with `WebCrypto`.

use js_sys::{Array, Object, Promise, Reflect, Uint8Array};
use serde_json::Value;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use worker::{Env, Fetch, Result};

use crate::oidc;

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

fn js(e: JsValue) -> worker::Error {
    err(format!("{e:?}"))
}

/// Calls `crypto.subtle.<name>(...args)` and awaits it.
#[expect(
    clippy::disallowed_methods,
    reason = "reaches crypto.subtle on the Worker's global scope (no network)"
)]
async fn subtle(name: &str, args: &[JsValue]) -> Result<JsValue> {
    let crypto = Reflect::get(&js_sys::global(), &"crypto".into()).map_err(js)?;
    let subtle = Reflect::get(&crypto, &"subtle".into()).map_err(js)?;
    let f: js_sys::Function = Reflect::get(&subtle, &name.into())
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    let p: Promise = f
        .apply(&subtle, &args.iter().collect::<Array>())
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    JsFuture::from(p).await.map_err(js)
}

#[expect(
    clippy::disallowed_methods,
    reason = "builds WebCrypto argument objects (no network)"
)]
fn rsa_key_and_alg(jwk: &Value) -> Result<(Object, Object)> {
    // Only the RSA public parts, so a key can't smuggle in other fields.
    let key = Object::new();
    for k in ["kty", "n", "e"] {
        let v = jwk.get(k).and_then(Value::as_str).unwrap_or("");
        Reflect::set(&key, &k.into(), &v.into()).map_err(js)?;
    }
    let alg = Object::new();
    Reflect::set(&alg, &"name".into(), &"RSASSA-PKCS1-v1_5".into()).map_err(js)?;
    Reflect::set(&alg, &"hash".into(), &"SHA-256".into()).map_err(js)?;
    Ok((key, alg))
}

/// The issuer's published keys.
#[expect(
    clippy::disallowed_methods,
    reason = "fetches the CI issuer's public signing keys (GitHub or GitLab JWKS)"
)]
async fn keys(url: &str) -> Result<Value> {
    let mut r = Fetch::Url(url.parse().map_err(err)?).send().await?;
    if r.status_code() != 200 {
        return Err(err(format!("{url}: HTTP {}", r.status_code())));
    }
    r.json().await
}

/// The forge whose job sent this bearer token, or why not.
pub async fn verify(
    env: &Env,
    bearer: Option<&str>,
) -> Result<std::result::Result<&'static str, String>> {
    let Some(token) = bearer else {
        return Ok(Err("no bearer token".into()));
    };
    let jwt = match oidc::parse(token) {
        Ok(j) => j,
        Err(e) => return Ok(Err(e)),
    };
    let var = |k: &str, d: &str| env.var(k).map_or_else(|_| d.to_string(), |v| v.to_string());
    let pins = oidc::reader_pins(
        &var("GITHUB_REPO", "jimhillr/monorepo"),
        &var("GITLAB_PROJECT_PATH", "jim.hill.r/monorepo"),
    );
    let pin = match oidc::pin_for(&jwt, &pins) {
        Ok(p) => p,
        Err(e) => return Ok(Err(e)),
    };
    let keys = keys(pin.jwks).await?;
    let Some(jwk) = keys.get("keys").and_then(Value::as_array).and_then(|ks| {
        ks.iter()
            .find(|k| k.get("kid").and_then(Value::as_str) == Some(jwt.kid.as_str()))
    }) else {
        return Ok(Err(format!("no key {} at {}", jwt.kid, pin.jwks)));
    };
    let (key_obj, alg) = rsa_key_and_alg(jwk)?;
    let key = subtle(
        "importKey",
        &[
            "jwk".into(),
            key_obj.into(),
            alg.clone().into(),
            false.into(),
            Array::of1(&"verify".into()).into(),
        ],
    )
    .await?;
    let ok = subtle(
        "verify",
        &[
            alg.into(),
            key,
            Uint8Array::from(jwt.signature.as_slice()).into(),
            Uint8Array::from(jwt.signed.as_bytes()).into(),
        ],
    )
    .await?;
    if ok != JsValue::TRUE {
        return Ok(Err("the token's signature does not check out".into()));
    }
    let now_s = i64::try_from(worker::Date::now().as_millis() / 1000).unwrap_or(i64::MAX);
    Ok(oidc::check(&jwt, pin, now_s))
}
