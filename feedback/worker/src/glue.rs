//! [`handle_feedback`]: the route in a product's Worker (the `worker`
//! feature, wasm32 only).

use worker::wasm_bindgen::JsCast;
use worker::{Env, Headers, Request, Response, Result};

use crate::{Config, Outcome, check, insert, row_id, write_failed};

/// Answers a request to [`PATH`](crate::PATH): checks it, rate-limits it
/// with the product's own binding (keyed by the address, which is never
/// stored), and keeps it in the product's own database through
/// `product_db`. Mount it in the product's `fetch` for that path.
///
/// # Errors
/// Only when the Worker can't build a response.
pub async fn handle_feedback(mut req: Request, env: &Env, config: &Config) -> Result<Response> {
    let method = req.method().to_string();
    let origin = req.url()?.origin().ascii_serialization();
    let headers = req.headers().clone();
    let header = |name: &str| headers.get(name).ok().flatten();
    let body = if method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let feedback = match check(config, &method, &origin, header, &body) {
        Outcome::Refuse { status, message } => return answer(status, &message),
        Outcome::Drop => return answer(202, "thank you"),
        Outcome::Keep(feedback) => feedback,
    };
    let address = header("cf-connecting-ip").unwrap_or_default();
    if !env
        .rate_limiter(config.limiter)?
        .limit(address)
        .await?
        .success
    {
        return answer(429, "too many sends, try again in a minute");
    }
    let Some(random) = random_bytes() else {
        return answer(500, "the feedback couldn't be kept");
    };
    let now = worker::Date::now().as_millis();
    // Milliseconds since 1970 stay far below i64::MAX.
    #[allow(clippy::cast_possible_wrap)]
    let row = insert(&feedback, &row_id(&random), now as i64);
    let kept = match product_db::ProductDb::open(env) {
        Ok(db) => db.write(&[row.into()]).await,
        Err(error) => Err(error),
    };
    match kept {
        Ok(()) => answer(202, "thank you"),
        Err(error) => {
            worker::console_error!("feedback: {error}");
            let (status, words) = write_failed(&error);
            answer(status, words)
        }
    }
}

/// A short plain-text answer that no cache keeps.
fn answer(status: u16, text: &str) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "text/plain; charset=utf-8")?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::ok(text)?
        .with_status(status)
        .with_headers(headers))
}

/// 16 bytes from the runtime's `crypto.getRandomValues`.
#[expect(
    clippy::disallowed_methods,
    reason = "reads the Worker's global scope for crypto.getRandomValues (no network)"
)]
fn random_bytes() -> Option<[u8; 16]> {
    let scope: worker::web_sys::WorkerGlobalScope = worker::js_sys::global().unchecked_into();
    let mut bytes = [0u8; 16];
    scope
        .crypto()
        .ok()?
        .get_random_values_with_u8_array(&mut bytes)
        .ok()?;
    Some(bytes)
}
