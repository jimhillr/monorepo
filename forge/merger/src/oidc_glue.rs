//! Checks a gate job's OIDC token (`crate::oidc` has the rules): the
//! issuer's keys (1 subrequest), then the RS256 signature with `WebCrypto`.

use serde_json::Value;
use worker::js_sys::{Array, Object, Reflect, Uint8Array};
use worker::wasm_bindgen::JsValue;
use worker::{Env, Fetch, Request, Result};

use crate::github_glue::{js, subtle};
use crate::oidc;

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

/// The forge whose pinned gate job sent this request, or why not.
pub async fn verify(env: &Env, req: &Request) -> Result<std::result::Result<&'static str, String>> {
    let Some(auth) = req.headers().get("Authorization")? else {
        return Ok(Err("no Authorization header".into()));
    };
    let Some(token) = auth.strip_prefix("Bearer ") else {
        return Ok(Err("Authorization is not a bearer token".into()));
    };
    let jwt = match oidc::parse(token) {
        Ok(j) => j,
        Err(e) => return Ok(Err(e)),
    };
    let var = |k: &str, d: &str| env.var(k).map_or_else(|_| d.to_string(), |v| v.to_string());
    let pins = oidc::pins(
        &var("GITHUB_REPO", "jimhillr/monorepo"),
        &var("GITLAB_PROJECT_PATH", "jim.hill.r/monorepo"),
    );
    let pin = match oidc::pin_for(&jwt, &pins) {
        Ok(p) => p,
        Err(e) => return Ok(Err(e)),
    };
    let mut r = Fetch::Url(pin.jwks.parse().map_err(err)?).send().await?;
    if r.status_code() != 200 {
        return Err(err(format!("{}: HTTP {}", pin.jwks, r.status_code())));
    }
    let keys: Value = r.json().await?;
    let Some(jwk) = keys.get("keys").and_then(Value::as_array).and_then(|ks| {
        ks.iter()
            .find(|k| k.get("kid").and_then(Value::as_str) == Some(jwt.kid.as_str()))
    }) else {
        return Ok(Err(format!("no key {} at {}", jwt.kid, pin.jwks)));
    };
    // Only the RSA public parts, so a key can't smuggle in other fields.
    let key_obj = Object::new();
    for k in ["kty", "n", "e"] {
        let v = jwk.get(k).and_then(Value::as_str).unwrap_or("");
        Reflect::set(&key_obj, &k.into(), &v.into()).map_err(js)?;
    }
    let alg = Object::new();
    Reflect::set(&alg, &"name".into(), &"RSASSA-PKCS1-v1_5".into()).map_err(js)?;
    Reflect::set(&alg, &"hash".into(), &"SHA-256".into()).map_err(js)?;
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
