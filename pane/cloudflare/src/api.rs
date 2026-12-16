//! pane's `/api/*` routes, kept free of the Workers runtime so `cargo test`
//! checks them natively. With `run_worker_first = true`, Cloudflare Access
//! verification gates every route before [`route`] runs.

/// The prefix for JSON API routes handled after Cloudflare Access
/// verification (while `run_worker_first = true` routes all requests through
/// the Worker first).
pub const PREFIX: &str = "/api/";

/// An HTTP response, before it is turned into a `worker::Response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiResponse {
    pub status: u16,
    /// A JSON body.
    pub body: String,
}

impl ApiResponse {
    fn json(status: u16, body: &str) -> Self {
        Self {
            status,
            body: body.to_string(),
        }
    }

    #[must_use]
    pub fn error(status: u16, message: &str) -> Self {
        Self {
            status,
            body: serde_json::json!({ "error": message }).to_string(),
        }
    }
}

/// Whether `path` is a JSON API route answered by [`route`] rather than a
/// static asset served from `ASSETS` after Access verification.
pub fn is_api(path: &str) -> bool {
    path.starts_with(PREFIX) || path == "/api"
}

/// Answer one `/api/*` request. `method` is the upper-case HTTP method.
pub fn route(method: &str, path: &str) -> ApiResponse {
    match path {
        "/api/health" => match method {
            "GET" | "HEAD" => ApiResponse::json(200, "{\"status\":\"ok\"}"),
            _ => ApiResponse::error(405, "use GET"),
        },
        _ => ApiResponse::error(404, "no such API route"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_answers_ok() {
        let response = route("GET", "/api/health");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, "{\"status\":\"ok\"}");
        assert_eq!(route("HEAD", "/api/health").status, 200);
    }

    #[test]
    fn health_refuses_writes() {
        for method in ["POST", "PUT", "DELETE", "PATCH"] {
            let response = route(method, "/api/health");
            assert_eq!(response.status, 405, "{method}");
            assert_eq!(response.body, "{\"error\":\"use GET\"}");
        }
    }

    #[test]
    fn unknown_routes_are_json_404s() {
        for path in ["/api/", "/api", "/api/nope", "/api/health/extra"] {
            let response = route("GET", path);
            assert_eq!(response.status, 404, "{path}");
            assert_eq!(response.body, "{\"error\":\"no such API route\"}");
        }
    }

    #[test]
    fn only_api_paths_reach_the_worker() {
        assert!(is_api("/api/health"));
        assert!(is_api("/api"));
        assert!(!is_api("/"));
        assert!(!is_api("/apis"));
        assert!(!is_api("/data/snapshot.json"));
        assert!(!is_api("/projects/pane"));
    }
}
