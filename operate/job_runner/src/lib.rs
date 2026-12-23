//! `operate_job_runner`: the job engine's Linux step
//! (operate/docs/plans/2026-12-off-github-actions.md,
//! "Linux steps for the job engine", Jim chose A on 2026-12-20).
//!
//! A private Worker with no route and no workers.dev address. A bound
//! Worker calls `POST /run {step, sha, inputs}` through a service binding;
//! the one `Runner` Durable Object starts a Container from a pinned image,
//! which checks the commit out read-only and runs the step from the
//! allow-list in [`step`]. The exit code and the log go to R2 under
//! `runs/<id>/` ([`run`]). A daily Cron Trigger runs the dry-run step on
//! `main` as a self-test.
//!
//! The rules here are plain Rust, shared with the Container binary in
//! `container/`, so `cargo test` checks them natively; `glue.rs` only
//! connects them to the Workers runtime.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod run;
pub mod step;

#[cfg(target_arch = "wasm32")]
mod glue;

/// The port the Container binary listens on.
pub const PORT: u16 = 8080;

/// The Container's image: its name under `images` in the `[[containers]]`
/// entry of `wrangler.toml`.
pub const IMAGE: &str = "runner";

/// A request the Worker answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `/livez`, `/readyz`, `/healthz`, `/startupz`.
    Health,
    /// `/infoz`: what the Worker is and which steps it runs.
    Info,
    /// `/version.json` (deploy/AGENTS.md).
    Version,
    /// `POST /run`.
    Run,
    /// A known path with the wrong method.
    WrongMethod,
    NotFound,
}

/// Which [`Route`] answers `method` on `path`.
#[must_use]
pub fn route(method: &str, path: &str) -> Route {
    match (method, path) {
        ("GET" | "HEAD", "/livez" | "/readyz" | "/healthz" | "/startupz") => Route::Health,
        ("GET" | "HEAD", "/infoz") => Route::Info,
        ("GET" | "HEAD", "/version.json") => Route::Version,
        ("POST", "/run") => Route::Run,
        (
            _,
            "/livez" | "/readyz" | "/healthz" | "/startupz" | "/infoz" | "/version.json" | "/run",
        ) => Route::WrongMethod,
        _ => Route::NotFound,
    }
}

/// `/version.json`: the deploy's project, commit, time and run, from the
/// `DEPLOY_*` vars the shared deploy task sets.
pub fn version_json(var: impl Fn(&str) -> Option<String>) -> String {
    let field = |name: &str| serde_json::Value::String(var(name).unwrap_or_default());
    serde_json::json!({
        "project": field("DEPLOY_PROJECT"),
        "commit": field("DEPLOY_COMMIT"),
        "deployed_at": field("DEPLOY_TIME"),
        "run": field("DEPLOY_RUN"),
    })
    .to_string()
}

/// `/infoz`: the deploy, plus the steps on the allow-list and where the
/// checkout comes from.
pub fn info_json(var: impl Fn(&str) -> Option<String>) -> String {
    let steps: Vec<&str> = step::Step::ALL.iter().map(|s| s.name()).collect();
    serde_json::json!({
        "program": "operate job runner",
        "commit": var("DEPLOY_COMMIT").unwrap_or_default(),
        "deployed_at": var("DEPLOY_TIME").unwrap_or_default(),
        "steps": steps,
        "checkout_from": var("CHECKOUT_FROM").unwrap_or_default(),
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes() {
        for health in ["/livez", "/readyz", "/healthz", "/startupz"] {
            assert_eq!(route("GET", health), Route::Health);
        }
        assert_eq!(route("GET", "/infoz"), Route::Info);
        assert_eq!(route("GET", "/version.json"), Route::Version);
        assert_eq!(route("POST", "/run"), Route::Run);
        assert_eq!(route("GET", "/run"), Route::WrongMethod);
        assert_eq!(route("POST", "/livez"), Route::WrongMethod);
        assert_eq!(route("GET", "/runs/x/log.txt"), Route::NotFound);
    }

    #[test]
    fn version_json_names_the_deploy() {
        let body = version_json(|n| (n == "DEPLOY_COMMIT").then(|| "abc".to_string()));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(v["commit"], "abc");
        assert_eq!(v["project"], "");
    }

    #[test]
    fn infoz_lists_the_steps() {
        let body = info_json(|_| None);
        let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(v["steps"], serde_json::json!(["git-log"]));
    }
}
