//! The device calls the native app answers in Rust instead of handing to
//! the window (sparkhill decision 0009, "What differs, and why"). Each
//! answers just what `../device.js` would, so the app above can't tell.

use super::kept_file::Kept;
use super::servers::{self, Request, SITE};
use serde_json::{Value, json};
use std::future::Future;
use std::pin::Pin;

/// An answer being worked out.
pub type Answer = Pin<Box<dyn Future<Output = Value>>>;

/// The app's answer to the call `name` with `args`, or nothing for a call
/// that `../device.js` or `../canvas.js` answers in the window. Asked when
/// the call is reached: calls start in the order they were made, and run to
/// their end whether or not anyone reads the answer.
pub fn answer(name: &str, args: &[Value]) -> Option<Answer> {
    match name {
        "api.call" => Some(Box::pin(ask(request(args)))),
        // A link someone is sent opens the website, not this window.
        "address.origin" => Some(Box::pin(async { SITE.into() })),
        // What is kept: the website's rules (`../kept.rs`) on the app's file.
        _ => {
            let kept = Kept::on_this_device().answer(name, args)?;
            Some(Box::pin(std::future::ready(kept)))
        }
    }
}

/// The request in `api.call`'s arguments: address, method, token, body.
fn request(args: &[Value]) -> Request {
    let text = |i: usize| args.get(i).and_then(Value::as_str).map(str::to_owned);
    Request {
        url: text(0).unwrap_or_default(),
        method: text(1).unwrap_or_default(),
        token: text(2),
        body: text(3),
    }
}

/// `{status, body}` as JSON, or status -1 when there was no answer.
async fn ask(request: Request) -> Value {
    let (status, body) = match servers::send(request).await {
        Some((status, body)) => (i64::from(status), body),
        None => (-1, String::new()),
    };
    json!({ "status": status, "body": body }).to_string().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_becomes_the_request_the_website_would_make() {
        let args = [
            json!("https://api.blue-eel.jimhillr.com/api/join"),
            json!("POST"),
            json!(null),
            json!("{}"),
        ];
        assert_eq!(
            request(&args),
            Request {
                url: "https://api.blue-eel.jimhillr.com/api/join".to_owned(),
                method: "POST".to_owned(),
                token: None,
                body: Some("{}".to_owned()),
            }
        );
    }

    #[test]
    fn the_window_answers_the_rest() {
        assert!(answer("api.call", &[]).is_some());
        assert!(answer("address.origin", &[]).is_some());
        assert!(answer("canvas.clear", &[]).is_none());
        assert!(answer("clock.now", &[]).is_none());
    }
}
