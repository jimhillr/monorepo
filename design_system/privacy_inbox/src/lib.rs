//! `design_system/privacy_inbox`: the Email Worker behind
//! `privacy@jimhillr.com` ([design_system decision
//! 0005](../../docs/decisions/0005-privacy-inbox.md)).
//!
//! Jim, 2026-12-23: "I don't really want things going to my personal email
//! since I would mostly ignore it in that context. I think logging it to a
//! long term storage and surfacing it in pane as a human task is the way
//! to go." So each message to `privacy@` is kept in this Worker's own D1
//! database, answered at once with how to do it yourself, and listed in
//! pane as a human task due 30 days after it came, until Jim marks it
//! answered.
//!
//! This module and its children are the pure part, checked natively by
//! `cargo test`: reading a message ([`mail`]), deciding whether to answer
//! it, writing the answer ([`reply`]) and the rules for keeping it
//! ([`store`]). The workers-rs glue (`glue`, `rpc`) only builds for wasm.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod dates;
pub mod mail;
pub mod reply;
pub mod store;

#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod rpc;

/// The one address this Worker answers for. The routing rule in
/// `infra/src/stacks/email_routing.rs` sends it only this address.
pub const ADDRESS: &str = "privacy@jimhillr.com";

/// The name shown beside [`ADDRESS`] (standards/docs/email.md EML-101).
pub const FROM_NAME: &str = "jimhillr privacy";

/// The days a person has to answer, the promise in the privacy policy
/// (design_system/docs/privacy/policy.md: "a person answers the rest
/// within 30 days").
pub const ANSWER_DAYS: u64 = 30;

/// Seconds in a day.
pub const DAY: u64 = 24 * 3600;

/// The `/version.json` and `/infoz` body (deploy decision 0002).
pub fn version_json(var: impl Fn(&str) -> Option<String>) -> String {
    let field = |name: &str| serde_json::Value::String(var(name).unwrap_or_default());
    serde_json::json!({
        "project": field("DEPLOY_PROJECT"),
        "commit": field("DEPLOY_COMMIT"),
        "deployed_at": field("DEPLOY_TIME"),
        "run": field("DEPLOY_RUN"),
    })
    .to_string()
}

#[cfg(test)]
mod tests;
