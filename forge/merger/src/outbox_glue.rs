//! Tells the event hub (`operate/events`) of the gate's landings, with its
//! `publish` Workers RPC method over the `EVENTS` service binding
//! ([`crate::outbox`]). The method is not a route, so no shared secret is
//! needed. A landing never waits on the hub beyond [`PATIENCE`] and never
//! fails because of it: what the hub didn't take stays in the coordinator's
//! state for the next run.

use std::time::Duration;

use futures_util::future::{Either, select};
use serde_json::json;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use worker::{Delay, Env, Result, console_log};

use crate::land_glue::Coord;
use crate::lfs_glue::said;
use crate::outbox::{Landing, Told, told};

/// How long the hub has to answer.
const PATIENCE: Duration = Duration::from_secs(5);

#[wasm_bindgen]
extern "C" {
    /// The event hub Worker's default entrypoint, seen over RPC.
    #[wasm_bindgen(extends = js_sys::Object)]
    type EventHub;

    #[wasm_bindgen(method, catch)]
    fn publish(this: &EventHub, event: String) -> std::result::Result<js_sys::Promise, JsValue>;
}

/// Publishes the landings the hub hasn't been told of, oldest first, and
/// marks each as published. `false` when the hub didn't take one: the run
/// stops asking it.
pub async fn run(coord: &Coord<'_>) -> bool {
    match publish_all(coord).await {
        Ok(()) => true,
        Err(e) => {
            console_log!("events: {e}; the next run tries again");
            false
        }
    }
}

async fn publish_all(coord: &Coord<'_>) -> Result<()> {
    let v = coord.get("/unpublished").await?;
    let waiting: Vec<Landing> = serde_json::from_value(v["landings"].clone())
        .map_err(|e| worker::Error::RustError(e.to_string()))?;
    for l in waiting {
        let outcome = match l.event().and_then(|e| e.to_json()) {
            Ok(event) => {
                crate::land_glue::count();
                send(coord.env(), event)
                    .await
                    .map_err(worker::Error::RustError)?
            }
            Err(why) => Told::Refused(why),
        };
        match outcome {
            Told::Yes => console_log!("events: told the hub {} landed as {}", l.reference, l.sha),
            Told::Refused(why) => {
                console_log!("events: {} can't be an event, dropped: {why}", l.sha);
            }
            Told::Unclear => {
                return Err(worker::Error::RustError(
                    "the event hub's answer is not one we know".into(),
                ));
            }
        }
        coord.call("/published", &json!({ "sha": l.sha })).await?;
    }
    Ok(())
}

/// Sends one event (`Event::to_json`) and reads the hub's answer.
pub(crate) async fn send(env: &Env, event: String) -> std::result::Result<Told, String> {
    let hub: EventHub = env
        .service("EVENTS")
        .map_err(|e| format!("no EVENTS binding ({e})"))?
        .into_rpc();
    let call = hub.publish(event).map_err(|e| said(&e))?;
    match select(JsFuture::from(call), Delay::from(PATIENCE)).await {
        Either::Left((Ok(answer), _)) => Ok(told(&answer.as_string().unwrap_or_default())),
        Either::Left((Err(e), _)) => Err(format!("the event hub failed: {}", said(&e))),
        Either::Right(_) => Err("the event hub didn't answer in time".into()),
    }
}
