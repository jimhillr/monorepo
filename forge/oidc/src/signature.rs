//! The signature: the issuer's keys (one request out), then `WebCrypto`.

use js_sys::{Array, Object, Promise, Reflect, Uint8Array};
use serde_json::Value;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use worker::{Date, Error, Fetch, Result};

use crate::token::{self, Job, Pin};

#[expect(
    clippy::needless_pass_by_value,
    reason = "map_err hands the error over by value"
)]
fn js(e: JsValue) -> Error {
    Error::RustError(format!("{e:?}"))
}

/// The job that sent `token`, or why it is refused. An `Err` outside means
/// the issuer's keys couldn't be read, so the sender may try again.
///
/// # Errors
///
/// When the issuer's keys can't be fetched, or `WebCrypto` fails.
pub async fn verify(
    token: &str,
    pins: &[Pin],
    audience: &str,
) -> Result<std::result::Result<Job, String>> {
    let now = Date::now().as_millis() / 1000;
    let checked = token::parse(token).and_then(|jwt| {
        let pin = token::pin_for(&jwt, pins)?;
        let job = token::check(&jwt, pin, audience, now)?;
        Ok((jwt, pin, job))
    });
    let (jwt, pin, job) = match checked {
        Ok(checked) => checked,
        Err(why) => return Ok(Err(why)),
    };
    let keys = keys(&pin.keys).await?;
    let key = keys["keys"]
        .as_array()
        .and_then(|keys| keys.iter().find(|key| key["kid"] == *jwt.key_id));
    let Some(key) = key else {
        return Ok(Err("the issuer has no such key".into()));
    };
    let good = signed_by(key, jwt.signed.as_bytes(), &jwt.signature).await?;
    Ok(if good {
        Ok(job)
    } else {
        Err("the token's signature does not check out".into())
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "fetches the CI issuer's public signing keys from the pinned address"
)]
async fn keys(url: &str) -> Result<Value> {
    let mut answer = Fetch::Url(url.parse()?).send().await?;
    if answer.status_code() != 200 {
        let status = answer.status_code();
        return Err(Error::RustError(format!("{url}: HTTP {status}")));
    }
    answer.json().await
}

async fn signed_by(key: &Value, signed: &[u8], signature: &[u8]) -> Result<bool> {
    // Only the RSA public parts, so a key can't bring other fields along.
    let part = |name: &'static str| (name, key[name].as_str().unwrap_or(""));
    let public = object(&[part("kty"), part("n"), part("e")])?;
    let how: JsValue = object(&[("name", "RSASSA-PKCS1-v1_5"), ("hash", "SHA-256")])?.into();
    let import = [
        "jwk".into(),
        public.into(),
        how.clone(),
        false.into(),
        Array::of1(&"verify".into()).into(),
    ];
    let key = subtle("importKey", &import).await?;
    let verify = [
        how,
        key,
        Uint8Array::from(signature).into(),
        Uint8Array::from(signed).into(),
    ];
    Ok(subtle("verify", &verify).await? == JsValue::TRUE)
}

#[expect(
    clippy::disallowed_methods,
    reason = "builds WebCrypto argument objects (no network)"
)]
fn object(fields: &[(&str, &str)]) -> Result<Object> {
    let object = Object::new();
    for (name, value) in fields {
        Reflect::set(&object, &(*name).into(), &(*value).into()).map_err(js)?;
    }
    Ok(object)
}

/// Calls `crypto.subtle.<name>(...args)` and awaits it.
#[expect(
    clippy::disallowed_methods,
    reason = "reaches crypto.subtle on the Worker's global scope (no network)"
)]
async fn subtle(name: &str, args: &[JsValue]) -> Result<JsValue> {
    let crypto = Reflect::get(&js_sys::global(), &"crypto".into()).map_err(js)?;
    let subtle = Reflect::get(&crypto, &"subtle".into()).map_err(js)?;
    let method: js_sys::Function = Reflect::get(&subtle, &name.into())
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    let promise: Promise = method
        .apply(&subtle, &args.iter().collect::<Array>())
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    JsFuture::from(promise).await.map_err(js)
}
