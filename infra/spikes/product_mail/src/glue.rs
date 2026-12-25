//! The workers-rs glue, built only for wasm: the `email` handler Email
//! Routing calls, and the status routes.

use worker::{
    Context, Date, EmailMessage, Env, ForwardableEmailMessage, Method, Request, Response, Result,
    event,
};

use crate::{answer, form, verdict, version_json};

/// The biggest message read. A test mail is a few lines.
const MAX_BYTES: f64 = 100_000.0;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let mut response = match (req.method(), req.path().as_str()) {
        (Method::Get, "/health" | "/livez" | "/readyz" | "/startupz" | "/healthz") => {
            Response::ok("ok")
        }
        (Method::Get, "/version.json" | "/infoz") => {
            let body = version_json(|n| env.var(n).ok().map(|v| v.to_string()));
            let mut r = Response::ok(body)?;
            r.headers_mut().set("Content-Type", "application/json")?;
            Ok(r)
        }
        _ => Response::error("not found", 404),
    }?;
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

/// One message to an address on trial: answer it from that address. The log
/// says which address and what came of it, never who wrote.
#[event(email)]
async fn email(message: ForwardableEmailMessage, _env: Env, _ctx: Context) -> Result<()> {
    let to = message.to();
    let Some((address, _)) = form(&to) else {
        message.set_reject("No such address");
        return Ok(());
    };
    if message.raw_size() > MAX_BYTES {
        message.set_reject("Too big for a test mail");
        return Ok(());
    }
    let raw = message.raw_bytes().await?;
    let sender = message.from();
    let checks = ["spf", "dkim", "dmarc"].map(|m| format!("{m}={}", verdict(&raw, m)));
    let seen = checks.join(" ");
    let Some(text) = answer(address, &sender, &raw, Date::now().as_millis()) else {
        worker::console_log!("mail trial: {address} got mail ({seen}), not one to answer");
        return Ok(());
    };
    let outcome = match EmailMessage::new(address, sender.trim(), &text) {
        Ok(reply) => message.reply(&reply).await.map(|_| ()),
        Err(e) => Err(e),
    };
    match outcome {
        Ok(()) => worker::console_log!("mail trial: {address} got mail ({seen}) and answered"),
        Err(e) => worker::console_log!("mail trial: {address} got mail ({seen}), no answer: {e:?}"),
    }
    Ok(())
}
