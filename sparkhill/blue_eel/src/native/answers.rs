//! The device calls the native app answers in Rust instead of handing to
//! the window (sparkhill decision 0009, "What differs, and why"). Each
//! answers just what `../device.js` would, so the app above can't tell.

use super::kept_file::Kept;
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;

/// An answer being worked out.
pub type Answer = Pin<Box<dyn Future<Output = Value>>>;

/// The app's answer to the call `name` with `args`, or nothing for a call
/// that `../device.js` or `../canvas.js` answers in the window. Asked when
/// the call is reached: calls start in the order they were made, and run to
/// their end whether or not anyone reads the answer.
pub fn answer(name: &str, args: &[Value]) -> Option<Answer> {
    // What is kept: the website's rules (`../kept.rs`) on the app's file.
    let kept = Kept::on_this_device().answer(name, args)?;
    Some(Box::pin(std::future::ready(kept)))
}
