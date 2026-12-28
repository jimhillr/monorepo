//! The workers-rs glue, built only for wasm: the `email` handler Email
//! Routing calls for each message to `privacy@`, the status routes and
//! the daily sweep. Pane reads and closes requests through the RPC methods
//! in `rpc.rs`, never over a route.

use wasm_bindgen::JsValue;
use worker::{
    Context, D1Database, Date, EmailMessage, Env, ForwardableEmailMessage, Method, Request,
    Response, Result, ScheduleContext, ScheduledEvent, console_log, event,
};

use crate::mail::{NoReply, parse};
use crate::reply::{Answer, raw as answer_raw};
use crate::store::{
    COUNT_SQL, Counts, INSERT_SQL, Refuse, SET_REPLY_SQL, SWEEP_SQL, admit, due_at, reply_allowed,
    request_id,
};
use crate::{ADDRESS, DAY, version_json};

pub fn now_ms() -> u64 {
    Date::now().as_millis()
}

pub fn db(env: &Env) -> Result<D1Database> {
    env.d1("DB")
}

#[allow(clippy::cast_precision_loss)]
pub fn num(n: u64) -> JsValue {
    JsValue::from_f64(n as f64)
}

/// The status routes, each with headers that keep it plain: no sniffing,
/// no framing, no caching, nothing loaded.
#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let mut response = status(&req, &env)?;
    let headers = response.headers_mut();
    headers.set("X-Content-Type-Options", "nosniff")?;
    headers.set("Cache-Control", "no-store")?;
    headers.set("Referrer-Policy", "no-referrer")?;
    headers.set(
        "Strict-Transport-Security",
        "max-age=31536000; includeSubDomains",
    )?;
    headers.set(
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    )?;
    Ok(response)
}

fn status(req: &Request, env: &Env) -> Result<Response> {
    match (req.method(), req.path().as_str()) {
        (Method::Get, "/health" | "/livez" | "/startupz" | "/healthz") => Response::ok("live"),
        // Only the log says why (standards/docs/security.md, rule 12).
        (Method::Get, "/readyz") => match db(env) {
            Ok(_) => Response::ok("live"),
            Err(e) => {
                console_log!("readyz: no DB binding: {e}");
                Response::error("degraded", 503)
            }
        },
        (Method::Get, "/version.json" | "/infoz") => {
            let body = version_json(|n| env.var(n).ok().map(|v| v.to_string()));
            let mut r = Response::ok(body)?;
            r.headers_mut().set("Content-Type", "application/json")?;
            Ok(r)
        }
        _ => Response::error("not found", 404),
    }
}

/// One message to `privacy@`: refuse it at the door, or keep it first and
/// then answer it. A failure to keep it is an error, so Email Routing
/// tells the sender's server to try again rather than losing it.
#[event(email)]
async fn email(message: ForwardableEmailMessage, env: Env, _ctx: Context) -> Result<()> {
    if !message.to().trim().eq_ignore_ascii_case(ADDRESS) {
        message.set_reject(Refuse::WrongAddress.reason());
        return Ok(());
    }
    let received_ms = now_ms();
    let received_at = received_ms / 1000;
    let sender = message.from().trim().to_ascii_lowercase();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let size = message.raw_size().max(0.0) as u64;
    let db = db(&env)?;
    let counts: Counts = db
        .prepare(COUNT_SQL)
        .bind(&[
            JsValue::from_str(&sender),
            num(received_at.saturating_sub(DAY)),
        ])?
        .first(None)
        .await?
        .unwrap_or_default();
    if let Err(refuse) = admit(size, counts.from_sender, counts.all_today) {
        worker::console_log!("privacy inbox: refused ({refuse:?})");
        message.set_reject(refuse.reason());
        return Ok(());
    }
    let raw = message.raw_bytes().await?;
    let parsed = parse(&raw, &sender);
    let id = request_id(received_ms, &raw);
    let no_reply = reply_allowed(
        parsed.no_reply,
        counts.sender_answered,
        counts.answers_today,
    );
    let blob = js_sys::Uint8Array::from(raw.as_slice());
    db.prepare(INSERT_SQL)
        .bind(&[
            JsValue::from_str(&id),
            num(received_at),
            num(due_at(received_at)),
            JsValue::from_str(&sender),
            JsValue::from_str(&parsed.from),
            JsValue::from_str(&parsed.from_name),
            JsValue::from_str(&parsed.subject),
            JsValue::from_str(&parsed.message_id),
            JsValue::from_str(&parsed.text),
            blob.buffer().into(),
            num(raw.len() as u64),
            JsValue::from_str(no_reply.map_or("pending", NoReply::name)),
        ])?
        .run()
        .await?;
    worker::console_log!("privacy inbox: kept {id}");
    if no_reply.is_some() {
        return Ok(());
    }
    let outcome = send_answer(
        &message,
        &sender,
        &parsed.subject,
        &parsed.message_id,
        &id,
        received_at,
    )
    .await;
    let reply = match outcome {
        Ok(()) => "sent",
        Err(e) => {
            worker::console_log!("privacy inbox: answer to {id} failed: {e}");
            NoReply::SendFailed.name()
        }
    };
    db.prepare(SET_REPLY_SQL)
        .bind(&[JsValue::from_str(reply), JsValue::from_str(&id)])?
        .run()
        .await?;
    Ok(())
}

async fn send_answer(
    message: &ForwardableEmailMessage,
    to: &str,
    subject: &str,
    message_id: &str,
    id: &str,
    received_at: u64,
) -> Result<()> {
    let answer = Answer {
        to,
        subject,
        message_id,
        request_id: id,
        received_at,
    };
    let Some(raw) = answer_raw(&answer, now_ms() / 1000) else {
        return Err(worker::Error::RustError("not an address to answer".into()));
    };
    let reply = EmailMessage::new(ADDRESS, to, &raw)
        .map_err(|e| worker::Error::RustError(format!("{e:?}")))?;
    message
        .reply(&reply)
        .await
        .map_err(|e| worker::Error::RustError(format!("{e:?}")))?;
    Ok(())
}

/// The daily sweep: erases answered requests past their keep date.
#[event(scheduled)]
async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    let now = now_ms() / 1000;
    let result = match db(&env) {
        Ok(db) => match db.prepare(SWEEP_SQL).bind(&[num(now)]) {
            Ok(statement) => statement.run().await.map(|_| ()),
            Err(e) => Err(e),
        },
        Err(e) => Err(e),
    };
    if let Err(e) = result {
        worker::console_log!("privacy inbox: sweep failed: {e}");
    }
}
