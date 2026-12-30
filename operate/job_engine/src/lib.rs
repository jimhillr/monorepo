//! `operate_job_engine`: private Cloudflare Cron Worker for deterministic
//! scheduled jobs (`operate/docs/decisions/0003-job-engine.md`).
//!
//! Runs natively on Cloudflare `[triggers] crons` with `workers_dev = false`
//! (zero public URL, zero Durable Objects) and writes JSON reports to R2. A
//! bound Worker (pane) can also start some of them by hand ([`run`]).

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod backup;
pub mod billing;
pub mod free_tiers;
pub mod osv;
pub mod public_surfaces;
pub mod retire;
pub mod run;

#[cfg(target_arch = "wasm32")]
mod glue;

/// Maps a Cloudflare Cron Trigger expression from `wrangler.toml` to the
/// deterministic job it runs.
#[must_use]
pub fn job_for_cron(cron: &str) -> Option<&'static str> {
    match cron.trim() {
        "30 10 * * *" => Some("dependency-audit"),
        "40 6 * * *" => Some("free-tier-usage"),
        "45 6 * * *" => Some("billing-check"),
        "10 8 * * *" => Some(backup::JOB),
        "20 14 * * *" => Some("public-surfaces"),
        "50 6 * * *" => Some("retire-resources"),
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
        backup::JOB => Some("CLOUDFLARE_BACKUP_READ_TOKEN"),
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

/// `text` with the account id replaced, so an error that quotes a URL can go
/// in a report or a log.
#[must_use]
pub fn hide_account(text: &str, account: &str) -> String {
    if account.is_empty() {
        text.to_string()
    } else {
        text.replace(account, "<account>")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cron in `wrangler.toml` that maps to no job would fire and do
    /// nothing, and every job with a light on pane must stay switched on.
    #[test]
    fn every_live_cron_runs_a_job() {
        let toml = include_str!("../wrangler.toml");
        let line = toml
            .lines()
            .find(|l| l.starts_with("crons = "))
            .unwrap_or_default();
        let live: Vec<_> = line
            .split('"')
            .skip(1)
            .step_by(2)
            .map(job_for_cron)
            .collect();
        assert!(
            !live.is_empty() && live.iter().all(Option::is_some),
            "{live:?}"
        );
        // The cleanup has a light but no button: it deletes.
        for job in run::STARTABLE.iter().copied().chain(["retire-resources"]) {
            assert!(live.contains(&Some(job)), "{job} has no live cron");
        }
    }

    #[test]
    fn errors_never_name_the_account() {
        assert_eq!(
            hide_account("GET https://x/accounts/abc1/r2/buckets: HTTP 403", "abc1"),
            "GET https://x/accounts/<account>/r2/buckets: HTTP 403"
        );
        assert_eq!(hide_account("no token", ""), "no token");
    }

    #[test]
    fn maps_known_crons_to_jobs() {
        assert_eq!(job_for_cron("30 10 * * *"), Some("dependency-audit"));
        assert_eq!(job_for_cron("40 6 * * *"), Some("free-tier-usage"));
        assert_eq!(job_for_cron("45 6 * * *"), Some("billing-check"));
        assert_eq!(job_for_cron("10 8 * * *"), Some("database-backup"));
        assert_eq!(job_for_cron("20 14 * * *"), Some("public-surfaces"));
        assert_eq!(job_for_cron("50 6 * * *"), Some("retire-resources"));
        assert_eq!(job_for_cron("0 0 * * *"), None);
    }

    #[test]
    fn each_job_has_its_own_token_slot() {
        let jobs = [
            "free-tier-usage",
            "billing-check",
            "public-surfaces",
            "retire-resources",
            backup::JOB,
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
