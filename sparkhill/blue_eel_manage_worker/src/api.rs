//! The management app's `/api/*` routes, kept free of the Workers runtime
//! so `cargo test` checks them natively. Every route but [`Route::Health`]
//! needs a signed-in adult; the Worker checks their Auth0 token, then
//! [`Access`] decides what they may do from `../authz/schema.zed`.

use auth_sdk_token_check::{Rejection, User};

use crate::access::{Access, Permissions};

/// The prefix the Worker runs for (`run_worker_first` in `wrangler.toml`).
/// Every other path is a static asset that never reaches the Worker.
pub const PREFIX: &str = "/api/";

/// What the 403 says. Auth0 signs in any adult with a jimhillr account, so
/// most people who reach this are simply not appointed yet.
pub const NOT_APPOINTED: &str =
    "only Blue Eel's admin and the domain experts they appoint may use this app";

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
        Self::error(rejection.status(), rejection.reason())
    }
}

/// What a request asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `GET /api/health`: the Worker is up. Needs no token.
    Health,
    /// `GET /api/me`: who the token belongs to and what they may do, if
    /// they may use the app at all.
    Me,
    /// A known path with the wrong method.
    WrongMethod,
    NotFound,
}

impl Route {
    /// Whether answering needs a signed-in user's token.
    #[must_use]
    pub fn needs_user(self) -> bool {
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

/// Answer `route`. For a route that needs a user, `user` is the result of
/// checking the request's token and `access` what the app's schema says.
#[must_use]
pub fn answer(route: Route, user: Result<User, Rejection>, access: &Access) -> ApiResponse {
    match route {
        Route::Health => ApiResponse::json(200, &serde_json::json!({ "status": "ok" })),
        Route::WrongMethod => ApiResponse::error(405, "use GET"),
        Route::NotFound => ApiResponse::error(404, "no such API route"),
        Route::Me => match user {
            Ok(user) => me(&user, access),
            Err(rejection) => ApiResponse::refused(rejection),
        },
    }
}

/// `/api/me` for a signed-in `user`: their ID and permissions when they may
/// use the app (`tune`), a 403 when they may not, and a 503 when the access
/// list couldn't be read, so a broken secret never looks like "no access".
fn me(user: &User, access: &Access) -> ApiResponse {
    match access.permissions(&user.sub) {
        Some(Permissions {
            tune: true,
            appoint,
        }) => ApiResponse::json(
            200,
            &serde_json::json!({ "sub": user.sub, "tune": true, "appoint": appoint }),
        ),
        Some(_) => ApiResponse::error(403, NOT_APPOINTED),
        None => ApiResponse::error(503, "the access list could not be read"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWNER: &str = "blue_eel:main#admin@user:auth0|owner";

    fn user(sub: &str) -> User {
        User {
            sub: sub.into(),
            email: None,
        }
    }

    #[test]
    fn routes_by_method_and_path() {
        assert_eq!(route("GET", "/api/me"), Route::Me);
        assert_eq!(route("HEAD", "/api/health"), Route::Health);
        assert_eq!(route("POST", "/api/me"), Route::WrongMethod);
        assert_eq!(route("GET", "/api/letters"), Route::NotFound);
        assert!(Route::Me.needs_user());
        assert!(!Route::Health.needs_user());
        assert!(!Route::NotFound.needs_user());
        assert!(is_api("/api/me") && is_api("/api") && !is_api("/apiary") && !is_api("/"));
    }

    #[test]
    fn the_admin_may_tune_and_appoint() {
        let response = answer(Route::Me, Ok(user("auth0|owner")), &Access::load(OWNER));
        assert_eq!(response.status, 200);
        assert_eq!(
            response.body,
            r#"{"appoint":true,"sub":"auth0|owner","tune":true}"#
        );
    }

    #[test]
    fn a_signed_in_adult_who_is_not_appointed_gets_403() {
        let response = answer(Route::Me, Ok(user("auth0|parent")), &Access::load(OWNER));
        assert_eq!(response.status, 403);
        assert!(response.body.contains(NOT_APPOINTED));
        assert!(!response.body.contains("auth0|"));
    }

    #[test]
    fn with_no_grants_nobody_gets_in() {
        let response = answer(Route::Me, Ok(user("auth0|owner")), &Access::load(""));
        assert_eq!(response.status, 403);
    }

    #[test]
    fn a_broken_access_list_is_a_503_not_a_quiet_no() {
        let broken = Access::load("blue_eel:main#tune@user:auth0|owner");
        let response = answer(Route::Me, Ok(user("auth0|owner")), &broken);
        assert_eq!(response.status, 503);
    }

    #[test]
    fn me_refuses_with_the_rejections_status_and_never_names_anyone() {
        for (rejection, status) in [
            (Rejection::NoToken, 401),
            (Rejection::BadSignature, 401),
            (Rejection::Expired, 401),
            (Rejection::KeysUnavailable, 503),
        ] {
            let response = answer(Route::Me, Err(rejection), &Access::load(OWNER));
            assert_eq!(response.status, status, "{rejection:?}");
            assert!(response.body.contains("\"error\""));
            assert!(!response.body.contains("sub"));
        }
    }

    #[test]
    fn health_and_errors_need_no_token() {
        let access = Access::load("");
        assert_eq!(
            answer(Route::Health, Err(Rejection::NoToken), &access).status,
            200
        );
        assert_eq!(
            answer(Route::WrongMethod, Err(Rejection::NoToken), &access).status,
            405
        );
        assert_eq!(
            answer(Route::NotFound, Err(Rejection::NoToken), &access).status,
            404
        );
    }
}
