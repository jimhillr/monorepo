//! Pure-Rust Cloudflare Pages temporary deployment retirement
//! (`operate/issues/jobs-retire-resources.md`, `standards/docs/resources.md`).
//!
//! Ports the Cloudflare Pages deployment cleanup from
//! `.github/workflows/all-retire-resources.yml` and `chores/src/retire.rs`
//! into zero-shell Rust so `jimhillr-operate-jobs` runs it natively (branch
//! deletion stays on GitHub Actions' `all-delete-branches.yml` per PR #1701 so
//! the job engine holds zero GitHub write credentials).
//!
//! Rules (zero data loss, zero downtime):
//! - Production deployments older than 30 days are deleted, **never** the
//!   project's `canonical` deployment.
//! - Preview deployments older than 14 days are deleted, keeping the newest
//!   preview deployment of any branch in `open_branches`.
//! - Any deployment with an unreadable `created_on` date is skipped.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Days a Pages preview deployment is kept.
pub const PREVIEW_DAYS: i64 = 14;
/// Days a non-current Pages production deployment is kept.
pub const PRODUCTION_DAYS: i64 = 30;

/// One Cloudflare Pages project and its deployments.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagesProject {
    pub name: String,
    pub canonical: String,
    pub deployments: Vec<Deployment>,
}

/// One Cloudflare Pages deployment.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deployment {
    pub id: String,
    pub environment: String,
    pub branch: String,
    pub created_on: String,
}

/// One deployment planned for deletion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteDeployment {
    pub project: String,
    pub id: String,
    pub environment: String,
    pub branch: String,
    pub age_days: i64,
}

/// Version-1 `retire-resources.json` report persisted at `GET /v1/records/retire-resources`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetireReport {
    pub version: u32,
    pub taken_at: String,
    pub today: String,
    pub planned: Vec<DeleteDeployment>,
    pub deleted: u32,
    pub failed: u32,
    pub kept: u32,
    pub unreadable: Vec<String>,
}

impl RetireReport {
    /// One-line summary for `RunRecord.summary`.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "retire-resources: {} planned, {} deleted, {} failed, {} kept",
            self.planned.len(),
            self.deleted,
            self.failed,
            self.kept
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

/// Plans which Cloudflare Pages deployments to delete as of `today` (`YYYY-MM-DD`).
/// Returns `(planned_deletes, kept_count, unreadable_items)`.
#[must_use]
pub fn plan_pages_deletions(
    projects: &[PagesProject],
    open_branches: &BTreeSet<String>,
    today: &str,
) -> (Vec<DeleteDeployment>, u32, Vec<String>) {
    let Some(today_day) = day_number(today) else {
        return (Vec::new(), 0, vec![format!("invalid today date: {today}")]);
    };

    let mut deletes = Vec::new();
    let mut kept = 0u32;
    let mut unreadable = Vec::new();

    for project in projects {
        // Track the newest preview deployment id for each branch in `open_branches`.
        let mut newest_open: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
        for dep in &project.deployments {
            if dep.environment == "preview" && open_branches.contains(&dep.branch) {
                let entry = newest_open
                    .entry(dep.branch.as_str())
                    .or_insert((dep.created_on.as_str(), dep.id.as_str()));
                if dep.created_on.as_str() > entry.0 {
                    *entry = (dep.created_on.as_str(), dep.id.as_str());
                }
            }
        }
        let protected_previews: BTreeSet<&str> = newest_open.values().map(|(_, id)| *id).collect();

        for dep in &project.deployments {
            let Some(created_day) = day_number(&dep.created_on) else {
                unreadable.push(format!(
                    "{}/{}: unreadable created_on `{}`",
                    project.name, dep.id, dep.created_on
                ));
                continue;
            };
            let age = today_day - created_day;
            let should_delete = match dep.environment.as_str() {
                "production" => dep.id != project.canonical && age > PRODUCTION_DAYS,
                "preview" => !protected_previews.contains(dep.id.as_str()) && age > PREVIEW_DAYS,
                _ => false,
            };
            if should_delete {
                deletes.push(DeleteDeployment {
                    project: project.name.clone(),
                    id: dep.id.clone(),
                    environment: dep.environment.clone(),
                    branch: dep.branch.clone(),
                    age_days: age,
                });
            } else {
                kept = kept.saturating_add(1);
            }
        }
    }

    (deletes, kept, unreadable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_number_computes_exact_differences() {
        let a = day_number("2026-12-01T00:00:00Z").unwrap();
        let b = day_number("2026-12-21T16:00:00Z").unwrap();
        assert_eq!(b - a, 20);
        assert_eq!(day_number("not-a-date"), None);
    }

    #[test]
    fn keeps_canonical_production_and_newest_open_preview() {
        let projects = vec![PagesProject {
            name: "jimhillr-www".into(),
            canonical: "prod-live".into(),
            deployments: vec![
                Deployment {
                    id: "prod-live".into(),
                    environment: "production".into(),
                    branch: "main".into(),
                    created_on: "2026-01-01T00:00:00Z".into(),
                },
                Deployment {
                    id: "prod-old".into(),
                    environment: "production".into(),
                    branch: "main".into(),
                    created_on: "2026-11-01T00:00:00Z".into(),
                },
                Deployment {
                    id: "prev-open-newest".into(),
                    environment: "preview".into(),
                    branch: "feat-a".into(),
                    created_on: "2026-11-10T00:00:00Z".into(),
                },
                Deployment {
                    id: "prev-open-older".into(),
                    environment: "preview".into(),
                    branch: "feat-a".into(),
                    created_on: "2026-11-01T00:00:00Z".into(),
                },
                Deployment {
                    id: "prev-closed-old".into(),
                    environment: "preview".into(),
                    branch: "feat-closed".into(),
                    created_on: "2026-11-15T00:00:00Z".into(),
                },
                Deployment {
                    id: "prev-recent".into(),
                    environment: "preview".into(),
                    branch: "feat-new".into(),
                    created_on: "2026-12-15T00:00:00Z".into(),
                },
            ],
        }];
        let open = BTreeSet::from(["feat-a".to_string()]);
        let (deletes, kept, unreadable) = plan_pages_deletions(&projects, &open, "2026-12-21");
        assert!(unreadable.is_empty());
        assert_eq!(kept, 3); // prod-live, prev-open-newest, prev-recent
        let ids: Vec<&str> = deletes.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, vec!["prod-old", "prev-open-older", "prev-closed-old"]);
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
