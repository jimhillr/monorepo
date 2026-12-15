//! Rate limits on Blue Eel's learner routes (threat SPK-T9 in
//! `../docs/threat.toml`). The routes need no account, only a learner's
//! key, so anyone can script them. Two Workers rate limiting bindings
//! (free on every plan) hold them back before anything is read:
//!
//! - **Per key:** one learner's device sends at most [`PER_KEY`] calls a
//!   minute, plenty for a child finishing a tracing every few seconds.
//! - **Per IP address:** made-up keys are free to make, so one address
//!   sends at most [`PER_IP`] calls a minute, enough for a classroom of
//!   tablets behind one school router.
//!
//! The limiter is told the learner's ID (already a hash of the key) and a
//! hash of the address, never the address itself. Cloudflare counts per
//! location, so the limits are rough by design; they stop a flood, not a
//! careful attacker, and `product_db`'s daily write budget still caps
//! what any flood can cost.

use sha2::{Digest, Sha256};

use super::check::hex;
use crate::api::ApiResponse;

/// The binding for the per-key limit, in `wrangler.toml`.
pub const KEY_LIMITER: &str = "LEARNER_KEY_LIMITER";

/// The binding for the per-IP limit, in `wrangler.toml`.
pub const IP_LIMITER: &str = "LEARNER_IP_LIMITER";

/// Calls one learner's key may make in [`PERIOD`] seconds.
pub const PER_KEY: u32 = 30;

/// Calls one IP address may make in [`PERIOD`] seconds.
pub const PER_IP: u32 = 300;

/// The window both limits count over. Cloudflare allows 10 or 60.
pub const PERIOD: u32 = 60;

/// What Blue Eel is told when a limit is reached.
pub const TOO_MANY: &str = "too many tries from this device; wait a minute and try again";

/// A rate limiter: whether one more call under `key` is allowed now.
#[allow(async_fn_in_trait)] // Only this crate implements it, on one thread.
pub trait Limiter {
    /// `Some(true)` to go ahead, `Some(false)` when the limit is reached,
    /// `None` when the limiter couldn't answer.
    async fn allow(&self, key: &str) -> Option<bool>;
}

/// The per-key limiter's key for the learner `learner` (their hashed ID).
#[must_use]
pub fn key_of(learner: &str) -> String {
    format!("key:{learner}")
}

/// The per-IP limiter's key for the address `ip`: its SHA-256, so the
/// address itself goes nowhere.
#[must_use]
pub fn ip_of(ip: &str) -> String {
    format!("ip:{}", hex(&Sha256::digest(ip.trim().as_bytes())))
}

/// Checks the address `ip` (when the request has one) and then the
/// learner `learner` (when the key was well formed). `None` lets the call
/// through; otherwise the answer to send instead. A limiter that can't
/// answer refuses rather than letting a flood through.
pub async fn check<K: Limiter, I: Limiter>(
    by_key: &K,
    by_ip: &I,
    learner: Option<&str>,
    ip: Option<&str>,
) -> Option<ApiResponse> {
    if let Some(ip) = ip.filter(|ip| !ip.trim().is_empty()) {
        match by_ip.allow(&ip_of(ip)).await {
            Some(true) => {}
            Some(false) => return Some(ApiResponse::error(429, TOO_MANY)),
            None => return Some(unknown()),
        }
    }
    if let Some(learner) = learner {
        match by_key.allow(&key_of(learner)).await {
            Some(true) => {}
            Some(false) => return Some(ApiResponse::error(429, TOO_MANY)),
            None => return Some(unknown()),
        }
    }
    None
}

fn unknown() -> ApiResponse {
    ApiResponse::error(503, "sharing could not be read; try again in a minute")
}

#[cfg(test)]
mod tests;
