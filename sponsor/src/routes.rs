//! Which page a request asks for. Plain Rust, so the routing is tested.

/// A route the Worker answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Index,
    /// `/<app>`; the id is checked against the catalog later.
    App(String),
    Thanks(String),
    Go,
    /// `/livez`, `/healthz`, `/startupz`: the Worker answers.
    Health,
    /// `/readyz`: live, or degraded ([`readyz`]).
    Ready,
    LlmsTxt,
    /// `/sitemap.xml`: every page search engines may list (WEB-105).
    Sitemap,
    /// `/privacy`: what we keep, what Stripe keeps and how to ask.
    Privacy,
    /// A known path with the wrong method.
    MethodNotAllowed,
    NotFound,
}

/// Picks the route for a method and path. `HEAD` reads like `GET`.
#[must_use]
pub fn route(method: &str, path: &str) -> Route {
    let get = matches!(method, "GET" | "HEAD");
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    match (get, method, segments.as_slice()) {
        (_, "POST", ["go"]) => Route::Go,
        (true, _, ["go"]) | (false, _, _) => Route::MethodNotAllowed,
        (true, _, [""]) => Route::Index,
        (true, _, ["livez" | "healthz" | "startupz"]) => Route::Health,
        (true, _, ["readyz"]) => Route::Ready,
        (true, _, ["llms.txt"]) => Route::LlmsTxt,
        (true, _, ["sitemap.xml"]) => Route::Sitemap,
        (true, _, ["privacy"]) => Route::Privacy,
        (true, _, [app]) if is_slug(app) => Route::App((*app).to_owned()),
        (true, _, [app, "thanks"]) if is_slug(app) => Route::Thanks((*app).to_owned()),
        _ => Route::NotFound,
    }
}

/// The status and body of `/readyz`: `live`, or `degraded` when the Stripe seat
/// is on without a usable key, so every sponsor sees "opens soon". It never
/// says why: that would hand an attacker a clue (Jim, 2026-12-28). The reason
/// is in the Worker's logs ([`crate::key::KeyProblem::log_line`]).
#[must_use]
pub fn readyz(stripe_on: bool, key_usable: bool) -> (u16, &'static str) {
    if stripe_on && !key_usable {
        (503, "degraded\n")
    } else {
        (200, "live\n")
    }
}

fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 40
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Headers on every answer (security rule 3). The CSP lets the form post
/// to us and follow the redirect to Stripe's checkout, and nothing else.
pub const SECURITY_HEADERS: [(&str, &str); 5] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; style-src 'self'; img-src 'self'; form-action 'self' https://checkout.stripe.com; base-uri 'none'; frame-ancestors 'none'",
    ),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Frame-Options", "DENY"),
    ("Strict-Transport-Security", "max-age=31536000"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key::portal_key;

    #[test]
    fn routes() {
        assert_eq!(route("GET", "/"), Route::Index);
        assert_eq!(route("HEAD", "/"), Route::Index);
        assert_eq!(route("GET", "/bear-down"), Route::App("bear-down".into()));
        assert_eq!(route("GET", "/bear-down/"), Route::App("bear-down".into()));
        assert_eq!(
            route("GET", "/bear-down/thanks"),
            Route::Thanks("bear-down".into())
        );
        assert_eq!(route("POST", "/go"), Route::Go);
        assert_eq!(route("GET", "/go"), Route::MethodNotAllowed);
        assert_eq!(route("POST", "/bear-down"), Route::MethodNotAllowed);
        assert_eq!(route("GET", "/livez"), Route::Health);
        assert_eq!(route("GET", "/healthz"), Route::Health);
        assert_eq!(route("GET", "/startupz"), Route::Health);
        assert_eq!(route("GET", "/readyz"), Route::Ready);
        assert_eq!(route("HEAD", "/readyz"), Route::Ready);
        assert_eq!(route("POST", "/readyz"), Route::MethodNotAllowed);
        assert_eq!(route("GET", "/llms.txt"), Route::LlmsTxt);
        assert_eq!(route("GET", "/sitemap.xml"), Route::Sitemap);
        assert_eq!(route("POST", "/sitemap.xml"), Route::MethodNotAllowed);
        assert_eq!(route("GET", "/privacy"), Route::Privacy);
        assert_eq!(route("HEAD", "/privacy/"), Route::Privacy);
        assert_eq!(route("POST", "/privacy"), Route::MethodNotAllowed);
        assert_eq!(route("GET", "/Bear"), Route::NotFound);
        assert_eq!(route("GET", "/a/b/c"), Route::NotFound);
    }

    fn ready(stripe_on: bool, raw: Option<&str>) -> (u16, &'static str) {
        readyz(stripe_on, portal_key(raw.map(Into::into)).is_ok())
    }

    const UNUSABLE: [Option<&str>; 3] = [
        None,
        Some("jimhillr-unset-STRIPE_PORTAL_KEY"),
        Some("sk_live_abc123"),
    ];

    #[test]
    fn live_with_a_usable_key() {
        for raw in ["rk_test_abc123", "rk_live_abc123"] {
            assert_eq!(ready(true, Some(raw)), (200, "live\n"));
        }
    }

    #[test]
    fn degraded_without_a_usable_key_and_never_says_why() {
        for raw in UNUSABLE {
            assert_eq!(ready(true, raw), (503, "degraded\n"), "{raw:?}");
        }
    }

    #[test]
    fn live_without_a_key_while_the_seat_is_off() {
        for raw in UNUSABLE {
            assert_eq!(ready(false, raw), (200, "live\n"), "{raw:?}");
        }
    }

    #[test]
    fn csp_allows_only_us_and_stripe_checkout() {
        let csp = SECURITY_HEADERS[0].1;
        assert!(csp.contains("default-src 'none'"));
        assert!(csp.contains("form-action 'self' https://checkout.stripe.com"));
        assert!(!csp.contains("script-src"));
    }
}
