//! The daily cleanup of old Cloudflare Pages deployments ("Temporary
//! resources" in `standards/docs/resources.md`). They are rebuilt from git, so
//! nobody is asked. Pane's **Temporary resources** light reads the report.
//!
//! - A preview deployment goes after 14 days. Pull requests make none, so no
//!   open one needs its preview kept.
//! - A production deployment goes after 30 days, never the project's current
//!   one, and none at all when Cloudflare names no current one.
//! - One whose date can't be read stays, and the report says so.
//!
//! Retired resources Jim approved for deletion, and branches, are still
//! `.github/workflows/all-retire-resources.yml`
//! (`operate/issues/jobs-retire-resources.md`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Days a Pages preview deployment is kept.
pub const PREVIEW_DAYS: i64 = 14;
/// Days a non-current Pages production deployment is kept.
pub const PRODUCTION_DAYS: i64 = 30;
/// The most deployments one run deletes, to stay well inside Cloudflare's
/// 1,200 API calls in 5 minutes. The next day's run takes the rest.
pub const MOST_DELETES: usize = 500;
/// Pages of 25 deployments read for one project. Cloudflare lists the newest
/// first, so a list cut short hides the oldest, and is an error.
pub const DEPLOYMENT_PAGES: u32 = 100;

/// One Cloudflare Pages project and its deployments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PagesProject {
    pub name: String,
    /// The id of the current production deployment.
    pub canonical: String,
    pub deployments: Vec<Deployment>,
}

/// One Cloudflare Pages deployment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deployment {
    pub id: String,
    pub environment: String,
    pub branch: String,
    pub created_on: String,
}

/// One deployment to delete, or deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OldDeployment {
    pub project: String,
    pub id: String,
    pub environment: String,
    pub branch: String,
    pub age_days: i64,
}

/// What the rules say about the deployments that were read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// The oldest first.
    pub delete: Vec<OldDeployment>,
    pub kept: usize,
    /// What the rules couldn't decide, and so left alone.
    pub errors: Vec<String>,
}

/// `retire-resources.json`, version 2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetireReport {
    pub version: u32,
    pub taken_at: String,
    /// Pages projects whose deployments were all read.
    pub projects: usize,
    pub deleted: Vec<OldDeployment>,
    pub kept: usize,
    /// What couldn't be read, decided or deleted.
    pub errors: Vec<String>,
}

impl RetireReport {
    /// The report of a run that read nothing.
    #[must_use]
    pub fn failed(taken_at: String, why: String) -> Self {
        Self {
            version: 2,
            taken_at,
            projects: 0,
            deleted: Vec::new(),
            kept: 0,
            errors: vec![why],
        }
    }

    /// One line for the log.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "retire-resources: {} projects, {} deleted, {} kept, {} errors",
            self.projects,
            self.deleted.len(),
            self.kept,
            self.errors.len()
        )
    }
}

/// Days since 1970-01-01 (Howard Hinnant's civil-from-days formula) for the
/// `YYYY-MM-DD` date at the start of `stamp`.
#[must_use]
pub fn day_number(stamp: &str) -> Option<i64> {
    let date = stamp.get(..10)?;
    let bytes = date.as_bytes();
    if bytes.get(4) != Some(&b'-') || bytes.get(7) != Some(&b'-') {
        return None;
    }
    let y: i64 = date.get(0..4)?.parse().ok()?;
    let m: i64 = date.get(5..7)?.parse().ok()?;
    let d: i64 = date.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y_adj = y - i64::from(m <= 2);
    let era = y_adj.div_euclid(400);
    let yoe = y_adj - era * 400;
    let mp = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Parses one page of `GET /accounts/{id}/pages/projects?per_page=10&page=N`
/// into `(name, canonical_deployment_id)` pairs.
pub fn parse_pages_projects_page(body: &str) -> Result<Vec<(String, String)>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(v["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let name = p["name"].as_str()?.to_string();
            let canonical = p["canonical_deployment"]["id"]
                .as_str()
                .unwrap_or("")
                .to_string();
            Some((name, canonical))
        })
        .collect())
}

/// Parses one page of `GET /accounts/{id}/pages/projects/{name}/deployments?per_page=25&page=N`.
pub fn parse_deployments_page(body: &str) -> Result<Vec<Deployment>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(v["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| {
            Some(Deployment {
                id: d["id"].as_str()?.to_string(),
                environment: d["environment"].as_str().unwrap_or("").to_string(),
                branch: d["deployment_trigger"]["metadata"]["branch"]
                    .as_str()
                    .unwrap_or("")
                    .to_string(),
                created_on: d["created_on"].as_str().unwrap_or("").to_string(),
            })
        })
        .collect())
}

/// An error without the address it starts with, so the light reads plainly.
#[must_use]
pub fn cause(error: &str) -> &str {
    error
        .strip_prefix("GET ")
        .or_else(|| error.strip_prefix("DELETE "))
        .and_then(|rest| rest.split_once(": "))
        .map_or(error, |(_, why)| why)
}

/// Which deployments go as of `today` (`YYYY-MM-DD`).
#[must_use]
pub fn plan(projects: &[PagesProject], today: &str) -> Plan {
    let mut out = Plan::default();
    let Some(now) = day_number(today) else {
        out.errors.push(format!("{today:?} is not a date"));
        return out;
    };
    for project in projects {
        if project.canonical.is_empty()
            && project
                .deployments
                .iter()
                .any(|d| d.environment == "production")
        {
            out.errors.push(format!(
                "{}: Cloudflare names no current deployment, so every production one stays",
                project.name
            ));
        }
        for d in &project.deployments {
            let Some(created) = day_number(&d.created_on) else {
                out.errors.push(format!(
                    "{}: deployment {} has no readable date",
                    project.name, d.id
                ));
                continue;
            };
            let age_days = now - created;
            let old = match d.environment.as_str() {
                "production" => {
                    !project.canonical.is_empty()
                        && d.id != project.canonical
                        && age_days > PRODUCTION_DAYS
                }
                "preview" => d.id != project.canonical && age_days > PREVIEW_DAYS,
                _ => false,
            };
            if old {
                out.delete.push(OldDeployment {
                    project: project.name.clone(),
                    id: d.id.clone(),
                    environment: d.environment.clone(),
                    branch: d.branch.clone(),
                    age_days,
                });
            } else {
                out.kept += 1;
            }
        }
    }
    out.delete.sort_by_key(|d| std::cmp::Reverse(d.age_days));
    if out.delete.len() > MOST_DELETES {
        let left = out.delete.len() - MOST_DELETES;
        out.errors.push(format!(
            "{left} more old deployments are left for the next run"
        ));
        out.delete.truncate(MOST_DELETES);
        out.kept += left;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dep(id: &str, environment: &str, created_on: &str) -> Deployment {
        Deployment {
            id: id.into(),
            environment: environment.into(),
            branch: "main".into(),
            created_on: created_on.into(),
        }
    }

    fn site(canonical: &str, deployments: Vec<Deployment>) -> PagesProject {
        PagesProject {
            name: "site".into(),
            canonical: canonical.into(),
            deployments,
        }
    }

    fn ids(plan: &Plan) -> Vec<&str> {
        plan.delete.iter().map(|d| d.id.as_str()).collect()
    }

    #[test]
    fn day_number_computes_exact_differences() {
        let a = day_number("2026-12-01T00:00:00Z").unwrap();
        let b = day_number("2026-12-21T16:00:00Z").unwrap();
        assert_eq!(b - a, 20);
        assert_eq!(
            day_number("2028-03-01").unwrap() - day_number("2028-02-28").unwrap(),
            2
        );
        for bad in ["not-a-date", "", "2026-13-01", "2026-12-é1"] {
            assert_eq!(day_number(bad), None, "{bad}");
        }
    }

    #[test]
    fn an_error_is_said_without_its_address() {
        assert_eq!(cause("DELETE https://x/a?b=1: HTTP 403"), "HTTP 403");
        assert_eq!(cause("invalid JSON: eof"), "invalid JSON: eof");
    }

    #[test]
    fn old_deployments_go_and_the_current_one_stays_however_old() {
        let live = site(
            "current",
            vec![
                dep("current", "production", "2026-01-01T00:00:00Z"),
                dep("30-days", "production", "2026-11-21T00:00:00Z"),
                dep("31-days", "production", "2026-11-20T23:59:59Z"),
                dep("14-days", "preview", "2026-12-07T00:00:00Z"),
                dep("15-days", "preview", "2026-12-06T23:59:59Z"),
                dep("new-kind", "other", "2026-01-01T00:00:00Z"),
            ],
        );
        let plan = plan(&[live], "2026-12-21");
        assert_eq!(ids(&plan), ["31-days", "15-days"]);
        assert_eq!(plan.delete[0].age_days, 31);
        assert_eq!(plan.kept, 4);
        assert!(plan.errors.is_empty());
    }

    #[test]
    fn production_stays_when_no_deployment_is_named_as_current() {
        let live = site(
            "",
            vec![
                dep("live?", "production", "2026-01-01"),
                dep("preview", "preview", "2026-01-01"),
            ],
        );
        let found = plan(&[live], "2026-12-21");
        assert_eq!(ids(&found), ["preview"]);
        assert_eq!(found.errors.len(), 1);
        // A project nobody has deployed yet has nothing to name.
        assert_eq!(plan(&[site("", vec![])], "2026-12-21"), Plan::default());
    }

    #[test]
    fn a_date_that_cannot_be_read_deletes_nothing() {
        let live = || site("c", vec![dep("a", "preview", "")]);
        let undated = plan(&[live()], "2026-12-21");
        assert!(undated.delete.is_empty());
        assert_eq!(undated.errors, ["site: deployment a has no readable date"]);
        let lost = plan(&[live()], "soon");
        assert!(lost.delete.is_empty() && lost.errors.len() == 1);
    }

    #[test]
    fn one_run_deletes_only_so_many_the_oldest_first_and_says_so() {
        let mut deployments = vec![dep("newer", "preview", "2026-11-02"); 3];
        deployments.extend(vec![dep("older", "preview", "2026-11-01"); MOST_DELETES]);
        let plan = plan(&[site("c", deployments)], "2026-12-21");
        assert_eq!(plan.delete.len(), MOST_DELETES);
        assert!(plan.delete.iter().all(|d| d.id == "older"));
        assert_eq!(plan.kept, 3);
        assert_eq!(
            plan.errors,
            ["3 more old deployments are left for the next run"]
        );
    }

    #[test]
    fn parses_pages_projects_and_deployments_responses() {
        let projects = parse_pages_projects_page(
            r#"{"success":true,"result":[{"name":"jimhillr-www","canonical_deployment":{"id":"d1"}}]}"#,
        );
        assert_eq!(
            projects,
            Ok(vec![("jimhillr-www".to_string(), "d1".to_string())])
        );
        let deps = parse_deployments_page(
            r#"{"success":true,"result":[{"id":"d1","environment":"production","created_on":"2026-12-01T00:00:00Z","deployment_trigger":{"metadata":{"branch":"main"}}}]}"#,
        );
        assert_eq!(deps.unwrap()[0].branch, "main");
    }
}
