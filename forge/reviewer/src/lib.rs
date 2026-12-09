//! `forge/reviewer`: webhook-driven Cloudflare Worker (`jimhillr-forge-reviewer`)
//! for GitHub App 3 (`jimhillr-reviewer-app`, App ID `6036432`), implementing
//! forge decision 0008 Option A.
//!
//! Pure logic lives in [`app`], [`auth`], [`checks`], [`rules`], and [`webhook`]
//! so native `cargo test` verifies every rule without a network. The Workers
//! runtime glue is gated behind `#[cfg(target_arch = "wasm32")]`.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod app;
pub mod auth;
pub mod checks;
pub mod rules;
pub mod webhook;

#[cfg(target_arch = "wasm32")]
mod github_glue;
#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod rpc;

/// The body of `GET /version.json`: what is deployed (`deploy/AGENTS.md`).
/// `var` reads the `DEPLOY_*` vars passed by `mise run deploy` to
/// `wrangler deploy`; any missing var is empty.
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
        let body = super::version_json(|n| match n {
            "DEPLOY_PROJECT" => Some("forge/reviewer".to_string()),
            "DEPLOY_COMMIT" => Some("abc123".to_string()),
            "DEPLOY_TIME" => Some("2026-12-02T20:00:00Z".to_string()),
            "DEPLOY_RUN" => Some("https://github.com/jimhillr/monorepo/actions/runs/1".to_string()),
            _ => None,
        });
        let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(v["project"], "forge/reviewer");
        assert_eq!(v["commit"], "abc123");
        assert_eq!(v["deployed_at"], "2026-12-02T20:00:00Z");
        assert_eq!(
            v["run"],
            "https://github.com/jimhillr/monorepo/actions/runs/1"
        );
    }
}
