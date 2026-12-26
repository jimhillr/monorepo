//! What every answer carries and the rate limits in front of the signed-in
//! routes and the status paths. Plain Rust, so `cargo test` checks it.
//!
//! The signed-in routes need an Auth0 token, but checking one costs a
//! fetch of the tenant's keys (cached) and a signature check, and anyone
//! can send a forged one, so a per-IP limit holds them back before the
//! token is read (threat SPK-T16). The status paths need nothing at all,
//! and `/readyz` and `/healthz` read D1, so they get a tighter one (deploy
//! decision 0002 point 8). The limiter is told a hash of the address,
//! never the address itself ([`ip_of`]).

use pay_gate::client::Client;

use crate::api::{ApiResponse, Route};

/// A rate limiter: whether one more call under `key` is allowed now.
#[allow(async_fn_in_trait)] // Only this crate implements it, on one thread.
pub trait Limiter {
    /// `Some(true)` to go ahead, `Some(false)` when the limit is reached,
    /// `None` when the limiter couldn't answer.
    async fn allow(&self, key: &str) -> Option<bool>;
}

/// The per-sender limiter key for the address `ip`: the SHA-256 of
/// `pay_gate`'s key for that sender, so every limit counts a sender the same
/// way and the address itself goes nowhere.
#[must_use]
pub fn ip_of(ip: &str) -> String {
    format!(
        "ip:{}",
        crate::guardians::check::hash(Client::of(Some(ip)).limiter_key())
    )
}

/// Headers on every answer the Worker writes (security rule 3). It answers
/// JSON and plain text only, never a page, so nothing may run in, load
/// from or frame it.
pub const SECURITY_HEADERS: [(&str, &str); 5] = [
    (
        "content-security-policy",
        "default-src 'none'; frame-ancestors 'none'",
    ),
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "no-referrer"),
    ("x-frame-options", "DENY"),
    ("strict-transport-security", "max-age=31536000"),
];

/// The binding for the signed-in routes' per-IP limit, in `wrangler.toml`.
pub const ADULT_LIMITER: &str = "ADULT_IP_LIMITER";

/// The binding for the status paths' per-IP limit, in `wrangler.toml`.
pub const STATUS_LIMITER: &str = "STATUS_IP_LIMITER";

/// Calls one IP address may make to the signed-in routes in a minute: an
/// expert paging through letters or a guardian's few calls, with room for
/// a household or a school behind one address.
pub const PER_IP_SIGNED_IN: u32 = 120;

/// Calls one IP address may make to the status paths in a minute: the
/// deploy's check and the watchdog need a handful.
pub const PER_IP_STATUS: u32 = 30;

/// What a refused caller is told.
pub const TOO_MANY: &str = "too many calls from this address; wait a minute and try again";

/// Whether `route` needs a signed-in adult's token (the experts' and the
/// admin's routes, guardian mode and learner sessions), and so sits
/// behind [`ADULT_LIMITER`]. Preflights carry no token and are not
/// counted.
#[must_use]
pub fn signed_in(route: Route) -> bool {
    route.needs_user()
        || matches!(
            route,
            Route::LearnerSession | Route::CallerFlags | Route::Deletion
        )
}

/// Checks one more call from `ip` against `limiter`. `None` lets it
/// through; otherwise the answer to send instead. A request with no
/// address (only local `wrangler dev`) isn't counted. When `fail_open`,
/// a limiter that can't answer lets the call through (the status paths,
/// which must not fail because the limiter did); otherwise it refuses
/// rather than let a flood through.
pub async fn limit<L: Limiter>(
    limiter: &L,
    ip: Option<&str>,
    fail_open: bool,
) -> Option<ApiResponse> {
    let ip = ip.filter(|ip| !ip.trim().is_empty())?;
    match limiter.allow(&ip_of(ip)).await {
        Some(true) => None,
        Some(false) => Some(ApiResponse::error(429, TOO_MANY)),
        None if fail_open => None,
        None => Some(ApiResponse::error(503, "try again in a minute")),
    }
}

#[cfg(test)]
mod tests;
