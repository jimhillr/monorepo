//! jimhillr-secrets, the secrets domain's secret management (secrets decision 0001),
//! first slice: it swaps an agent session's `JIMHILLR_AGENT_KEY` for a
//! 1-hour `jimhillr-agt` GitHub App installation token (forge decision
//! 0005, plan section 3).
//!
//! - `POST /mint` with `Authorization: Bearer <agent key>` and
//!   `{"host":"github.com"}` returns `{"token","expires_at"}`.
//! - `POST /stop` with the same key and `{"host","reason"}` stops all mints
//!   for that host for an hour (Jim, 2026-11-28: stop on any rate-limit).
//! - `GET /health` and `GET /version.json` are open.
//!
//! It holds two secrets, set by Jim in the dashboard: `AGENT_KEY` and the
//! App's private key `GITHUB_APP_KEY`. It never logs a token, a key, or
//! approver PII.

pub mod access;
pub mod change_feed;
pub mod changes;
pub mod git_relay;
pub mod github;
pub mod github_push;
pub mod github_tree;
pub mod gitlab_copy;
pub mod lfs_relay;
pub mod log_format;
pub mod pack;
pub mod plan_lines;
pub mod policy;
pub mod routing;
pub mod runs;
pub mod sessions;
pub mod ui;

/// The body of `GET /version.json`: what is deployed (deploy/AGENTS.md).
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

#[cfg(test)]
mod tests {
    #[test]
    fn version_json_names_the_deploy() {
        let body = super::version_json(|n| (n == "DEPLOY_COMMIT").then(|| "abc".to_string()));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(v["commit"], "abc");
    }
}

#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod glue_feed;
#[cfg(target_arch = "wasm32")]
mod glue_gate;
#[cfg(target_arch = "wasm32")]
mod glue_github_push;
#[cfg(target_arch = "wasm32")]
mod glue_gitlab_copy;
#[cfg(target_arch = "wasm32")]
mod glue_infra_read;
#[cfg(target_arch = "wasm32")]
mod glue_lfs;
#[cfg(target_arch = "wasm32")]
mod glue_probe;
#[cfg(target_arch = "wasm32")]
mod glue_relay;
#[cfg(target_arch = "wasm32")]
mod glue_runs;
#[cfg(target_arch = "wasm32")]
mod glue_sessions;
