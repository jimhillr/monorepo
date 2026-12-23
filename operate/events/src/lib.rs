//! `operate/events`: the event hub
//! ([operate decision 0004](../../docs/decisions/0004-event-hub.md)).
//!
//! A service that sees something happen calls [`publish`](crate::log::Log::publish)
//! over a service binding. The hub keeps the events in one ordered log for
//! 7 days and delivers each to every subscription that asked for its type,
//! signed by the Standard Webhooks rules, trying again for a day. A
//! subscriber that was away reads the same log from its place.
//!
//! - [`log`]: the log and each subscription's place in it. All the rules
//!   are here, over [`sql::Sql`], so `cargo test` runs them on real SQLite.
//! - [`retry`]: how long to wait after a failed delivery, and when to stop.
//! - [`report`]: what the hub says about itself, and its alerts.
//! - [`status`]: the status paths.
//!
//! The workers-rs glue (`glue`, `deliver`, `rpc`, `lab`) only builds for
//! wasm.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod log;
pub mod report;
pub mod retry;
pub mod sql;
pub mod status;

#[cfg(target_arch = "wasm32")]
mod deliver;
#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod lab;
#[cfg(target_arch = "wasm32")]
mod rpc;

use events_envelope::Subscription;

/// Every subscription in the repo when this was built (`build.rs`).
///
/// # Errors
///
/// Never for what `build.rs` wrote.
pub fn subscriptions() -> Result<Vec<Subscription>, String> {
    serde_json::from_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/subscriptions.json"
    )))
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests;
