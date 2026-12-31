//! Blue Eel's Workers RPC method on its default entrypoint: `attention`.
//! It is not a route, so only a Worker bound to this one can call it: pane,
//! for its Products strip (standards decision 0055 item 8). Blue Eel never
//! calls pane.

use product_db::ProductDb;
use wasm_bindgen::prelude::*;
use worker::Env;

use crate::attention;
use crate::persona::Scoped;
use crate::worker_glue::{load, switch};

#[wasm_bindgen(module = "cloudflare:workers")]
extern "C" {
    #[wasm_bindgen(thread_local_v2, js_name = env)]
    static WORKER_ENV: JsValue;
}

fn env() -> Env {
    WORKER_ENV.with(|e| e.clone().unchecked_into())
}

/// What waits for Blue Eel's admin, as the JSON of
/// `access_admin_area::Attention`: counts and dates only.
///
/// # Errors
///
/// Why it can't be counted, as a string that names nobody.
#[wasm_bindgen]
pub async fn attention() -> Result<String, JsValue> {
    let env = env();
    if switch(&env, "RESTORING") {
        return Err("Blue Eel is being repaired".into());
    }
    let access = load(&env)
        .await
        .ok_or("the access requests could not be read")?;
    let db = ProductDb::open(&env).map_err(|_| "the database could not be opened")?;
    // Real rows only, never a persona's sample ones.
    let db = Scoped::new(&db, false);
    let now = worker::Date::now().as_millis() / 1000;
    let counts = attention::read(&access, &db, now).await?;
    serde_json::to_string(&counts).map_err(|e| e.to_string().into())
}
