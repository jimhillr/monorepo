//! `operate_job_engine`: private Cloudflare Cron Worker for deterministic
//! scheduled jobs (`operate/docs/decisions/0003-job-engine.md`).
//!
//! Runs natively on Cloudflare `[triggers] crons` with `workers_dev = false`
//! (zero public URL, zero Durable Objects) and writes JSON reports to R2.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod billing;
pub mod free_tiers;
pub mod osv;
pub mod public_surfaces;
pub mod retire;

#[cfg(target_arch = "wasm32")]
mod glue;

/// Maps a Cloudflare Cron Trigger expression from `wrangler.toml` to the
/// deterministic job it runs.
#[must_use]
pub fn job_for_cron(cron: &str) -> Option<&'static str> {
    match cron.trim() {
        "30 10 * * *" => Some("dependency-audit"),
        "0 7 * * *" => Some("free-tier-usage"),
        "5 7 * * *" => Some("billing-check"),
        "20 14 * * 1" => Some("public-surfaces"),
        "0 16 * * 1" => Some("retire-resources"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_known_crons_to_jobs() {
        assert_eq!(job_for_cron("30 10 * * *"), Some("dependency-audit"));
        assert_eq!(job_for_cron("0 7 * * *"), Some("free-tier-usage"));
        assert_eq!(job_for_cron("5 7 * * *"), Some("billing-check"));
        assert_eq!(job_for_cron("20 14 * * 1"), Some("public-surfaces"));
        assert_eq!(job_for_cron("0 16 * * 1"), Some("retire-resources"));
        assert_eq!(job_for_cron("0 0 * * *"), None);
    }
}
