//! The sends: at most one per 30 seconds, each one request, the same in a
//! browser and in an app that isn't one.

use std::cell::Cell;

use feedback_model::Created;

#[cfg(not(target_arch = "wasm32"))]
use crate::app::{now_ms, post};
#[cfg(target_arch = "wasm32")]
use crate::browser::{now_ms, post};
use crate::support::{ASK_PATH, Asked, Opened, READ_PATH, REPLY_PATH, read_body, reply_body};
use crate::{FEEDBACK_PATH, Sent, Throttle};

thread_local! {
    /// One throttle for the whole page, so closing and opening the form
    /// doesn't start a new 30 seconds.
    static THROTTLE: Cell<Throttle> = Cell::new(Throttle::default());
}

/// Seconds to wait before the next send from this page, if any.
fn too_soon(now: f64) -> Option<u64> {
    THROTTLE.with(Cell::get).wait_secs(now)
}

fn note_sent(now: f64) {
    THROTTLE.with(|t| {
        let mut throttle = t.get();
        throttle.sent(now);
        t.set(throttle);
    });
}

/// Posts `body` to [`FEEDBACK_PATH`] on the page's own origin: one
/// request, no cookies, nothing cached (FDBK-001, FDBK-003, FDBK-004).
/// Refused without a request when the last send from this page was under
/// 30 seconds ago.
pub async fn send(body: &str) -> Sent {
    let now = now_ms();
    if let Some(wait_secs) = too_soon(now) {
        return Sent::TooSoon { wait_secs };
    }
    let sent = match post(FEEDBACK_PATH, body).await {
        Ok((status, text)) => Sent::from_status(status, &text),
        Err(why) => Sent::Failed(why),
    };
    if !matches!(sent, Sent::Failed(_)) {
        note_sent(now);
    }
    sent
}

/// Posts a support request `body` to [`ASK_PATH`]; the same one send per
/// 30 seconds as feedback (FDBK-010).
pub async fn ask(body: &str) -> Asked {
    let now = now_ms();
    if let Some(wait_secs) = too_soon(now) {
        return Asked::TooSoon { wait_secs };
    }
    match post(ASK_PATH, body).await {
        Ok((status, text)) => {
            note_sent(now);
            Asked::from_status(status, &text)
        }
        Err(why) => Asked::Failed(why),
    }
}

/// Reads the request behind `link`, or replies `text` on it. Only called
/// when the person opens the link or presses Send.
pub async fn open(link: &Created, text: Option<&str>) -> Opened {
    let (path, body) = match text {
        None => (READ_PATH, read_body(link)),
        Some(text) => match reply_body(link, text) {
            Ok(body) => (REPLY_PATH, body),
            Err(error) => return Opened::Refused(error.to_string()),
        },
    };
    let now = now_ms();
    if text.is_some()
        && let Some(wait_secs) = too_soon(now)
    {
        return Opened::Refused(format!("you just sent something; wait {wait_secs} seconds"));
    }
    match post(path, &body).await {
        Ok((status, answer)) => {
            if text.is_some() {
                note_sent(now);
            }
            Opened::from_status(status, &answer)
        }
        Err(why) => Opened::Failed(why),
    }
}
