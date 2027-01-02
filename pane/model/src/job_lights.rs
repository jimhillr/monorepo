//! Lights read from our own jobs' reports (pane decision 0003 point 8): a
//! row of `standards/repo-health.toml` with a `job` instead of badges. The
//! job writes `reports/<job>.json` to operate's private bucket and tells
//! nobody; pane's Worker reads it each time it works out the lights. The
//! rules here turn the report into a [`Lookup`]. No I/O.
//!
//! Red is for a check that didn't happen: no report, an old one
//! ([`crate::lights::run_light`]), or one that says it couldn't finish.
//! Something found is amber when the check only warns for now (SEC-003 to
//! SEC-005, standards/docs/security.md), and red for infra drift, a setting
//! someone changed outside the code, for something public that the code or a
//! threat model doesn't know, for a license we don't allow, for a
//! secret in a commit, for a free
//! allowance or a bill at its budget, and for a cleanup that left something.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::Health;
use crate::eval_checks::{automated, human, live_checks};
use crate::job_reports::{BILLING, BillingReport, REQUIREMENTS, USAGE, UsageReport, row_light};
use crate::lights::Lookup;

/// Every package in every lockfile against the OSV database
/// (`operate/job_engine/src/osv.rs`).
pub const DEPENDENCY_AUDIT: &str = "dependency-audit";
/// zizmor over every GitHub Actions workflow
/// (`operate/job_runner/src/workflow_audit.rs`).
pub const WORKFLOW_AUDIT: &str = "workflow-audit";
/// OpenTofu's refresh-only plan of every `infra` stack
/// (`operate/job_runner/src/infra_drift.rs`).
pub const INFRA_DRIFT: &str = "infra-drift";
/// Every dependency's license against `standards/licenses.toml`
/// (`operate/job_runner/src/licenses.rs`).
pub const LICENSES: &str = "licenses";
/// gitleaks over every commit on every branch and tag
/// (`operate/job_runner/src/secrets_history.rs`).
pub const SECRETS_HISTORY: &str = "secrets-history";
/// Every live site's evals and the repo's rules, daily
/// (`operate/job_runner`, `evals-observe`).
pub const LIVE_CHECKS: &str = "evals-observe";
/// Every eval that runs before a release (evals decision 0002).
pub const AUTOMATED_EVALS: &str = "automated-evals";
/// Every production check only a person can do.
pub const HUMAN_EVALS: &str = "human-evals";

/// The live account and what our addresses answer, against the code and the
/// threat models
/// (`operate/job_engine/src/public_surfaces.rs`).
pub const PUBLIC_SURFACES: &str = "public-surfaces";

/// The daily cleanup of old Pages deployments
/// (`operate/job_engine/src/retire.rs`). It deletes, so it has a light and no
/// **Run now** (pane decision 0006).
pub const RETIRE_RESOURCES: &str = "retire-resources";

/// The jobs a row may name. A slice, not a counted array: two pull requests that
/// each add a job would merge cleanly and leave the count wrong.
pub const JOBS: &[&str] = &[
    DEPENDENCY_AUDIT,
    WORKFLOW_AUDIT,
    INFRA_DRIFT,
    LICENSES,
    SECRETS_HISTORY,
    PUBLIC_SURFACES,
    RETIRE_RESOURCES,
    USAGE,
    BILLING,
    LIVE_CHECKS,
    AUTOMATED_EVALS,
    HUMAN_EVALS,
];

/// The report `job`'s light reads, `reports/<this>.json`. The three eval lights
/// share one: the eval results.
#[must_use]
pub fn report_name(job: &str) -> &str {
    if matches!(job, LIVE_CHECKS | AUTOMATED_EVALS | HUMAN_EVALS) {
        REQUIREMENTS
    } else {
        job
    }
}

/// How many packages or resources a reason names before it says how many more there are.
const NAMED: usize = 3;

/// `dependency-audit.json`, version 1.
#[derive(Deserialize)]
struct DependencyAudit {
    taken_at: String,
    packages_checked: usize,
    advisories: Vec<Advisory>,
    errors: Vec<String>,
}

#[derive(Deserialize)]
struct Advisory {
    package: String,
    version: String,
}

/// `workflow-audit.json`, version 1.
#[derive(Deserialize)]
struct WorkflowAudit {
    taken_at: String,
    worst: Option<String>,
    errors: Vec<String>,
}

/// `infra-drift.json`, version 1.
#[derive(Deserialize)]
struct InfraDrift {
    taken_at: String,
    stacks: Vec<StackDrift>,
}

#[derive(Deserialize)]
struct StackDrift {
    stack: String,
    drifted: Vec<String>,
    error: Option<String>,
}

/// `licenses.json` and `secrets-history.json`, version 1
/// (`operate/job_runner/src/problems.rs`).
#[derive(Deserialize)]
struct Problems {
    taken_at: String,
    problems: Vec<String>,
    error: Option<String>,
}

/// `public-surfaces.json`, version 3, without the inventory.
#[derive(Deserialize)]
struct PublicSurfaces {
    taken_at: String,
    findings: Vec<String>,
    /// Missing before version 3.
    #[serde(default)]
    mismatches: Vec<String>,
    errors: Vec<String>,
}

/// `retire-resources.json`, version 2, without what each deployment was.
#[derive(Deserialize)]
struct Retired {
    taken_at: String,
    projects: usize,
    deleted: Vec<serde::de::IgnoredAny>,
    kept: usize,
    errors: Vec<String>,
}

/// What `job`'s report says, from what the bucket answered: the report,
/// `None` before the job's first one, or why it couldn't be read.
#[must_use]
pub fn lookup(job: &str, answer: Result<Option<String>, String>) -> Lookup {
    let text = match answer {
        Err(why) => return Lookup::Failed(why),
        Ok(None) => return Lookup::NoAnswer(format!("no report yet: {job} hasn't run")),
        Ok(Some(text)) => text,
    };
    let read = match job {
        DEPENDENCY_AUDIT => serde_json::from_str(&text).map(|r| dependencies(&r)),
        WORKFLOW_AUDIT => serde_json::from_str(&text).map(|r| workflows(&r)),
        INFRA_DRIFT => serde_json::from_str(&text).map(|r| drift(&r)),
        LICENSES => serde_json::from_str(&text).map(|r| licenses(&r)),
        SECRETS_HISTORY => serde_json::from_str(&text).map(|r| secrets_history(&r)),
        PUBLIC_SURFACES => serde_json::from_str(&text).map(|r| public_surfaces(&r)),
        RETIRE_RESOURCES => serde_json::from_str(&text).map(|r| retired(&r)),
        USAGE => serde_json::from_str(&text).map(|r| usage(&r)),
        BILLING => serde_json::from_str(&text).map(|r| billing(&r)),
        LIVE_CHECKS => serde_json::from_str(&text).map(|r| live_checks(&r)),
        AUTOMATED_EVALS => serde_json::from_str(&text).map(|r| automated(&r)),
        HUMAN_EVALS => serde_json::from_str(&text).map(|r| human(&r)),
        _ => return Lookup::NoAnswer(format!("pane doesn't know the job {job}")),
    };
    read.unwrap_or_else(|e| Lookup::NoAnswer(format!("{job}'s report can't be read: {e}")))
}

fn dependencies(report: &DependencyAudit) -> Lookup {
    let checked = report.packages_checked;
    // One package can have the same fault under two advisory ids, so count
    // packages.
    let hit: BTreeSet<String> = report
        .advisories
        .iter()
        .map(|a| format!("{} {}", a.package, a.version))
        .collect();
    let (light, reason) = if let Some(why) = report.errors.first() {
        (Health::Red, format!("couldn't check every package: {why}"))
    } else if checked == 0 {
        (Health::Red, "found no packages to check".to_owned())
    } else if hit.is_empty() {
        (
            Health::Green,
            format!("no advisories in {checked} packages"),
        )
    } else {
        let have = if hit.len() == 1 { "has" } else { "have" };
        (
            Health::Amber,
            format!(
                "{} of {checked} packages {have} an advisory: {}",
                hit.len(),
                named(hit.iter())
            ),
        )
    };
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

/// The first few names, then how many more there are.
pub(crate) fn named<'a>(names: impl ExactSizeIterator<Item = &'a String>) -> String {
    let more = names.len().saturating_sub(NAMED);
    let mut said: Vec<String> = names.take(NAMED).cloned().collect();
    if more > 0 {
        said.push(format!("{more} more"));
    }
    said.join(", ")
}

/// Drift comes first: it is a finding whatever another stack's check did.
fn drift(report: &InfraDrift) -> Lookup {
    let drifted: Vec<String> = report
        .stacks
        .iter()
        .flat_map(|s| s.drifted.iter().map(|at| format!("{at} ({})", s.stack)))
        .collect();
    let broken: Vec<String> = report
        .stacks
        .iter()
        .filter_map(|s| Some(format!("{}: {}", s.stack, s.error.as_ref()?)))
        .collect();
    let mut said = Vec::new();
    if !drifted.is_empty() {
        said.push(format!(
            "live settings differ from the code's last apply: {}",
            named(drifted.iter())
        ));
    }
    if !broken.is_empty() {
        said.push(format!("couldn't check {}", broken.join("; ")));
    }
    let (light, reason) = if report.stacks.is_empty() {
        (Health::Red, "found no stacks to check".to_owned())
    } else if said.is_empty() {
        let stacks = report.stacks.len();
        (Health::Green, format!("no drift in {stacks} stacks"))
    } else {
        (Health::Red, said.join("; "))
    };
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

/// Red for an item at its budget and for anything the job couldn't read.
fn usage(report: &UsageReport) -> Lookup {
    let items = report.items.iter().map(|i| (i.item.clone(), &*i.status));
    let (light, reason) = metered(
        items,
        report.errors.first(),
        "every free allowance is within our budget",
    );
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

/// Red for a vendor over its budget and for one the job couldn't read.
fn billing(report: &BillingReport) -> Lookup {
    let items = report
        .items
        .iter()
        .map(|i| (format!("{} {}", i.vendor, i.check), &*i.status));
    let (light, reason) = metered(items, None, "every bill read is within its budget");
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

/// The light for rows of names and statuses ([`row_light`]), every problem
/// said in one reason, worst first.
fn metered<'a>(
    items: impl Iterator<Item = (String, &'a str)>,
    error: Option<&String>,
    well: &str,
) -> (Health, String) {
    let (mut red, mut amber, mut unread) = (Vec::new(), Vec::new(), Vec::new());
    let mut rows = 0;
    for (name, status) in items {
        rows += 1;
        match row_light(status).0 {
            Health::Red => red.push(name),
            Health::Amber => amber.push(name),
            Health::Grey => unread.push(name),
            Health::Green => {}
        }
    }
    let mut said = Vec::new();
    if !red.is_empty() {
        said.push(format!("needs a look: {}", named(red.iter())));
    }
    if let Some(why) = error {
        said.push(format!("couldn't read everything: {why}"));
    } else if !unread.is_empty() {
        said.push(format!("couldn't read {}", named(unread.iter())));
    } else if rows == 0 {
        said.push("the report has no rows".to_owned());
    }
    let light = if !said.is_empty() {
        Health::Red
    } else if amber.is_empty() {
        return (Health::Green, well.to_owned());
    } else {
        Health::Amber
    };
    if !amber.is_empty() {
        said.push(format!("close to budget: {}", named(amber.iter())));
    }
    (light, said.join("; "))
}

fn licenses(report: &Problems) -> Lookup {
    problems(
        report,
        "every dependency's license is allowed",
        "breaks the license rules",
        "couldn't check the licenses",
    )
}

fn secrets_history(report: &Problems) -> Lookup {
    problems(
        report,
        "no secret in any commit",
        "a secret was committed",
        "couldn't scan the history",
    )
}

/// Red for a problem and for a check that didn't finish.
fn problems(report: &Problems, well: &str, found: &str, broken: &str) -> Lookup {
    let (light, reason) = if let Some(why) = &report.error {
        (Health::Red, format!("{broken}: {why}"))
    } else if report.problems.is_empty() {
        (Health::Green, well.to_owned())
    } else {
        let named = named(report.problems.iter());
        (Health::Red, format!("{found}: {named}"))
    };
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

/// A finding comes first: it is one whatever else couldn't be read.
fn public_surfaces(report: &PublicSurfaces) -> Lookup {
    let mut said = Vec::new();
    if !report.findings.is_empty() {
        said.push(format!(
            "public without the code or a threat model saying so: {}",
            named(report.findings.iter())
        ));
    }
    if !report.mismatches.is_empty() {
        said.push(format!(
            "live but not as its threat model says: {}",
            named(report.mismatches.iter())
        ));
    }
    if let Some(why) = report.errors.first() {
        said.push(format!("couldn't check everything: {why}"));
    }
    let (light, reason) = if said.is_empty() {
        let well = "everything public is in the code and a threat model";
        (Health::Green, well.to_owned())
    } else {
        (Health::Red, said.join("; "))
    };
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

/// Red when something old may have stayed: it couldn't be read or deleted.
fn retired(report: &Retired) -> Lookup {
    let (deleted, kept) = (report.deleted.len(), report.kept);
    let (light, reason) = if let Some(why) = report.errors.first() {
        let more = match report.errors.len() - 1 {
            0 => String::new(),
            n => format!("; {n} more"),
        };
        (
            Health::Red,
            format!("couldn't clean up everything: {why}{more}"),
        )
    } else if report.projects == 0 {
        (Health::Red, "found no Pages projects to look at".to_owned())
    } else {
        let what = if deleted == 1 {
            "deployment"
        } else {
            "deployments"
        };
        (
            Health::Green,
            format!("deleted {deleted} old {what} and kept {kept}"),
        )
    };
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

fn workflows(report: &WorkflowAudit) -> Lookup {
    let (light, reason) = match (report.errors.first(), &report.worst) {
        (Some(why), _) => (Health::Red, format!("couldn't check the workflows: {why}")),
        (None, Some(worst)) => (
            Health::Amber,
            format!("a workflow has a finding, the worst of {worst} severity"),
        ),
        (None, None) => (Health::Green, "no findings in any workflow".to_owned()),
    };
    Lookup::Reported {
        light,
        reason,
        at: report.taken_at.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "2026-12-24T10:30:03.123Z";

    fn said(job: &str, json: &str) -> Lookup {
        lookup(job, Ok(Some(json.replace("AT", AT))))
    }

    fn reported(light: Health, reason: &str) -> Lookup {
        Lookup::Reported {
            light,
            reason: reason.into(),
            at: AT.into(),
        }
    }

    #[test]
    fn advisories_are_amber_and_name_the_packages() {
        assert_eq!(
            said(
                DEPENDENCY_AUDIT,
                r#"{"version":1,"taken_at":"AT","packages_checked":2165,"advisories":[],"errors":[]}"#
            ),
            reported(Health::Green, "no advisories in 2165 packages")
        );
        let advisory = |package: &str, id: &str| {
            format!(
                r#"{{"ecosystem":"npm","package":"{package}","version":"1.0.0","id":"{id}","modified":""}}"#
            )
        };
        let report = |found: &[String]| {
            let found = found.join(",");
            said(
                DEPENDENCY_AUDIT,
                &format!(
                    r#"{{"version":1,"taken_at":"AT","packages_checked":9,"advisories":[{found}],"errors":[]}}"#
                ),
            )
        };
        assert_eq!(
            report(&[advisory("a", "GHSA-1"), advisory("a", "RUSTSEC-1")]),
            reported(Health::Amber, "1 of 9 packages has an advisory: a 1.0.0")
        );
        let many: Vec<_> = ["a", "b", "c", "d", "e"].map(|p| advisory(p, "X")).into();
        assert_eq!(
            report(&many),
            reported(
                Health::Amber,
                "5 of 9 packages have an advisory: a 1.0.0, b 1.0.0, c 1.0.0, 2 more"
            )
        );
    }

    #[test]
    fn a_dependency_audit_that_missed_something_is_red() {
        assert_eq!(
            said(
                DEPENDENCY_AUDIT,
                r#"{"taken_at":"AT","packages_checked":9,"advisories":[],"errors":["HTTP 503","x"]}"#
            ),
            reported(Health::Red, "couldn't check every package: HTTP 503")
        );
        assert_eq!(
            said(
                DEPENDENCY_AUDIT,
                r#"{"taken_at":"AT","packages_checked":0,"advisories":[],"errors":[]}"#
            ),
            reported(Health::Red, "found no packages to check")
        );
    }

    #[test]
    fn workflow_findings_are_amber_and_a_broken_audit_red() {
        let audit = |worst: &str, errors: &str| {
            said(
                WORKFLOW_AUDIT,
                &format!(
                    r#"{{"version":1,"taken_at":"AT","commit":"c","worst":{worst},"log_key":"l","errors":[{errors}]}}"#
                ),
            )
        };
        assert_eq!(
            audit("null", ""),
            reported(Health::Green, "no findings in any workflow")
        );
        assert_eq!(
            audit(r#""high""#, ""),
            reported(
                Health::Amber,
                "a workflow has a finding, the worst of high severity"
            )
        );
        assert_eq!(
            audit("null", r#""it was killed""#),
            reported(Health::Red, "couldn't check the workflows: it was killed")
        );
    }

    #[test]
    fn drift_or_a_stack_not_checked_is_red() {
        let report = |stacks: &str| {
            said(
                INFRA_DRIFT,
                &format!(r#"{{"version":1,"taken_at":"AT","stacks":[{stacks}]}}"#),
            )
        };
        let stack = |name: &str, drifted: &str, error: &str| {
            format!(
                r#"{{"stack":"{name}","commit":"c","drifted":[{drifted}],"error":{error},"log_key":"l"}}"#
            )
        };
        let quiet = stack("auth0", "", "null");
        assert_eq!(
            report(&[quiet.clone(), stack("github", "", "null")].join(",")),
            reported(Health::Green, "no drift in 2 stacks")
        );
        assert_eq!(
            report(&[quiet, stack("github", r#""a.b""#, "null")].join(",")),
            reported(
                Health::Red,
                "live settings differ from the code's last apply: a.b (github)"
            )
        );
        let both = [
            stack("auth0", r#""a","b","c","d""#, "null"),
            stack("github", "", r#""exit 1""#),
        ];
        assert_eq!(
            report(&both.join(",")),
            reported(
                Health::Red,
                "live settings differ from the code's last apply: a (auth0), b (auth0), c (auth0), 1 more; couldn't check github: exit 1"
            )
        );
        assert_eq!(
            report(""),
            reported(Health::Red, "found no stacks to check")
        );
    }

    #[test]
    fn a_license_problem_or_an_audit_cut_short_is_red() {
        let report = |problems: &str, error: &str| {
            said(
                LICENSES,
                &format!(
                    r#"{{"version":1,"taken_at":"AT","commit":"c","problems":[{problems}],"log_key":"l","error":{error}}}"#
                ),
            )
        };
        assert_eq!(
            report("", "null"),
            reported(Health::Green, "every dependency's license is allowed")
        );
        assert_eq!(
            report(r#""LIC-001 a/Cargo.lock: b@1.0.0""#, "null"),
            reported(
                Health::Red,
                "breaks the license rules: LIC-001 a/Cargo.lock: b@1.0.0"
            )
        );
        assert_eq!(
            report("", r#""exit 1""#),
            reported(Health::Red, "couldn't check the licenses: exit 1")
        );
    }

    #[test]
    fn a_secret_in_history_or_a_scan_cut_short_is_red() {
        let report = |problems: &str, error: &str| {
            said(
                SECRETS_HISTORY,
                &format!(
                    r#"{{"version":1,"taken_at":"AT","commit":"c","problems":[{problems}],"log_key":"l","error":{error}}}"#
                ),
            )
        };
        assert_eq!(
            report("", "null"),
            reported(Health::Green, "no secret in any commit")
        );
        assert_eq!(
            report(r#""github-pat in a.txt at 012345678""#, "null"),
            reported(
                Health::Red,
                "a secret was committed: github-pat in a.txt at 012345678"
            )
        );
        assert_eq!(
            report("", r#""exit 1""#),
            reported(Health::Red, "couldn't scan the history: exit 1")
        );
    }

    #[test]
    fn something_public_that_nothing_claims_or_a_read_that_failed_is_red() {
        let report = |findings: &str, errors: &str| {
            said(
                PUBLIC_SURFACES,
                &format!(
                    r#"{{"version":2,"taken_at":"AT","findings":[{findings}],"warnings":["kept"],"errors":[{errors}],"hosts":[]}}"#
                ),
            )
        };
        assert_eq!(
            report("", ""),
            reported(
                Health::Green,
                "everything public is in the code and a threat model"
            )
        );
        assert_eq!(
            report(r#""Worker `x` is deployed""#, r#""Workers: HTTP 503""#),
            reported(
                Health::Red,
                "public without the code or a threat model saying so: Worker `x` is deployed; couldn't check everything: Workers: HTTP 503"
            )
        );
        assert_eq!(
            said(
                PUBLIC_SURFACES,
                r#"{"version":3,"taken_at":"AT","findings":[],"mismatches":["app: surface `site` answered 500"],"asked":9,"warnings":[],"errors":[],"hosts":[]}"#
            ),
            reported(
                Health::Red,
                "live but not as its threat model says: app: surface `site` answered 500"
            )
        );
    }

    #[test]
    fn a_cleanup_that_missed_something_is_red() {
        let report = |projects: usize, deleted: &str, errors: &str| {
            said(
                RETIRE_RESOURCES,
                &format!(
                    r#"{{"version":2,"taken_at":"AT","projects":{projects},"deleted":[{deleted}],"kept":7,"errors":[{errors}]}}"#
                ),
            )
        };
        let old = r#"{"project":"p","id":"d","environment":"preview","branch":"b","age_days":15}"#;
        assert_eq!(
            report(8, "", ""),
            reported(Health::Green, "deleted 0 old deployments and kept 7")
        );
        assert_eq!(
            report(8, old, ""),
            reported(Health::Green, "deleted 1 old deployment and kept 7")
        );
        assert_eq!(
            report(8, old, r#""HTTP 403","x","y""#),
            reported(
                Health::Red,
                "couldn't clean up everything: HTTP 403; 2 more"
            )
        );
        assert_eq!(
            report(0, "", ""),
            reported(Health::Red, "found no Pages projects to look at")
        );
    }

    #[test]
    fn a_free_tier_at_its_budget_or_not_read_is_red() {
        let report = |statuses: &[(&str, &str)], errors: &str| {
            let items: Vec<String> = statuses
                .iter()
                .map(|(item, status)| {
                    format!(r#"{{"item":"{item}","used":1,"limit":"5","status":"{status}"}}"#)
                })
                .collect();
            said(
                USAGE,
                &format!(
                    r#"{{"version":2,"taken_at":"AT","items":[{}],"errors":[{errors}]}}"#,
                    items.join(",")
                ),
            )
        };
        assert_eq!(
            report(&[("D1 databases", "green")], ""),
            reported(Health::Green, "every free allowance is within our budget")
        );
        assert_eq!(
            report(&[("D1 databases", "yellow"), ("R2 buckets", "green")], ""),
            reported(Health::Amber, "close to budget: D1 databases")
        );
        assert_eq!(
            report(&[("D1 databases", "yellow"), ("R2 buckets", "red")], ""),
            reported(
                Health::Red,
                "needs a look: R2 buckets; close to budget: D1 databases"
            )
        );
        assert_eq!(
            report(&[("R2 buckets", "skipped")], r#""R2 buckets: HTTP 403""#),
            reported(
                Health::Red,
                "couldn't read everything: R2 buckets: HTTP 403"
            )
        );
        assert_eq!(
            report(&[], ""),
            reported(Health::Red, "the report has no rows")
        );
    }

    #[test]
    fn a_bill_over_budget_or_not_read_is_red() {
        let report = |status: &str| {
            said(
                BILLING,
                &format!(
                    r#"{{"version":1,"taken_at":"AT","items":[{{"vendor":"Cloudflare","check":"billed 2026-12","status":"{status}","detail":"d"}}]}}"#
                ),
            )
        };
        assert_eq!(
            report("green"),
            reported(Health::Green, "every bill read is within its budget")
        );
        assert_eq!(
            report("yellow"),
            reported(Health::Amber, "close to budget: Cloudflare billed 2026-12")
        );
        assert_eq!(
            report("red"),
            reported(Health::Red, "needs a look: Cloudflare billed 2026-12")
        );
        assert_eq!(
            report("skipped"),
            reported(Health::Red, "couldn't read Cloudflare billed 2026-12")
        );
    }

    #[test]
    fn no_report_is_no_answer_and_an_unreadable_bucket_is_a_failure() {
        for &job in JOBS {
            for answer in [None, Some("{}".to_owned()), Some("<html>".to_owned())] {
                assert!(matches!(lookup(job, Ok(answer)), Lookup::NoAnswer(_)));
            }
            assert!(matches!(
                lookup(job, Err("no binding".into())),
                Lookup::Failed(_)
            ));
        }
        assert!(matches!(said("nope", "{}"), Lookup::NoAnswer(_)));
    }
}
