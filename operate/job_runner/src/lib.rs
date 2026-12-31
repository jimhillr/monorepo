//! `operate_job_runner`: the job engine's Linux step
//! (operate/docs/plans/2026-12-off-github-actions.md,
//! "Linux steps for the job engine", Jim chose A on 2026-12-20).
//!
//! A private Worker with no route and no workers.dev address. A bound
//! Worker calls `POST /run {step, sha, inputs}` through a service binding;
//! the one `Runner` Durable Object starts a Container from a pinned image,
//! which checks the commit out read-only and runs the step from the
//! allow-list in [`step`]. The exit code and the log go to R2 under
//! `runs/<id>/` ([`run`]). Cron Triggers run a step: daily
//! on `main`, the dry-run step as a self-test, zizmor over every workflow
//! ([`workflow_audit`]) and the license audit ([`licenses`]), whose reports
//! pane reads, and every live site's evals;
//! every 6 hours, the eval results pane shows; and weekly, the secrets
//! scan of all of history ([`secrets_history`]) and `OpenTofu`'s drift check of
//! each `infra` stack ([`infra_drift`]). A bound Worker starts any check with a
//! report by hand with `POST /start/<job>` ([`start`]).
//!
//! The rules here are plain Rust, shared with the Container binary in
//! `container/`, so `cargo test` checks them natively; `glue.rs` only
//! connects them to the Workers runtime.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod infra_drift;
pub mod licenses;
pub mod problems;
pub mod run;
pub mod secrets_history;
pub mod start;
pub mod step;
pub mod tofu;
pub mod workflow_audit;

#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod tofu_glue;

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
    /// `POST /start/<job>`: start a check now ([`start`]).
    Start(start::Startable),
    /// `GET /start/<job>`: whether it is still running.
    Started(start::Startable),
    /// A known path with the wrong method.
    WrongMethod,
    NotFound,
}

/// What a Cron Trigger starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheduled {
    /// The dry-run step, its result kept at [`run::SELF_TEST_KEY`].
    SelfTest,
    /// zizmor over every workflow, its report at
    /// [`workflow_audit::REPORT_KEY`].
    WorkflowAudit,
    /// The eval results pane shows, kept at [`step::EVAL_RESULTS_KEY`].
    EvalResults,
    /// Every live site's evals, kept at [`step::OBSERVED_KEY`], then the
    /// eval results with them.
    EvalsObserve,
    /// The license audit, its report at [`licenses::REPORT_KEY`].
    Licenses,
    /// The secrets scan of all of history, its report at
    /// [`secrets_history::REPORT_KEY`].
    SecretsHistory,
    /// `OpenTofu`'s drift check of every `infra` stack, its report at
    /// [`infra_drift::REPORT_KEY`].
    InfraDrift,
}

/// The job a cron in `wrangler.toml` starts.
#[must_use]
pub fn job_for_cron(cron: &str) -> Option<Scheduled> {
    match cron.trim() {
        "15 6 * * *" => Some(Scheduled::SelfTest),
        "35 10 * * *" => Some(Scheduled::WorkflowAudit),
        "50 10 * * *" => Some(Scheduled::Licenses),
        "10 15 * * THU" => Some(Scheduled::SecretsHistory),
        "5 */6 * * *" => Some(Scheduled::EvalResults),
        "25 9 * * *" => Some(Scheduled::EvalsObserve),
        "43 15 * * MON" => Some(Scheduled::InfraDrift),
        _ => None,
    }
}

/// Which [`Route`] answers `method` on `path`.
#[must_use]
pub fn route(method: &str, path: &str) -> Route {
    if let Some(job) = start::Startable::at(path) {
        return match method {
            "POST" => Route::Start(job),
            "GET" | "HEAD" => Route::Started(job),
            _ => Route::WrongMethod,
        };
    }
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
        let audit = start::Startable::WorkflowAudit;
        assert_eq!(route("POST", "/start/workflow-audit"), Route::Start(audit));
        assert_eq!(route("GET", "/start/workflow-audit"), Route::Started(audit));
        assert_eq!(route("PUT", "/start/workflow-audit"), Route::WrongMethod);
        assert_eq!(route("POST", "/start/git-log"), Route::NotFound);
    }

    /// A cron in `wrangler.toml` that maps to nothing would fire and do
    /// nothing, and every job must stay switched on.
    #[test]
    fn every_live_cron_starts_a_job() {
        let toml = include_str!("../wrangler.toml");
        let line = toml.lines().find(|l| l.starts_with("crons = ")).unwrap();
        let jobs: Vec<_> = line
            .split('"')
            .skip(1)
            .step_by(2)
            .map(job_for_cron)
            .collect();
        assert_eq!(
            jobs,
            [
                Some(Scheduled::SelfTest),
                Some(Scheduled::WorkflowAudit),
                Some(Scheduled::Licenses),
                Some(Scheduled::EvalResults),
                Some(Scheduled::EvalsObserve),
                Some(Scheduled::SecretsHistory),
                Some(Scheduled::InfraDrift)
            ]
        );
        assert_eq!(job_for_cron("0 0 * * *"), None);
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
        assert_eq!(
            v["steps"],
            serde_json::json!([
                "git-log",
                "zizmor",
                "eval-results",
                "evals-observe",
                "licenses",
                "secrets-history",
                "infra-drift"
            ])
        );
    }
}
