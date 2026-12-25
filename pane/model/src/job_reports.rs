//! The job engine's daily cost reports (operate decision 0003): usage
//! against the free tiers and vendor billing against the budgets. The jobs
//! write them to operate's private bucket; pane's Worker serves each as
//! `GET /api/v1/jobs/<job>` and the Money page shows them. No I/O here.

use serde::{Deserialize, Serialize};

use crate::Health;
use crate::lights::{describe_age, parse_time, whole_seconds};

/// The API prefix; a job's name follows.
pub const JOBS_URL: &str = "/api/v1/jobs";

/// The usage job's name.
pub const USAGE: &str = "free-tier-usage";
/// The billing job's name.
pub const BILLING: &str = "billing-check";
/// The job runner's eval results, a [`crate::requirements::Requirements`]
/// (operate/job_runner, `eval-results`). The browser reads it over the
/// snapshot's when it is newer, so new results need no rebuild of pane.
pub const REQUIREMENTS: &str = "requirements";
/// The job engine's reports, which **Run now** can start ([`crate::job_runs`]).
pub const JOBS: [&str; 2] = [USAGE, BILLING];
/// The reports pane may read. Nothing else in the bucket is served.
pub const READABLE: [&str; 3] = [USAGE, BILLING, REQUIREMENTS];

/// Both jobs run daily; a report is late after two days, as for the
/// repo health lights.
const LATE: u64 = 2 * 24 * 60 * 60;

/// `free-tier-usage.json`, version 2.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UsageReport {
    pub taken_at: String,
    pub items: Vec<UsageItem>,
    /// What the job couldn't read, and why.
    #[serde(default)]
    pub errors: Vec<String>,
}

/// One metered resource.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UsageItem {
    pub item: String,
    pub used: Option<u64>,
    pub yellow_at: Option<u64>,
    pub red_at: Option<u64>,
    /// The free limit, as text.
    pub limit: String,
    /// `green`, `yellow`, `red` or `skipped`.
    pub status: String,
    #[serde(default)]
    pub note: String,
}

/// `billing-check.json`, version 1.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BillingReport {
    pub taken_at: String,
    pub items: Vec<BillingItem>,
}

/// One check of one vendor.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BillingItem {
    pub vendor: String,
    pub check: String,
    /// `green`, `yellow`, `red` or `skipped`.
    pub status: String,
    pub detail: String,
}

/// A row's light and word. A row that wasn't read is never green.
#[must_use]
pub fn row_light(status: &str) -> (Health, &'static str) {
    match status {
        "green" => (Health::Green, "Within budget"),
        "yellow" => (Health::Amber, "Close to budget"),
        "red" => (Health::Red, "Needs a look"),
        _ => (Health::Grey, "Not checked"),
    }
}

/// When a report was made, in words, and whether it is too old to trust
/// (or has no readable time).
#[must_use]
pub fn freshness(taken_at: &str, now: u64) -> (String, bool) {
    let Some(at) = parse_time(&whole_seconds(taken_at)) else {
        return ("at an unknown time".into(), true);
    };
    let age = now.saturating_sub(at);
    if age > LATE {
        (
            format!(
                "{}, so the job has stopped reporting (a report is due every day)",
                describe_age(age)
            ),
            true,
        )
    } else {
        (describe_age(age), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-12-24T08:40:00Z";

    #[test]
    fn a_job_report_goes_stale_after_two_days() -> Result<(), String> {
        let now = parse_time(NOW).ok_or("NOW")?;
        // The Worker's clock writes milliseconds.
        assert_eq!(
            freshness("2026-12-24T05:40:00.123Z", now),
            ("3 hours ago".into(), false)
        );
        let (when, late) = freshness("2026-12-21T06:40:00Z", now);
        assert!(late);
        assert!(when.starts_with("3 days ago, so the job has stopped"));
        assert!(freshness("", now).1);
        Ok(())
    }

    #[test]
    fn an_unread_row_is_never_green() {
        assert_eq!(row_light("skipped"), (Health::Grey, "Not checked"));
        assert_eq!(row_light("new word"), (Health::Grey, "Not checked"));
        assert_eq!(row_light("green").0, Health::Green);
        assert_eq!(row_light("yellow").0, Health::Amber);
        assert_eq!(row_light("red").0, Health::Red);
    }

    #[test]
    fn reads_the_jobs_json() -> Result<(), serde_json::Error> {
        let usage: UsageReport = serde_json::from_str(
            r#"{"version":2,"taken_at":"t","red":0,"yellow":0,"items":[
              {"item":"R2 buckets","used":null,"budget":5,"free":1000000,"yellow_at":null,
               "red_at":null,"limit":"1000000","status":"skipped","note":"n"}],
              "errors":["R2 buckets: HTTP 403"]}"#,
        )?;
        assert_eq!(usage.items[0].used, None);
        assert_eq!(usage.errors.len(), 1);
        let billing: BillingReport = serde_json::from_str(
            r#"{"version":1,"taken_at":"t","red":0,"yellow":0,"skipped":1,"items":[
              {"vendor":"GitHub","check":"credentials","status":"skipped","amount_usd":null,
               "budget_usd":0.0,"period":"month","detail":"unset"}]}"#,
        )?;
        assert_eq!(billing.items[0].vendor, "GitHub");
        Ok(())
    }
}
