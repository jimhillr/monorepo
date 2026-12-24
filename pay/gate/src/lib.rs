//! `pay_gate`: who may call a product API
//! ([cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md),
//! [plan](../../../cost/docs/plans/2026-12-product-api-access.md#the-site-pass)).
//!
//! - [`pass`]: the site pass, `v1.<payload>.<tag>`, an HMAC-SHA-256 tag over
//!   `{v, aud, scope, exp, id, cb}` with a 15-minute expiry, checked against the
//!   current and the previous key in constant time. It works only for the
//!   client that got it (`cb`, a keyed hash of its address).
//! - [`client`]: who a caller is, an IPv4 address or an IPv6 /64, for
//!   these limits and for a Worker's own rate-limit bindings.
//! - [`limits`]: how many reads and passes one client may have, counted in
//!   memory under a daily random salt, with no address kept.
//! - [`turnstile`]: the `siteverify` request body and the checks on its
//!   answer (success, the site's hostname, the `api-pass` action), with a
//!   fake answer for tests.
//! - [`answer`]: the JSON bodies a gated API sends (`site_only`, a pass).
//! - [`bearer`] and [`origin_is`]: reading the request. `Origin` is only a
//!   first filter: any script can set it.
//!
//! No I/O and no runtime: the caller's Worker does the `fetch`, the clock
//! and the random bytes, so everything here is tested natively and builds
//! for `wasm32-unknown-unknown`.

pub mod answer;
pub mod client;
pub mod limits;
pub mod pass;
pub mod turnstile;

/// The token in an `Authorization: Bearer <token>` header, if that is what
/// the header holds.
#[must_use]
pub fn bearer(header: Option<&str>) -> Option<&str> {
    let value = header?.trim();
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && !token.is_empty()).then_some(token)
}

/// Whether a request's `Origin` is `https://<site_host>`: the first filter
/// before a pass is minted, never the guard.
#[must_use]
pub fn origin_is(origin: Option<&str>, site_host: &str) -> bool {
    origin
        .and_then(|o| o.strip_prefix("https://"))
        .is_some_and(|host| !site_host.is_empty() && host == site_host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_bearer_token() {
        assert_eq!(bearer(Some("Bearer v1.a.b")), Some("v1.a.b"));
        assert_eq!(bearer(Some("bearer  v1.a.b ")), Some("v1.a.b"));
        assert_eq!(bearer(Some("Basic abc")), None);
        assert_eq!(bearer(Some("Bearer ")), None);
        assert_eq!(bearer(None), None);
    }

    #[test]
    fn only_the_sites_own_origin_passes_the_first_filter() {
        let site = "bear-down.jimhillr.com";
        assert!(origin_is(Some("https://bear-down.jimhillr.com"), site));
        assert!(!origin_is(Some("http://bear-down.jimhillr.com"), site));
        assert!(!origin_is(
            Some("https://bear-down.jimhillr.com.evil.example"),
            site
        ));
        assert!(!origin_is(Some("https://evil.example"), site));
        assert!(!origin_is(None, site));
        assert!(!origin_is(Some("https://"), ""));
    }
}
