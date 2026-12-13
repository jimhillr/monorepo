//! Which answer a request asks for. Plain Rust, so the routing is tested.

/// A route the Worker answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `GET /live/scoreboard.json`, the `bear-down-live/1` file, open only
    /// while `LEGACY_OPEN` is `true` (the move to the site pass).
    Scoreboard,
    /// `GET /v1/live/scoreboard.json`: the same file, for a valid site pass
    /// only (cost decision 0005).
    PassedScoreboard,
    /// `POST /v1/pass`: a Turnstile token in, a 15-minute site pass out.
    Pass,
    /// `GET /v1/record/entries.jsonl`: every build's published odds, as
    /// JSON Lines (BEAR-016, Bear Down decision 0016). Open, like the
    /// guides it copies, and cached for five minutes.
    Record,
    /// `/livez`, `/readyz`, `/healthz`, `/startupz`.
    Health,
    /// `/infoz`: what the Worker is and which seat it polls; cacheable.
    Info,
    /// `/version.json` (deploy/AGENTS.md).
    Version,
    /// A CORS preflight for the scoreboard or the pass.
    Preflight,
    MethodNotAllowed,
    NotFound,
}

/// Picks the route for a method and path. `HEAD` reads like `GET`.
#[must_use]
pub fn route(method: &str, path: &str) -> Route {
    let known = matches!(
        path,
        "/live/scoreboard.json"
            | "/v1/record/entries.jsonl"
            | "/v1/live/scoreboard.json"
            | "/v1/pass"
            | "/livez"
            | "/readyz"
            | "/healthz"
            | "/startupz"
            | "/infoz"
            | "/version.json"
    );
    match (method, path) {
        ("OPTIONS", "/live/scoreboard.json" | "/v1/live/scoreboard.json" | "/v1/pass") => {
            Route::Preflight
        }
        ("GET" | "HEAD", "/v1/live/scoreboard.json") => Route::PassedScoreboard,
        ("POST", "/v1/pass") => Route::Pass,
        ("GET" | "HEAD", "/v1/record/entries.jsonl") => Route::Record,
        ("GET" | "HEAD", "/live/scoreboard.json") => Route::Scoreboard,
        ("GET" | "HEAD", "/livez" | "/readyz" | "/healthz" | "/startupz") => Route::Health,
        ("GET" | "HEAD", "/infoz") => Route::Info,
        ("GET" | "HEAD", "/version.json") => Route::Version,
        _ if known => Route::MethodNotAllowed,
        _ => Route::NotFound,
    }
}

/// Headers on every answer (security rule 3). The scoreboard is data, never
/// a page, so nothing may run or frame it.
pub const SECURITY_HEADERS: [(&str, &str); 5] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    ),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Frame-Options", "DENY"),
    ("Strict-Transport-Security", "max-age=31536000"),
];

/// The `Access-Control-Allow-Origin` for a request's `Origin`: only the
/// page's own origin may read the file from a browser.
#[must_use]
pub fn allow_origin<'a>(origin: Option<&str>, allowed: &'a str) -> Option<&'a str> {
    origin.filter(|o| *o == allowed).map(|_| allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes() {
        assert_eq!(route("GET", "/live/scoreboard.json"), Route::Scoreboard);
        assert_eq!(route("HEAD", "/live/scoreboard.json"), Route::Scoreboard);
        assert_eq!(route("OPTIONS", "/live/scoreboard.json"), Route::Preflight);
        assert_eq!(
            route("POST", "/live/scoreboard.json"),
            Route::MethodNotAllowed
        );
        for health in ["/livez", "/readyz", "/healthz", "/startupz"] {
            assert_eq!(route("GET", health), Route::Health);
        }
        assert_eq!(route("GET", "/infoz"), Route::Info);
        assert_eq!(route("GET", "/version.json"), Route::Version);
        assert_eq!(
            route("GET", "/v1/live/scoreboard.json"),
            Route::PassedScoreboard
        );
        assert_eq!(route("POST", "/v1/pass"), Route::Pass);
        assert_eq!(route("GET", "/v1/pass"), Route::MethodNotAllowed);
        assert_eq!(route("OPTIONS", "/v1/pass"), Route::Preflight);
        assert_eq!(route("GET", "/v1/record/entries.jsonl"), Route::Record);
        assert_eq!(route("HEAD", "/v1/record/entries.jsonl"), Route::Record);
        assert_eq!(
            route("POST", "/v1/record/entries.jsonl"),
            Route::MethodNotAllowed
        );
        assert_eq!(route("GET", "/"), Route::NotFound);
        assert_eq!(route("GET", "/live/scoreboard.json/x"), Route::NotFound);
    }

    #[test]
    fn only_the_page_may_read_it_from_a_browser() {
        let page = "https://bear-down.jimhillr.com";
        assert_eq!(allow_origin(Some(page), page), Some(page));
        assert_eq!(allow_origin(Some("https://evil.example"), page), None);
        assert_eq!(allow_origin(None, page), None);
    }
}
