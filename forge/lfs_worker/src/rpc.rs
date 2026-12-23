//! The gate's read-only check (forge decision 0021 point 7) as a Workers
//! RPC method, `has_object`, on this Worker's default entrypoint. It is not
//! a route, so nothing on the internet can call it: only a Worker with a
//! service binding to this one can (the gate, once
//! `forge/issues/gate-checks-lfs-objects.md` binds it). It reads; it never
//! writes or deletes.
//!
//! `worker-build` turns every exported function into a method of the default
//! entrypoint; the method reads `env` from `cloudflare:workers`, since an
//! exported function gets no `this`.

use forge_lfs::r2::R2Store;
use forge_lfs::{Oid, Store};
use wasm_bindgen::prelude::*;
use worker::Env;

use crate::glue::BUCKET;

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    static WORKER_ENV: JsValue;
}

/// The largest integer a JavaScript number holds exactly.
const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

/// Whether the store has the object `oid` at exactly `size` bytes, as an
/// LFS pointer names it.
///
/// # Errors
///
/// A bad object ID or size, or the store failing, as a string.
#[wasm_bindgen]
pub async fn has_object(oid: String, size: f64) -> Result<bool, JsValue> {
    let Some(oid) = Oid::parse(&oid) else {
        return Err(JsValue::from_str("not a SHA-256 object ID"));
    };
    if !(0.0..=MAX_SAFE).contains(&size) || size.fract() != 0.0 {
        return Err(JsValue::from_str("size is not a whole number of bytes"));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked above: a whole number from 0 to 2^53 - 1"
    )]
    let size = size as u64;
    let env: Env = WORKER_ENV.with(|e| e.clone().unchecked_into());
    let bucket = env
        .bucket(BUCKET)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    let stored = R2Store::new(bucket)
        .stat(&oid)
        .await
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    Ok(stored == Some(size))
}
