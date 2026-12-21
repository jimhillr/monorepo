//! `operate_job_engine`: Cloudflare Workers job engine for deterministic
//! scheduled jobs (`operate/docs/decisions/0003-job-engine.md`).

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod billing;
pub mod cron;
pub mod free_tiers;
pub mod osv;
pub mod public_surfaces;
pub mod retire;
pub mod runner;
pub mod scheduler;

#[cfg(target_arch = "wasm32")]
mod glue;

/// Body of `GET /version.json` (deploy/AGENTS.md).
#[must_use]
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
        assert_eq!(v["project"], "");
    }
}
