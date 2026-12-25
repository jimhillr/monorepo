//! [`handle_feedback`] and [`handle_support`]: the routes in a product's Worker (the `worker`
//! feature, wasm32 only).

mod agent;

pub use agent::{
    OwnItems, OwnProblem, handle_agent_access, handle_agent_feedback, sweep_agent_access,
};

use worker::wasm_bindgen::JsCast;
use worker::{Env, Headers, Request, Response, Result};

use feedback_model::Created;
use pay_gate::client::Client;

use crate::retention::{self, OlderPromise, SentAt};
use crate::support::{self, IdRow, ReplyRow, RequestRow, Support, SupportConfig};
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
    if !allowed(env, config.limiter, &header).await? {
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

/// `N` bytes from the runtime's `crypto.getRandomValues`.
#[expect(
    clippy::disallowed_methods,
    reason = "reads the Worker's global scope for crypto.getRandomValues (no network)"
)]
fn random_bytes<const N: usize>() -> Option<[u8; N]> {
    let scope: worker::web_sys::WorkerGlobalScope = worker::js_sys::global().unchecked_into();
    let mut bytes = [0u8; N];
    scope
        .crypto()
        .ok()?
        .get_random_values_with_u8_array(&mut bytes)
        .ok()?;
    Some(bytes)
}

/// A fresh random row id (16 bytes from `crypto.getRandomValues`, as hex),
/// for a product's other writes to these tables, such as the management
/// app's answers (`feedback_manage`).
#[must_use]
pub fn new_row_id() -> Option<String> {
    random_bytes().map(|bytes| row_id(&bytes))
}

/// Answers a request to one of the support routes
/// ([`ASK_PATH`](crate::support::ASK_PATH),
/// [`READ_PATH`](crate::support::READ_PATH),
/// [`REPLY_PATH`](crate::support::REPLY_PATH)): checks it, rate-limits it
/// with the product's own binding, then keeps a new request and answers
/// its private link's id and secret, or reads or replies on a request
/// whose secret matches. Mount it in the product's `fetch` for those
/// paths.
///
/// # Errors
/// Only when the Worker can't build a response.
pub async fn handle_support(
    mut req: Request,
    env: &Env,
    config: &SupportConfig,
) -> Result<Response> {
    let method = req.method().to_string();
    let url = req.url()?;
    let origin = url.origin().ascii_serialization();
    let path = url.path().to_owned();
    let headers = req.headers().clone();
    let header = |name: &str| headers.get(name).ok().flatten();
    let body = if method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    if path == support::ASK_PATH {
        let request = match support::check_ask(config, &method, &origin, header, &body) {
            Support::Refuse { status, message } => return answer(status, &message),
            Support::Drop => return answer(202, "not kept: synthetic"),
            Support::Act(request) => request,
        };
        if !allowed(env, config.limiter, &header).await? {
            return answer(429, "too many sends, try again in a minute");
        }
        let (Some(id), Some(secret)) = (random_bytes(), random_bytes()) else {
            return answer(500, "the request couldn't be kept");
        };
        let created = Created {
            id: row_id(&id),
            secret: row_id(&secret),
        };
        let row = support::ask_insert(
            &request,
            &created.id,
            &support::hash_secret(&created.secret),
            now_ms(),
        );
        return match write(env, &[row.into()]).await {
            Ok(()) => json(201, &created),
            Err(error) => refused(&error),
        };
    }
    let link = match support::check_link(&path, &method, &origin, header, &body) {
        Support::Refuse { status, message } => return answer(status, &message),
        Support::Drop => return answer(202, "not read: synthetic"),
        Support::Act(link) => link,
    };
    if !allowed(env, config.limiter, &header).await? {
        return answer(429, "too many tries, wait a minute");
    }
    let db = match product_db::ProductDb::open(env) {
        Ok(db) => db,
        Err(error) => return refused(&error),
    };
    let request = match db
        .first::<RequestRow>(&support::find_request(&link.id))
        .await
    {
        Ok(Some(request)) if support::secret_matches(&request.secret_hash, &link.secret) => request,
        // A missing request and a wrong secret look the same.
        Ok(_) => return answer(404, "no request with that link"),
        Err(error) => return refused(&error),
    };
    if let Some(text) = &link.text {
        let Some(reply_id) = random_bytes() else {
            return answer(500, "the reply couldn't be kept");
        };
        let writes = match support::user_reply(&request, text, &row_id(&reply_id), now_ms()) {
            Ok(writes) => writes,
            Err((status, words)) => return answer(status, words),
        };
        if let Err(error) = db.write(&writes).await {
            return refused(&error);
        }
    }
    let request = if link.text.is_some() {
        match db
            .first::<RequestRow>(&support::find_request(&link.id))
            .await
        {
            Ok(Some(request)) => request,
            Ok(None) => return answer(404, "no request with that link"),
            Err(error) => return refused(&error),
        }
    } else {
        request
    };
    match db.all::<ReplyRow>(&support::replies_of(&link.id)).await {
        Ok(replies) => json(200, &support::thread(&request, &replies)),
        Err(error) => refused(&error),
    }
}

/// Deletes the feedback kept longer than
/// [`KEEP_DAYS`](crate::retention::KEEP_DAYS), or than the `older` promise
/// it was sent under, a page at a time, for a product's scheduled handler.
/// Answers whether none is left: it stops at
/// [`ROWS_PER_DAY`](crate::retention::ROWS_PER_DAY), and the next run goes
/// on.
///
/// # Errors
/// The database's error.
pub async fn sweep_feedback(
    env: &Env,
    older: Option<OlderPromise>,
) -> std::result::Result<bool, product_db::Error> {
    let db = product_db::ProductDb::open(env)?;
    loop {
        let old = db
            .all::<SentAt>(&retention::expired(now_ms(), older))
            .await?;
        let Some(last) = old.last() else {
            return Ok(true);
        };
        if db.written_today().await? >= retention::ROWS_PER_DAY {
            return Ok(false);
        }
        db.write(&[retention::delete_through(*last).into()]).await?;
    }
}

/// The retention sweep for a product's scheduled handler: closes answered
/// requests with no reply from the person for 30 days, then deletes up to
/// [`PAGE`](crate::support::PAGE) requests closed over 12 months ago with
/// their replies. Answers how many it deleted.
///
/// # Errors
/// The database's error.
pub async fn sweep_support(env: &Env) -> std::result::Result<usize, product_db::Error> {
    let db = product_db::ProductDb::open(env)?;
    let now = now_ms();
    db.write(&[support::close_stale(now).into()]).await?;
    let expired = db.all::<IdRow>(&support::expired(now)).await?;
    for row in &expired {
        db.write(&support::delete_request(&row.id)).await?;
    }
    Ok(expired.len())
}

/// Whether the caller is within the product's limit, counted as `pay_gate`
/// counts a client.
async fn allowed(
    env: &Env,
    limiter: &str,
    header: &impl Fn(&str) -> Option<String>,
) -> Result<bool> {
    let client = Client::sent_by(header);
    let limiter = env.rate_limiter(limiter)?;
    Ok(limiter.limit(client.limiter_key().into()).await?.success)
}

async fn write(
    env: &Env,
    writes: &[product_db::Write],
) -> std::result::Result<(), product_db::Error> {
    product_db::ProductDb::open(env)?.write(writes).await
}

fn refused(error: &product_db::Error) -> Result<Response> {
    worker::console_error!("feedback_worker: {error}");
    let (status, words) = match error {
        product_db::Error::OverBudget { .. } => (503, "no more requests today, try tomorrow"),
        _ => (500, "that couldn't be done"),
    };
    answer(status, words)
}

/// A JSON answer that no cache keeps.
fn json(status: u16, value: &impl serde::Serialize) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::from_json(value)?
        .with_status(status)
        .with_headers(headers))
}

fn now_ms() -> i64 {
    // Milliseconds since 1970 stay far below i64::MAX.
    #[allow(clippy::cast_possible_wrap)]
    let now = worker::Date::now().as_millis() as i64;
    now
}
