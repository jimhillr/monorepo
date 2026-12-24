//! The management app's `/api/*` routes, kept free of the Workers runtime so
//! `cargo test` checks them natively. Every route but [`Route::Health`]
//! needs a curator's token; the Worker checks it before calling a route.

use auth_sdk_token_check::{Policy, Rejection};

/// A curator: someone whose token holds [`PERMISSION`].
pub use auth_sdk_token_check::User as Curator;

/// The prefix the Worker runs for (`run_worker_first` in `wrangler.toml`).
/// Every other path is a static asset that never reaches the Worker.
pub const PREFIX: &str = "/api/";

/// The permission every route but health needs (the `cookbook-manager`
/// role in Auth0).
pub const PERMISSION: &str = "manage:cookbook";

/// What a token must say to be a curator's: from `issuer`, for `audience`,
/// and holding [`PERMISSION`].
#[must_use]
pub fn policy(issuer: String, audience: String) -> Policy {
    Policy {
        issuer,
        audience,
        permission: Some(PERMISSION.to_string()),
    }
}

/// An HTTP response, before it is turned into a `worker::Response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiResponse {
    pub status: u16,
    /// A JSON body.
    pub body: String,
}

impl ApiResponse {
    fn json(status: u16, body: &serde_json::Value) -> Self {
        Self {
            status,
            body: body.to_string(),
        }
    }

    fn error(status: u16, message: &str) -> Self {
        Self::json(status, &serde_json::json!({ "error": message }))
    }

    /// The answer to a request whose token was refused.
    #[must_use]
    pub fn refused(rejection: Rejection) -> Self {
        let reason = match rejection {
            Rejection::NoPermission => "only the cookbook curators may use this app",
            other => other.reason(),
        };
        Self::error(rejection.status(), reason)
    }
}

/// Which site's browser is calling, from the request's `Origin` header. The
/// token, not this, decides who gets in; it only keeps other sites' pages
/// from reading answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller<'a> {
    /// No `Origin`: this Worker's own pages reading, or not a browser.
    NoOrigin,
    /// One of the `allowed` origins, which gets [`cors_headers`].
    Cookbook(&'a str),
    /// A browser on any other site: refused.
    OtherSite,
}

/// Who sent `origin`, given the space-separated `allowed` origins
/// (`COOKBOOK_ORIGINS` in `wrangler.toml`).
#[must_use]
pub fn caller<'a>(origin: Option<&'a str>, allowed: &str) -> Caller<'a> {
    match origin {
        None => Caller::NoOrigin,
        Some(origin) if allowed.split_whitespace().any(|a| a == origin) => Caller::Cookbook(origin),
        Some(_) => Caller::OtherSite,
    }
}

/// The headers that let a page on `origin` read an answer and send its token.
#[must_use]
pub fn cors_headers(origin: &str) -> [(&'static str, &str); 5] {
    [
        ("access-control-allow-origin", origin),
        ("access-control-allow-methods", "GET"),
        ("access-control-allow-headers", "authorization"),
        ("access-control-max-age", "600"),
        ("vary", "origin"),
    ]
}

/// The answer to a browser on a site that isn't Cookbook.
#[must_use]
pub fn other_site() -> ApiResponse {
    ApiResponse::error(403, "only Cookbook may call this")
}

/// What a request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `GET /api/health`: the Worker is up. Needs no token.
    Health,
    /// `GET /api/me`: who the token belongs to, if they are a curator.
    Me,
    /// A known path with the wrong method.
    WrongMethod,
    NotFound,
}

impl Route {
    /// Whether answering needs a curator's token.
    #[must_use]
    pub fn needs_curator(self) -> bool {
        matches!(self, Route::Me)
    }
}

/// Whether `path` is one the Worker answers rather than the static assets.
#[must_use]
pub fn is_api(path: &str) -> bool {
    path.starts_with(PREFIX) || path == "/api"
}

/// Which route `method` (upper case) and `path` ask for.
#[must_use]
pub fn route(method: &str, path: &str) -> Route {
    let read = matches!(method, "GET" | "HEAD");
    match path {
        "/api/health" if read => Route::Health,
        "/api/me" if read => Route::Me,
        "/api/health" | "/api/me" => Route::WrongMethod,
        _ => Route::NotFound,
    }
}

/// Answer `route`. For a route that needs a curator, `curator` is the result
/// of checking the request's token.
#[must_use]
pub fn answer(route: Route, curator: Result<Curator, Rejection>) -> ApiResponse {
    match route {
        Route::Health => ApiResponse::json(200, &serde_json::json!({ "status": "ok" })),
        Route::WrongMethod => ApiResponse::error(405, "use GET"),
        Route::NotFound => ApiResponse::error(404, "no such API route"),
        Route::Me => match curator {
            Ok(curator) => ApiResponse::json(200, &serde_json::json!({ "sub": curator.sub })),
            Err(rejection) => ApiResponse::refused(rejection),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth_sdk_token_check::{LEEWAY_SECONDS, token};
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use serde_json::{Value, json};

    const NOW: u64 = 1_800_000_000;

    fn curator() -> Result<Curator, Rejection> {
        Ok(Curator {
            sub: "auth0|curator".into(),
            email: None,
        })
    }

    #[test]
    fn routes_by_method_and_path() {
        assert_eq!(route("GET", "/api/me"), Route::Me);
        assert_eq!(route("HEAD", "/api/health"), Route::Health);
        assert_eq!(route("POST", "/api/me"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/recipes"), Route::NotFound);
        assert!(Route::Me.needs_curator());
        assert!(!Route::Health.needs_curator());
        assert!(is_api("/api/me") && is_api("/api") && !is_api("/apiary") && !is_api("/"));
    }

    #[test]
    fn only_cookbooks_exact_origin_may_call_from_another_site() {
        let allowed = "https://cookbook.jimhillr.com http://127.0.0.1:8080";
        assert_eq!(caller(None, allowed), Caller::NoOrigin);
        assert_eq!(
            caller(Some("https://cookbook.jimhillr.com"), allowed),
            Caller::Cookbook("https://cookbook.jimhillr.com")
        );
        for origin in [
            "https://evil.example",
            "https://cookbook.jimhillr.com.evil.example",
            "http://cookbook.jimhillr.com",
            "null",
            "",
        ] {
            assert_eq!(caller(Some(origin), allowed), Caller::OtherSite, "{origin}");
        }
        assert_eq!(
            caller(Some("https://cookbook.jimhillr.com"), ""),
            Caller::OtherSite,
            "no setting allows nobody"
        );
        assert_eq!(other_site().status, 403);
    }

    #[test]
    fn me_names_the_curator() {
        let response = answer(Route::Me, curator());
        assert_eq!(response.status, 200);
        assert_eq!(response.body, r#"{"sub":"auth0|curator"}"#);
    }

    #[test]
    fn me_refuses_with_the_rejections_status_and_never_names_anyone() {
        for (rejection, status) in [
            (Rejection::NoToken, 401),
            (Rejection::BadSignature, 401),
            (Rejection::NoPermission, 403),
            (Rejection::KeysUnavailable, 503),
        ] {
            let response = answer(Route::Me, Err(rejection));
            assert_eq!(response.status, status, "{rejection:?}");
            assert!(response.body.contains("\"error\""));
            assert!(!response.body.contains("sub"));
        }
        // The shared check words a missing permission for any app; this one
        // names its curators.
        assert!(
            answer(Route::Me, Err(Rejection::NoPermission))
                .body
                .contains("only the cookbook curators")
        );
    }

    /// The claims of a curator's token, with `key` set to `value`.
    fn claims_with(key: &str, value: Value) -> Value {
        let mut claims = json!({
            "iss": "https://tenant.example/",
            "sub": "auth0|curator",
            "aud": ["https://manage.example/api"],
            "exp": NOW + 3600,
            "permissions": [PERMISSION],
        });
        claims[key] = value;
        claims
    }

    /// What `/api/me` answers to a token with `claims`, checked against the
    /// Worker's own [`policy`]. The signature counts as good: WebCrypto
    /// checks it in the Worker, and `tests/e2e.rs` covers that.
    fn me_with(claims: &Value) -> ApiResponse {
        let part = |value: &Value| URL_SAFE_NO_PAD.encode(value.to_string());
        let token = format!(
            "{}.{}.{}",
            part(&json!({"alg": "RS256", "kid": "k1"})),
            part(claims),
            URL_SAFE_NO_PAD.encode("signature")
        );
        let policy = policy(
            "https://tenant.example/".into(),
            "https://manage.example/api".into(),
        );
        let checked = token::parse(&token)
            .and_then(|unverified| unverified.verified(true))
            .and_then(|verified| verified.check(&policy, NOW));
        answer(Route::Me, checked)
    }

    #[test]
    fn a_token_breaking_any_curator_rule_is_refused() {
        // The token every case below breaks in one way is let in.
        let good = me_with(&claims_with("sub", json!("auth0|curator")));
        assert_eq!(good.status, 200, "{}", good.body);

        for (key, value, status, reason) in [
            ("iss", json!("https://evil.example/"), 401, "another issuer"),
            (
                "aud",
                json!("https://other.example/api"),
                401,
                "another API",
            ),
            ("exp", json!(NOW - LEEWAY_SECONDS), 401, "expired"),
            ("nbf", json!(NOW + LEEWAY_SECONDS + 1), 401, "not valid yet"),
            (
                "permissions",
                json!(["read:cookbook"]),
                403,
                "only the cookbook curators",
            ),
            ("permissions", json!([]), 403, "only the cookbook curators"),
        ] {
            let response = me_with(&claims_with(key, value.clone()));
            assert_eq!(response.status, status, "{key} = {value}");
            assert!(response.body.contains(reason), "{}", response.body);
        }
    }

    #[test]
    fn health_and_errors_need_no_token() {
        let refused = Err(Rejection::NoToken);
        assert_eq!(answer(Route::Health, refused).status, 200);
        assert_eq!(
            answer(Route::WrongMethod, Err(Rejection::NoToken)).status,
            405
        );
        assert_eq!(answer(Route::NotFound, Err(Rejection::NoToken)).status, 404);
    }
}
