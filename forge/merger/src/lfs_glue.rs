//! Asks the LFS store (`forge/lfs_worker`) which objects it holds, with its
//! `has_object` Workers RPC method over the `LFS_STORE` service binding
//! (`crate::lfs`, forge decision 0021 point 7). The method is not a route
//! and only reads, so no shared secret is needed. Without the binding, or
//! without the Worker behind it, the answer is an error: the changes that
//! add LFS files wait and every other change lands as before.

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use worker::Env;

use crate::lfs::{ASK_AT_ONCE, File, Hold};

/// The largest whole number JavaScript holds exactly, and the store takes.
const MAX_SAFE: u64 = 9_007_199_254_740_991;

#[wasm_bindgen]
extern "C" {
    /// The LFS store Worker's default entrypoint, seen over RPC.
    #[wasm_bindgen(extends = js_sys::Object)]
    type LfsStore;

    #[wasm_bindgen(method, catch)]
    fn has_object(this: &LfsStore, oid: String, size: f64) -> Result<js_sys::Promise, JsValue>;
}

/// What a failed Workers RPC call said, cut short.
pub(crate) fn said(e: &JsValue) -> String {
    let text = e
        .dyn_ref::<js_sys::Error>()
        .map(|e| String::from(e.message()))
        .or_else(|| e.as_string())
        .unwrap_or_else(|| format!("{e:?}"));
    text.chars().take(200).collect()
}

/// Whether the store holds each file's object at its size, in order.
///
/// # Errors
///
/// Why the store couldn't be asked: no binding, no Worker behind it, or it
/// failed.
pub async fn ask(env: &Env, files: &[File]) -> Result<Vec<bool>, String> {
    let store: LfsStore = env
        .service("LFS_STORE")
        .map_err(|e| format!("no LFS_STORE binding ({e})"))?
        .into_rpc();
    let mut out = Vec::with_capacity(files.len());
    for some in files.chunks(ASK_AT_ONCE) {
        let calls = js_sys::Array::new();
        for f in some {
            #[expect(
                clippy::cast_precision_loss,
                reason = "whole numbers up to 2^53 - 1 are exact"
            )]
            let call = if f.size > MAX_SAFE {
                // No store can hold it.
                js_sys::Promise::resolve(&JsValue::FALSE)
            } else {
                store
                    .has_object(f.oid.clone(), f.size as f64)
                    .map_err(|e| said(&e))?
            };
            calls.push(&call);
        }
        let answers = JsFuture::from(js_sys::Promise::all(&calls))
            .await
            .map_err(|e| said(&e))?;
        for a in js_sys::Array::from(&answers).iter() {
            out.push(
                a.as_bool()
                    .ok_or("the LFS store answered neither yes nor no")?,
            );
        }
    }
    Ok(out)
}

/// Asks again about a held change's first files, one round of calls.
pub async fn ask_again(env: &Env, hold: &Hold) -> Option<Hold> {
    let n = hold.files.len().min(ASK_AT_ONCE);
    hold.asked_again(n, ask(env, &hold.files[..n]).await)
}
