//! pane's `/api/*` routes, kept free of the Workers runtime so `cargo test`
//! checks them natively. With `run_worker_first = true`, Cloudflare Access
//! verification gates every route before [`route`] runs.
//!
//! `/api/v1/*` is pane's read-only API for people and agents (pane decision
//! 0003): `GET` only, JSON only, nothing that changes state.

use pane_model::job_reports::{JOBS_URL, READABLE};
use pane_model::lights::{CHECKS_URL, CheckLight, Report};
use pane_model::products::PRODUCTS_URL;
use pane_model::scale::{SCALE_URL, ScalePage};

/// The prefix for JSON API routes handled after Cloudflare Access
/// verification (while `run_worker_first = true` routes all requests through
/// the Worker first).
pub const PREFIX: &str = "/api/";

/// The read-only API's index.
pub const V1: &str = "/api/v1";

/// An HTTP response, before it is turned into a `worker::Response`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiResponse {
    pub status: u16,
    /// A JSON body.
    pub body: String,
}

impl ApiResponse {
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

/// The answer to a [`SCALE_URL`] request: the Scale page's numbers.
pub fn scale_answer(scale: &ScalePage) -> ApiResponse {
    match serde_json::to_string(scale) {
        Ok(body) => ApiResponse { status: 200, body },
        Err(_) => ApiResponse::error(500, "couldn't write the estimate"),
    }
}

/// What a `/api/v1/checks` request asks for: every light (`None`) or one
/// check's (`Some(id)`). `None` when `path` isn't a checks route or the id
/// isn't a slug.
pub fn checks_target(path: &str) -> Option<Option<&str>> {
    let rest = path.strip_prefix(CHECKS_URL)?;
    if rest.is_empty() {
        return Some(None);
    }
    let id = rest.strip_prefix('/')?;
    let slug = !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    slug.then_some(Some(id))
}

/// The answer to a checks request, from a built [`Report`].
pub fn checks_answer(report: &Report, id: Option<&str>) -> ApiResponse {
    let body = match id {
        None => serde_json::to_string(report),
        Some(id) => match report.checks.iter().find(|c| c.id == id) {
            Some(check) => serde_json::to_string::<CheckLight>(check),
            None => return ApiResponse::error(404, "no such check"),
        },
    };
    match body {
        Ok(body) => ApiResponse { status: 200, body },
        Err(_) => ApiResponse::error(500, "couldn't write the report"),
    }
}

/// The job whose report `path` asks for. `None` for any other path and for
/// a job that isn't one of [`READABLE`], so nothing else in the bucket is read.
pub fn job_target(path: &str) -> Option<&'static str> {
    let name = path.strip_prefix(JOBS_URL)?.strip_prefix('/')?;
    READABLE.into_iter().find(|job| *job == name)
}

/// The answer to a job report request, from what the bucket held.
pub fn job_answer(report: Result<Option<String>, String>) -> ApiResponse {
    match report {
        Ok(Some(body)) => ApiResponse { status: 200, body },
        Ok(None) => ApiResponse::error(404, "no report yet: this job hasn't run"),
        Err(why) => ApiResponse::error(503, &format!("couldn't read the report: {why}")),
    }
}

/// The read-only API's routes, for agents to discover what pane serves.
fn index() -> String {
    serde_json::json!({
        "api": "pane read-only API",
        "version": 1,
        "decision": "pane/docs/decisions/0003-health-lights-and-read-api.md",
        "routes": [
            {
                "path": CHECKS_URL,
                "returns": "every repo-wide check's light (green, amber, red or grey), why, and the run behind it; missing_data is true when it is red because its report is missing or late, not because a run failed",
            },
            {
                "path": format!("{CHECKS_URL}/<id>"),
                "returns": "one check's light, by its id such as main-ci-cd",
            },
            {
                "path": format!("{JOBS_URL}/<job>"),
                "jobs": READABLE,
                "returns": "our own jobs' latest report, as the job wrote it: the job engine's daily cost checks, and the job runner's eval results (requirements); 404 when it has never run",
            },
            {
                "path": PRODUCTS_URL,
                "returns": "how many things wait for each product's admin, the oldest due day and where to open them; counts and dates only, never who asked or what they wrote",
            },
            {
                "path": SCALE_URL,
                "returns": "the Scale page's estimate: what the whole suite would cost a month at each number of users, each product's and service's traffic behind it, and the price files used",
            },
        ],
    })
    .to_string()
}

/// Answer one `/api/*` request the Worker can answer without I/O. `method`
/// is the upper-case HTTP method.
pub fn route(method: &str, path: &str) -> ApiResponse {
    let read_only = |body: String| match method {
        "GET" | "HEAD" => ApiResponse { status: 200, body },
        _ => ApiResponse::error(405, "use GET"),
    };
    match path {
        "/api/health" => read_only("{\"status\":\"ok\"}".into()),
        V1 => read_only(index()),
        _ => ApiResponse::error(404, "no such API route"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::Health;
    use pane_model::lights::SOURCE_REPORTS;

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
        assert!(is_api("/api/v1/checks"));
        assert!(!is_api("/"));
        assert!(!is_api("/apis"));
        assert!(!is_api("/data/snapshot.json"));
        assert!(!is_api("/projects/pane"));
    }

    #[test]
    fn the_index_lists_read_only_routes() -> Result<(), serde_json::Error> {
        let response = route("GET", "/api/v1");
        assert_eq!(response.status, 200);
        let index: serde_json::Value = serde_json::from_str(&response.body)?;
        assert_eq!(index["routes"][0]["path"], "/api/v1/checks");
        assert_eq!(route("POST", "/api/v1").status, 405);
        Ok(())
    }

    #[test]
    fn scale_answers_what_the_page_shows() -> Result<(), serde_json::Error> {
        let scale = ScalePage {
            not_yet: vec![("cued".into(), "building".into())],
            ..ScalePage::default()
        };
        let answer = scale_answer(&scale);
        assert_eq!(answer.status, 200);
        assert_eq!(serde_json::from_str::<ScalePage>(&answer.body)?, scale);
        assert!(route("GET", V1).body.contains("\"/api/v1/scale\""));
        Ok(())
    }

    #[test]
    fn checks_routes_take_only_slugs() {
        assert_eq!(checks_target("/api/v1/checks"), Some(None));
        assert_eq!(
            checks_target("/api/v1/checks/main-ci-cd"),
            Some(Some("main-ci-cd"))
        );
        for bad in [
            "/api/v1/checks/",
            "/api/v1/checks/Main",
            "/api/v1/checks/a/b",
            "/api/v1/checks/..",
            "/api/v1/checksx",
            "/api/v1",
        ] {
            assert_eq!(checks_target(bad), None, "{bad}");
        }
    }

    #[test]
    fn job_routes_serve_only_the_listed_reports() {
        assert_eq!(
            job_target("/api/v1/jobs/free-tier-usage"),
            Some("free-tier-usage")
        );
        assert_eq!(
            job_target("/api/v1/jobs/requirements"),
            Some("requirements")
        );
        for bad in [
            "/api/v1/jobs",
            "/api/v1/jobs/",
            "/api/v1/jobs/retire-resources",
            "/api/v1/jobs/../runs/self-test",
            "/api/v1/jobs/billing-check/x",
        ] {
            assert_eq!(job_target(bad), None, "{bad}");
        }
        let found = job_answer(Ok(Some("{\"version\":2}".into())));
        assert_eq!(
            (found.status, found.body.as_str()),
            (200, "{\"version\":2}")
        );
        assert_eq!(job_answer(Ok(None)).status, 404);
        assert_eq!(job_answer(Err("down".into())).status, 503);
    }

    #[test]
    fn answers_all_or_one_check() -> Result<(), serde_json::Error> {
        let check = CheckLight {
            id: "main-ci-cd".into(),
            name: "Main CI/CD".into(),
            domain: "Build and deploy".into(),
            light: Health::Red,
            missing_data: false,
            reason: "failed 1 hour ago".into(),
            runs: "Every push".into(),
            red_means: "it broke".into(),
            source: SOURCE_REPORTS.into(),
            finished_at: None,
            run_url: None,
        };
        let report = Report {
            generated_at: "2026-12-22T12:00:00Z".into(),
            overall: Health::Red,
            checks: vec![check.clone()],
        };
        let all = checks_answer(&report, None);
        assert_eq!(all.status, 200);
        assert_eq!(serde_json::from_str::<Report>(&all.body)?, report);
        let one = checks_answer(&report, Some("main-ci-cd"));
        assert_eq!(serde_json::from_str::<CheckLight>(&one.body)?, check);
        assert_eq!(checks_answer(&report, Some("nope")).status, 404);
        Ok(())
    }
}
