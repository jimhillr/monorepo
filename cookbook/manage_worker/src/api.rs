//! The management app's `/api/*` routes, kept free of the Workers runtime so
//! `cargo test` checks them natively. Every route but [`Route::Health`]
//! needs a curator's token; the Worker checks it before calling a route.

use auth_sdk_token_check::Rejection;

/// A curator: someone whose token holds [`PERMISSION`].
pub use auth_sdk_token_check::User as Curator;

/// The prefix the Worker runs for (`run_worker_first` in `wrangler.toml`).
/// Every other path is a static asset that never reaches the Worker.
pub const PREFIX: &str = "/api/";

/// The permission every route but health needs (the `cookbook-manager`
/// role in Auth0).
pub const PERMISSION: &str = "manage:cookbook";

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
