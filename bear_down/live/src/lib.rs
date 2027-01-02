//! Bear Down's live scoreboard Worker
//! ([decision 0015](../../docs/decisions/0015-live-data-apart-from-the-simulation.md),
//! [plan](../../docs/plans/2026-12-real-time.md)).
//!
//! One Durable Object is the only thing that calls a score source. It
//! polls about every 10 seconds while a game is on, sleeps until ten
//! minutes before the next kickoff otherwise, turns the source's reply into
//! our own `bear-down-live/1` file ([format](../../docs/live-format.md)) and
//! hands it out at `GET /live/scoreboard.json`, at most 300,000 times a UTC
//! day, and a small share of that to any one client. The rules live in
//! plain-Rust modules that `cargo test` checks;
//! `glue` only connects them to the Workers runtime.

pub mod balldontlie;
pub mod board;
pub mod budget;
pub mod clients;
pub mod crosscheck;
pub mod deadline;
pub mod fans;
pub mod first;
pub mod format;
pub mod gate;
pub mod injuries;
pub mod odds;
pub mod oddsmaker;
pub mod pages;
pub mod push;
pub mod record;
pub mod reply_check;
pub mod routes;
pub mod schedule;
pub mod source;
pub mod staff;
pub mod standings;
pub mod time;
pub mod verifier;
pub mod visits;
pub mod watch;

#[cfg(target_arch = "wasm32")]
mod glue;

/// `GET /version.json`: what is live, from the `DEPLOY_*` vars the shared
/// deploy task sets (deploy/AGENTS.md).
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
