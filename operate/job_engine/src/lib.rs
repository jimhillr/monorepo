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

/// The Worker secret holding a job's own Cloudflare token. Infra Mint
/// writes each one straight into this Worker (`infra/docs/secrets.toml`,
/// targets `worker:jimhillr-operate-jobs`), one token per job (secrets
/// decision 0006), so a read job never holds the retire job's Pages Write.
#[must_use]
pub fn cloudflare_token_slot(job: &str) -> Option<&'static str> {
    match job {
        "free-tier-usage" => Some("CLOUDFLARE_USAGE_READ_TOKEN"),
        "billing-check" => Some("CLOUDFLARE_BILLING_READ_TOKEN"),
        "public-surfaces" => Some("CLOUDFLARE_SURFACES_READ_TOKEN"),
        "retire-resources" => Some("CLOUDFLARE_RETIRE_TOKEN"),
        _ => None,
    }
}

/// The one account id in a Cloudflare `GET /accounts` answer. A job's token
/// is made on one account only, so the Worker needs no account id of its
/// own; any other count is an error.
///
/// # Errors
///
/// When the answer isn't JSON, isn't a success, or lists no account or
/// more than one.
pub fn parse_single_account(body: &str) -> Result<String, String> {
    let v: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("accounts: not JSON: {e}"))?;
    if v["success"] != serde_json::json!(true) {
        return Err("accounts: Cloudflare answered no success".into());
    }
    let ids: Vec<&str> = v["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["id"].as_str())
        .collect();
    match ids.as_slice() {
        [one] => Ok((*one).to_string()),
        _ => Err(format!(
            "accounts: the token reaches {} accounts, not 1",
            ids.len()
        )),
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

    #[test]
    fn each_job_has_its_own_token_slot() {
        let jobs = [
            "free-tier-usage",
            "billing-check",
            "public-surfaces",
            "retire-resources",
        ];
        let slots: std::collections::BTreeSet<_> = jobs
            .iter()
            .filter_map(|j| cloudflare_token_slot(j))
            .collect();
        assert_eq!(slots.len(), jobs.len(), "one slot per job, none shared");
        assert_eq!(cloudflare_token_slot("dependency-audit"), None);
    }

    #[test]
    fn reads_the_one_account_a_token_reaches() {
        let one = r#"{"success":true,"result":[{"id":"abc123","name":"Jim"}]}"#;
        assert_eq!(parse_single_account(one), Ok("abc123".to_string()));
        let two = r#"{"success":true,"result":[{"id":"a"},{"id":"b"}]}"#;
        assert!(parse_single_account(two).is_err());
        let none = r#"{"success":true,"result":[]}"#;
        assert!(parse_single_account(none).is_err());
        assert!(parse_single_account(r#"{"success":false}"#).is_err());
        assert!(parse_single_account("<html>").is_err());
    }
}
