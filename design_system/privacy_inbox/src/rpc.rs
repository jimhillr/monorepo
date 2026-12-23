//! The inbox's Workers RPC methods on its default entrypoint:
//! `open_requests` and `close_request`. They are not routes, so only a
//! Worker bound to this one can call them: pane, for Jim, behind
//! Cloudflare Access and a signed-in person (pane/cloudflare/src/privacy.rs).

use wasm_bindgen::prelude::*;
use worker::Env;

use crate::glue::{db, now_ms, num};
use crate::store::{
    ANSWERED_SQL, Close, ERASE_SQL, OPEN_SQL, OpenRow, erase_after, open_request, valid_id,
};

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    static WORKER_ENV: JsValue;
}

fn env() -> Env {
    WORKER_ENV.with(|e| e.clone().unchecked_into())
}

fn js(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

/// Every open request, oldest due first, as a JSON array of
/// `store::OpenRequest`.
///
/// # Errors
///
/// A D1 error, as a string.
#[wasm_bindgen]
pub async fn open_requests() -> Result<String, JsValue> {
    let db = db(&env()).map_err(js)?;
    let rows: Vec<OpenRow> = db
        .prepare(OPEN_SQL)
        .all()
        .await
        .map_err(js)?
        .results()
        .map_err(js)?;
    let now = now_ms() / 1000;
    let open: Vec<_> = rows.into_iter().map(|r| open_request(r, now)).collect();
    serde_json::to_string(&open).map_err(js)
}

/// Closes one request: `answered` keeps it two years, `spam` erases it
/// now. Answers `{"closed": id, "as": how}`, or `{"error": why}`.
///
/// # Errors
///
/// A D1 error, as a string.
#[wasm_bindgen]
pub async fn close_request(id: String, how: String) -> Result<String, JsValue> {
    let (Some(close), true) = (Close::parse(&how), valid_id(&id)) else {
        return Ok(serde_json::json!({ "error": "unknown request or close" }).to_string());
    };
    let db = db(&env()).map_err(js)?;
    let now = now_ms() / 1000;
    let statement = match close {
        Close::Answered => db.prepare(ANSWERED_SQL).bind(&[
            num(now),
            num(erase_after(now)),
            JsValue::from_str(&id),
        ]),
        Close::Spam => db.prepare(ERASE_SQL).bind(&[JsValue::from_str(&id)]),
    }
    .map_err(js)?;
    let changed = statement
        .run()
        .await
        .map_err(js)?
        .meta()
        .map_err(js)?
        .and_then(|m| m.changes)
        .unwrap_or(0);
    if changed == 0 {
        return Ok(serde_json::json!({ "error": "no such open request" }).to_string());
    }
    Ok(serde_json::json!({ "closed": id, "as": how }).to_string())
}
