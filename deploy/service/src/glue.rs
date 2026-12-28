//! The Worker: the status paths, the gate's events, and for the
//! conformance cases on this machine, calls straight to one target.

use events_envelope::webhook::{ID_HEADER, SIGNATURE_HEADER, Secret, TIMESTAMP_HEADER};
use serde::{Deserialize, Serialize};
use worker::{Context, Date, Env, Error, Method, Request, RequestInit, Response, Result, event};

use crate::merged::{MAX_BODY, Merged, Refused, Signed};
use crate::name::{Holder, Millis, TargetName, Token, VersionId};
use crate::status;
use crate::target::{Outcome, Wanted};

pub fn now() -> Millis {
    Date::now().as_millis()
}

/// What a target is asked.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    Want(Wanted),
    Acquire { holder: Holder, wanted: Wanted },
    Renew { token: Token },
    Check { token: Token, version: VersionId },
    Complete { token: Token, outcome: Outcome },
    Pin { why: String },
    Unpin,
    Show,
}

/// Asks one target. A refusal is an answer; an `Err` is worth another try.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the service's own Durable Object (no network)"
)]
pub async fn ask(env: &Env, target: &TargetName, ask: &Ask) -> Result<String> {
    let name = target.to_string();
    let stub = env.durable_object("TARGETS")?.get_by_name(&name)?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(serde_json::to_string(ask)?.into()));
    let request = Request::new_with_init(&format!("https://target/{name}"), &init)?;
    let mut answer = stub.fetch_with_request(request).await?;
    let text = answer.text().await?;
    if answer.status_code() == 200 {
        Ok(text)
    } else {
        Err(Error::RustError(text))
    }
}

#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let path = req.path();
    match (req.method(), path.as_str()) {
        (Method::Post, "/events/merged") => merged(&mut req, &env).await,
        (Method::Post, _) if env.var("CONFORMANCE").is_ok() => conformance(&mut req, &env).await,
        (Method::Get | Method::Head, _) => health(&env, &path).await,
        _ => Response::error("not found", 404),
    }
}

/// Takes in a landing. Every target has it saved before this answers, and
/// anything but a 2xx makes the sender try again.
async fn merged(req: &mut Request, env: &Env) -> Result<Response> {
    let Some(secret) = env
        .secret("GATE_SIGNING_SECRET")
        .ok()
        .and_then(|s| Secret::parse(&s.to_string()).ok())
    else {
        return Response::error("no signing secret, so no event can be checked", 503);
    };
    let body = req.text().await?;
    if body.len() > MAX_BODY {
        return Response::error("too long", 413);
    }
    let header = |name: &str| req.headers().get(name).ok().flatten().unwrap_or_default();
    let (id, timestamp, signature) = (
        header(ID_HEADER),
        header(TIMESTAMP_HEADER),
        header(SIGNATURE_HEADER),
    );
    let signed = Signed {
        id: &id,
        timestamp: &timestamp,
        signature: &signature,
    };
    let event = match Merged::read(&secret, signed, &body, now() / 1000) {
        Ok(event) => event,
        Err(Refused::Unsigned) => return Response::error("the gate didn't sign this", 401),
        Err(Refused::Unreadable(why)) => return Response::error(why, 400),
    };
    for (target, wanted) in event.wanted() {
        ask(env, target, &Ask::Want(wanted)).await?;
    }
    Ok(Response::ok("saved")?.with_status(202))
}

/// `POST /<target>` with an [`Ask`]. Only while `CONFORMANCE` is set, which
/// only the end-to-end test does, on the machine it runs on.
async fn conformance(req: &mut Request, env: &Env) -> Result<Response> {
    let target = req.path().trim_start_matches('/').to_owned();
    let question = serde_json::from_str(&req.text().await?);
    match (TargetName::try_from(target), question) {
        (Ok(target), Ok(question)) => Response::ok(ask(env, &target, &question).await?),
        (Err(why), _) => Response::error(why, 400),
        (_, Err(e)) => Response::error(e.to_string(), 400),
    }
}

async fn health(env: &Env, path: &str) -> Result<Response> {
    let asks_target = matches!(path, "/readyz" | "/healthz");
    // A target nobody deploys, read only to see that one answers.
    let ok = asks_target
        && match TargetName::try_from("health".to_owned()) {
            Ok(target) => ask(env, &target, &Ask::Show).await.is_ok(),
            Err(_) => false,
        };
    let var = |name: &str| env.var(name).ok().map(|v| v.to_string());
    let Some(answer) = status::answer(path, ok, var) else {
        return Response::error("not found", 404);
    };
    let mut response = Response::ok(answer.body)?.with_status(answer.status);
    let headers = response.headers_mut();
    headers.set("Content-Type", answer.content_type)?;
    headers.set("Cache-Control", "no-store")?;
    Ok(response)
}
