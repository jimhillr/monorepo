//! What every answer carries and the rate limits in front of the signed-in
//! routes and the status paths. Plain Rust, so `cargo test` checks it.
//!
//! The learner routes, which need no account, have their own per-key and
//! per-IP limits in [`crate::learners::limit`] (threat SPK-T9). The rest
//! need an Auth0 token, but checking one costs a fetch of the tenant's keys
//! (cached) and a signature check, and anyone can send a forged one, so a
//! per-IP limit holds them back before the token is read (threat SPK-T16).
//! The status paths need nothing at all, and `/readyz` and `/healthz` read
//! D1, so they get a tighter one (deploy decision 0002 point 8).

use crate::api::{ApiResponse, Route};
use crate::learners::limit::{Limiter, ip_of};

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
    route.needs_user() || route == Route::LearnerSession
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
