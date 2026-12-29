//! The Money page's two daily cost checks: usage against the free tiers and
//! vendor billing against the budgets, from the job engine's reports
//! (`pane_model::job_reports`, `GET /api/v1/jobs/<job>`). Each section says
//! when its report was made, and says so plainly when there is none or it is
//! too old, so old numbers never pass for today's. Each has a **Run now** button
//! (`run_now`).

use dioxus::prelude::*;
use pane_model::job_reports::{
    BILLING, BillingReport, JOBS_URL, USAGE, UsageItem, UsageReport, freshness, row_light,
};
use pane_model::job_runs::Runs;
use serde::de::DeserializeOwned;

use crate::requirements::health_class;
use crate::run_now::RunNow;
use crate::scale::grouped;

/// A report, `None` when the job has never run, or why it couldn't be read.
type Loaded<T> = Result<Option<T>, String>;

async fn load<T: DeserializeOwned>(job: &str) -> Loaded<T> {
    let url = format!("{JOBS_URL}/{job}");
    let response = gloo_net::http::Request::get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if response.status() == 404 {
        return Ok(None);
    }
    if !response.ok() {
        return Err(format!("{url} returned {}", response.status()));
    }
    let text = response.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| e.to_string())
}

/// A count, or a dash when it wasn't read.
fn count(n: Option<u64>) -> String {
    n.map_or_else(|| "–".to_owned(), grouped)
}

/// A free limit, grouped when it is a plain number.
fn limit(text: &str) -> String {
    text.parse()
        .map_or_else(|_| text.to_owned(), |n: u64| grouped(n))
}

#[component]
pub fn JobReports() -> Element {
    let mut usage = use_resource(|| load::<UsageReport>(USAGE));
    let mut billing = use_resource(|| load::<BillingReport>(BILLING));
    let usage_state = usage.read().clone();
    let billing_state = billing.read().clone();
    rsx! {
        section { class: "group", "data-testid": "free-tiers",
            h2 { "Free tiers" }
            crate::NotNarrowed {
                what: "Free tiers and vendor billing",
                why: "vendors meter the whole account, not a project.",
            }
            p { class: "muted",
                "What the account uses of each vendor allowance, read once a day. Red means our budget is used up, or 80% of the limit where we set no budget."
            }
            RunNow { jobs: vec![(USAGE, Runs::Engine)], what: "the free tiers check", on_done: move |()| usage.restart() }
            match usage_state {
                Some(Ok(Some(report))) => rsx! {
                    Taken { taken_at: report.taken_at.clone() }
                    if !report.errors.is_empty() {
                        div { class: "lights-error", role: "status", "data-testid": "free-tiers-errors",
                            p { "The job couldn't read everything:" }
                            ul {
                                for e in report.errors.clone() {
                                    li { key: "{e}", "{e}" }
                                }
                            }
                        }
                    }
                    if !report.items.is_empty() {
                        UsageTable { items: report.items }
                    }
                },
                other => rsx! { NoReport { why: missing(&other) } },
            }
        }
        section { class: "group", "data-testid": "vendor-billing",
            h2 { "Vendor billing" }
            p { class: "muted",
                "Whether each vendor stays free or within its budget, read once a day with a read-only key."
            }
            RunNow { jobs: vec![(BILLING, Runs::Engine)], what: "the vendor billing check", on_done: move |()| billing.restart() }
            match billing_state {
                Some(Ok(Some(report))) => rsx! {
                    Taken { taken_at: report.taken_at.clone() }
                    BillingTable { report }
                },
                other => rsx! { NoReport { why: missing(&other) } },
            }
        }
    }
}

/// Why a section has no table: loading, never run, or unreadable.
fn missing<T>(state: &Option<Loaded<T>>) -> String {
    match state {
        None => "Loading the report…".to_owned(),
        Some(Ok(_)) => "No report yet. The job hasn't run.".to_owned(),
        Some(Err(e)) => format!("Couldn't read the report: {e}"),
    }
}

#[component]
fn NoReport(why: String) -> Element {
    rsx! { p { class: "muted", role: "status", "data-testid": "job-no-report", "{why}" } }
}

#[component]
fn Taken(taken_at: String) -> Element {
    let now = u64::try_from(crate::now()).unwrap_or_default();
    let (when, late) = freshness(&taken_at, now);
    rsx! {
        p { class: if late { "over" } else { "muted" }, "data-testid": "job-taken", "Read {when}." }
    }
}

/// A row's dot and word, so colour is never the only cue.
#[component]
fn Status(status: String) -> Element {
    let (light, word) = row_light(&status);
    let class = health_class(light);
    rsx! {
        span { class: "light light-{class}", "data-light": "{class}",
            span { class: "dot", "aria-hidden": "true" }
            "{word}"
        }
    }
}

#[component]
fn UsageTable(items: Vec<UsageItem>) -> Element {
    rsx! {
        table { class: "rotation money",
            thead {
                tr {
                    th { scope: "col", "Allowance" }
                    th { scope: "col", "Status" }
                    th { scope: "col", class: "num", "Used" }
                    th { scope: "col", class: "num", "Red at" }
                    th { scope: "col", class: "num", "Limit" }
                }
            }
            tbody {
                for i in items {
                    tr { key: "{i.item}",
                        th { scope: "row", "{i.item}" }
                        td { Status { status: i.status.clone() } }
                        td { class: "num", "{count(i.used)}" }
                        td { class: "num", "{count(i.red_at)}" }
                        td { class: "num", "{limit(&i.limit)}" }
                    }
                }
            }
        }
    }
}

#[component]
fn BillingTable(report: BillingReport) -> Element {
    rsx! {
        table { class: "rotation money",
            thead {
                tr {
                    th { scope: "col", "Vendor" }
                    th { scope: "col", "Status" }
                    th { scope: "col", "What the check found" }
                }
            }
            tbody {
                for i in report.items {
                    tr { key: "{i.vendor}{i.check}",
                        th { scope: "row", "{i.vendor}" }
                        td { Status { status: i.status.clone() } }
                        td { "{i.detail}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_why_there_is_no_table() {
        assert_eq!(missing::<UsageReport>(&None), "Loading the report…");
        let never: Option<Loaded<UsageReport>> = Some(Ok(None));
        assert!(missing(&never).starts_with("No report yet"));
        let failed: Option<Loaded<UsageReport>> = Some(Err("HTTP 503".into()));
        assert!(missing(&failed).ends_with("HTTP 503"));
    }

    #[test]
    fn numbers_are_grouped_and_unread_ones_are_a_dash() {
        assert_eq!(count(Some(1_234_567)), "1,234,567");
        assert_eq!(count(None), "–");
        assert_eq!(limit("333000"), "333,000");
        assert_eq!(limit("5 GB"), "5 GB");
    }
}
