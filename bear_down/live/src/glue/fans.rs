//! The routes fans send to, `/api/feedback` and `/api/exposure`
//! (`src/fans.rs`), on the site's own host, and the daily delete of old
//! feedback, which the `Recorder` runs. Logs only the database's own
//! failures, never anything a fan sent.

use pay_gate::client::Client;
use product_db::ProductDb;
use worker::{Env, Request, Response, Result, console_log};

use super::{now, text, var};
use crate::fans::{self, EXPOSURE_LIMITER, FEEDBACK_CONFIG, Outcome, SentAt};
use crate::routes::SECURITY_HEADERS;

const FULL: &str = "no more today, try tomorrow\n";

/// Whether the request came to the site's own host, not the API host, which
/// reaches this Worker too but has no pages to send from.
pub(super) fn on_the_site(req: &Request, env: &Env) -> Result<bool> {
    Ok(req.url()?.origin().ascii_serialization() == var(env, "ALLOWED_ORIGIN"))
}

/// Whether today's writes leave room for a fan's (`fans::FAN_ROWS_PER_DAY`).
async fn room_today(env: &Env) -> bool {
    let used = match ProductDb::open(env) {
        Ok(db) => db.written_today().await,
        Err(e) => Err(e),
    };
    match used {
        Ok(rows) => fans::within_day(rows),
        Err(e) => {
            console_log!("fans: {e}");
            false
        }
    }
}

/// Deletes the feedback kept longer than `fans::KEEP_NOTES_DAYS`, a page at
/// a time. Answers whether none is left: it stops at the fans' share of the
/// day's writes, so the published record keeps its own, and the next look
/// goes on.
///
/// # Errors
///
/// The database's error.
pub(super) async fn sweep(env: &Env) -> std::result::Result<bool, product_db::Error> {
    let db = ProductDb::open(env)?;
    loop {
        let old: Vec<SentAt> = db.all(&fans::expired(now())).await?;
        let Some(last) = old.last() else {
            return Ok(true);
        };
        if !fans::within_day(db.written_today().await?) {
            return Ok(false);
        }
        db.write(&[fans::delete_through(*last).into()]).await?;
    }
}

/// `/api/feedback`: the shared route, within the fans' share of the day.
pub(super) async fn feedback(req: Request, env: &Env) -> Result<Response> {
    if !on_the_site(&req, env)? {
        return text("not found\n", 404, "no-store");
    }
    if req.method() == worker::Method::Post && !room_today(env).await {
        return text(FULL, 503, "no-store");
    }
    let mut answer = feedback_worker::handle_feedback(req, env, &FEEDBACK_CONFIG).await?;
    for (name, value) in SECURITY_HEADERS {
        answer.headers_mut().set(name, value)?;
    }
    Ok(answer)
}

/// `/api/exposure`: adds one to the day's count for a ranking and arm.
pub(super) async fn exposure(mut req: Request, env: &Env) -> Result<Response> {
    if !on_the_site(&req, env)? {
        return text("not found\n", 404, "no-store");
    }
    let method = req.method().to_string();
    let origin = req.url()?.origin().ascii_serialization();
    let headers = req.headers().clone();
    let header = |name: &str| headers.get(name).ok().flatten();
    let body = if method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let now = now();
    let seen = match fans::check(&method, &origin, header, &body, now) {
        Outcome::Refuse(status, words) => return text(&format!("{words}\n"), status, "no-store"),
        Outcome::Drop => return text("ok\n", 202, "no-store"),
        Outcome::Count(seen) => seen,
    };
    // Counted by client in Cloudflare's rate limiter, never kept by us.
    let client = Client::sent_by(header);
    let limiter = env.rate_limiter(EXPOSURE_LIMITER)?;
    if !limiter.limit(client.limiter_key().into()).await?.success {
        return text("too many, try again in a minute\n", 429, "no-store");
    }
    if !room_today(env).await {
        return text(FULL, 503, "no-store");
    }
    let kept = match ProductDb::open(env) {
        Ok(db) => db.write(&[seen.insert(now).into()]).await,
        Err(e) => Err(e),
    };
    match kept {
        Ok(()) => text("ok\n", 202, "no-store"),
        Err(e) => {
            console_log!("exposure: {e}");
            text("it couldn't be counted\n", 500, "no-store")
        }
    }
}
