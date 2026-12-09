//! The Worker: `POST /check` with `{principal, action, resource, entities}`
//! answers `{allowed, reasons}`. The engine is parsed once per isolate.

use std::sync::OnceLock;

use worker::{Env, Request, Response, Result, event};

use crate::Engine;

static ENGINE: OnceLock<Result<Engine, String>> = OnceLock::new();

#[derive(serde::Deserialize)]
struct CheckBody {
    principal: String,
    action: String,
    resource: String,
    entities: serde_json::Value,
}

#[event(fetch)]
async fn fetch(mut req: Request, _env: Env, _ctx: worker::Context) -> Result<Response> {
    let engine = match ENGINE.get_or_init(Engine::new) {
        Ok(engine) => engine,
        Err(e) => return Response::error(format!("policies: {e}"), 500),
    };
    if req.path() != "/check" {
        return Response::error("not found", 404);
    }
    let body: CheckBody = req.json().await?;
    let entities = match engine.entities(&body.entities.to_string()) {
        Ok(entities) => entities,
        Err(e) => return Response::error(format!("entities: {e}"), 400),
    };
    let answer = engine.check(&entities, &body.principal, &body.action, &body.resource);
    Response::from_json(
        &serde_json::json!({ "allowed": answer.allowed, "reasons": answer.reasons }),
    )
}
