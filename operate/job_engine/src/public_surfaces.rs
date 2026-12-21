//! Pure-Rust Cloudflare public-surfaces inventory and deny-by-default audit
//! (`operate/issues/jobs-public-surfaces.md`).
//!
//! Ports the Cloudflare account collection from `standards/scripts/threat-live.sh surfaces`
//! into zero-shell Rust so `jimhillr-operate-jobs` runs the weekly audit and
//! persists a version-1 JSON report (including the exact `LiveAccount` shape
//! `risk_cli surfaces --live` consumes) at `GET /v1/records/public-surfaces`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One Worker's live `workers.dev` and preview-URL settings (`risk_model::surfaces::LiveWorker`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveWorker {
    pub name: String,
    pub workers_dev: bool,
    pub previews: bool,
}

/// One Pages project's live custom domains (`risk_model::surfaces::LivePages`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LivePages {
    pub name: String,
    #[serde(default)]
    pub domains: Vec<String>,
}

/// One Cloudflare Access application (`risk_model::surfaces::LiveAccessApp`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveAccessApp {
    pub name: String,
    pub domain: String,
}

/// Live Cloudflare account snapshot matching `risk_model::surfaces::LiveAccount`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveAccount {
    pub subdomain: Option<String>,
    pub workers: Vec<LiveWorker>,
    pub pages: Vec<LivePages>,
    pub access: Option<Vec<LiveAccessApp>>,
}

/// One deny-by-default finding on the live Cloudflare account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceFinding {
    pub rule: String,
    pub resource: String,
    pub message: String,
}

/// Version-1 `public-surfaces.json` report persisted at `GET /v1/records/public-surfaces`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicSurfacesReport {
    pub version: u32,
    pub taken_at: String,
    pub errors: u32,
    pub findings: Vec<SurfaceFinding>,
    pub live: LiveAccount,
}

impl PublicSurfacesReport {
    /// One-line summary for `RunRecord.summary`.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "public-surfaces: {} worker(s), {} pages project(s), {} finding(s)",
            self.live.workers.len(),
            self.live.pages.len(),
            self.errors
        )
    }
}

/// Parses `GET /accounts/{id}/workers/subdomain`.
pub fn parse_workers_subdomain(body: &str) -> Result<Option<String>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(v["result"]["subdomain"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned))
}

/// Parses `GET /accounts/{id}/workers/scripts/{name}/subdomain`.
pub fn parse_worker_subdomain(name: &str, body: &str) -> Result<LiveWorker, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    Ok(LiveWorker {
        name: name.to_string(),
        workers_dev: v["result"]["enabled"].as_bool().unwrap_or(false),
        previews: v["result"]["previews_enabled"].as_bool().unwrap_or(false),
    })
}

/// Parses one page of `GET /accounts/{id}/pages/projects?per_page=10&page=N`.
pub fn parse_pages_projects_page(body: &str) -> Result<Vec<LivePages>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    let out = v["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let name = p["name"].as_str()?.to_string();
            let domains = p["domains"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|d| d.as_str().map(ToOwned::to_owned))
                .collect();
            Some(LivePages { name, domains })
        })
        .collect();
    Ok(out)
}

/// Parses `GET /accounts/{id}/access/apps`.
pub fn parse_access_apps(body: &str) -> Result<Vec<LiveAccessApp>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("Cloudflare API error: {}", v["errors"]));
    }
    let out = v["result"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let name = a["name"].as_str()?.to_string();
            let domain = a["domain"].as_str()?.to_string();
            Some(LiveAccessApp { name, domain })
        })
        .collect();
    Ok(out)
}

/// Audits `live` for deny-by-default violations (`THR-013`: Worker preview URLs
/// left enabled) and builds a version-1 [`PublicSurfacesReport`].
#[must_use]
pub fn evaluate_live_account(
    live: LiveAccount,
    taken_at: impl Into<String>,
) -> PublicSurfacesReport {
    let mut findings = Vec::new();
    for w in &live.workers {
        if w.previews {
            findings.push(SurfaceFinding {
                rule: "THR-013".to_string(),
                resource: w.name.clone(),
                message: format!(
                    "Worker `{}` has Cloudflare preview URLs enabled (must be false)",
                    w.name
                ),
            });
        }
    }
    let errors = findings.len() as u32;
    PublicSurfacesReport {
        version: 1,
        taken_at: taken_at.into(),
        errors,
        findings,
        live,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cloudflare_surface_endpoints() {
        assert_eq!(
            parse_workers_subdomain(r#"{"success":true,"result":{"subdomain":"jim-hill-r"}}"#),
            Ok(Some("jim-hill-r".to_string()))
        );
        assert_eq!(
            parse_worker_subdomain(
                "jimhillr-pane",
                r#"{"success":true,"result":{"enabled":true,"previews_enabled":false}}"#
            ),
            Ok(LiveWorker {
                name: "jimhillr-pane".to_string(),
                workers_dev: true,
                previews: false,
            })
        );
        assert_eq!(
            parse_pages_projects_page(
                r#"{"success":true,"result":[{"name":"jimhillr-www","domains":["www.jimhillr.com"]}]}"#
            ),
            Ok(vec![LivePages {
                name: "jimhillr-www".to_string(),
                domains: vec!["www.jimhillr.com".to_string()],
            }])
        );
        assert_eq!(
            parse_access_apps(
                r#"{"success":true,"result":[{"name":"pane","domain":"pane.jimhillr.com"}]}"#
            ),
            Ok(vec![LiveAccessApp {
                name: "pane".to_string(),
                domain: "pane.jimhillr.com".to_string(),
            }])
        );
    }

    #[test]
    fn flags_worker_with_previews_enabled() {
        let live = LiveAccount {
            subdomain: Some("jim-hill-r".to_string()),
            workers: vec![
                LiveWorker {
                    name: "jimhillr-ok".to_string(),
                    workers_dev: false,
                    previews: false,
                },
                LiveWorker {
                    name: "jimhillr-open".to_string(),
                    workers_dev: true,
                    previews: true,
                },
            ],
            pages: vec![],
            access: None,
        };
        let report = evaluate_live_account(live, "2026-12-21T14:20:00Z");
        assert_eq!(report.errors, 1);
        assert_eq!(report.findings[0].rule, "THR-013");
        assert_eq!(report.findings[0].resource, "jimhillr-open");
    }
}
