//! Pure-Rust OSV (`api.osv.dev`) dependency vulnerability audit
//! (`operate/issues/jobs-dependency-audit.md`).
//!
//! Replaces the daily `cargo-deny` / `npm audit` portion of
//! `.github/workflows/all-dependency-audit.yml` with zero-shell HTTP batch
//! queries against `https://api.osv.dev/v1/querybatch`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// OSV batch query endpoint (free public API, no credentials required).
pub const OSV_QUERYBATCH_URL: &str = "https://api.osv.dev/v1/querybatch";

/// Maximum queries per OSV `querybatch` HTTP request (OSV allows up to 1,000).
pub const OSV_BATCH_SIZE: usize = 500;

/// Embedded TSV snapshot of deduplicated `(ecosystem, name, version)` tuples
/// built from the monorepo's `Cargo.lock` and `package-lock.json` files.
const EMBEDDED_PACKAGES_TSV: &str = include_str!(concat!(env!("OUT_DIR"), "/packages.tsv"));

/// One third-party dependency to check against OSV.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub ecosystem: String,
    pub name: String,
    pub version: String,
}

/// One vulnerability advisory returned by OSV.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Advisory {
    pub ecosystem: String,
    pub package: String,
    pub version: String,
    pub id: String,
    pub modified: String,
}

/// Version-1 `dependency-audit.json` report persisted at `GET /v1/records/dependency-audit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyAuditReport {
    pub version: u32,
    pub taken_at: String,
    pub packages_checked: usize,
    pub advisories: Vec<Advisory>,
    pub errors: Vec<String>,
}

impl DependencyAuditReport {
    /// One-line summary for `RunRecord.summary`.
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "dependency-audit: {} package(s) checked, {} advisory(ies), {} error(s)",
            self.packages_checked,
            self.advisories.len(),
            self.errors.len()
        )
    }
}

/// Loads the embedded `(ecosystem, name, version)` package snapshot built by `build.rs`.
#[must_use]
pub fn embedded_packages() -> Vec<Package> {
    EMBEDDED_PACKAGES_TSV
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let ecosystem = parts.next()?.trim();
            let name = parts.next()?.trim();
            let version = parts.next()?.trim();
            if ecosystem.is_empty() || name.is_empty() || version.is_empty() {
                return None;
            }
            Some(Package {
                ecosystem: ecosystem.to_string(),
                name: name.to_string(),
                version: version.to_string(),
            })
        })
        .collect()
}

/// Builds an OSV `/v1/querybatch` JSON request body for `batch`.
#[must_use]
pub fn build_querybatch(batch: &[Package]) -> String {
    let queries: Vec<Value> = batch
        .iter()
        .map(|p| {
            json!({
                "package": { "name": p.name, "ecosystem": p.ecosystem },
                "version": p.version,
            })
        })
        .collect();
    json!({ "queries": queries }).to_string()
}

/// Parses an OSV `/v1/querybatch` response aligned positionally with `batch`.
pub fn parse_querybatch_response(batch: &[Package], body: &str) -> Result<Vec<Advisory>, String> {
    let v: Value = serde_json::from_str(body).map_err(|e| format!("invalid JSON: {e}"))?;
    let results = v["results"]
        .as_array()
        .ok_or_else(|| "OSV response missing `results` array".to_string())?;
    let mut out = Vec::new();
    for (pkg, res) in batch.iter().zip(results.iter()) {
        for vuln in res["vulns"].as_array().into_iter().flatten() {
            if let Some(id) = vuln["id"].as_str() {
                out.push(Advisory {
                    ecosystem: pkg.ecosystem.clone(),
                    package: pkg.name.clone(),
                    version: pkg.version.clone(),
                    id: id.to_string(),
                    modified: vuln["modified"].as_str().unwrap_or("").to_string(),
                });
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_packages_captures_repo_dependencies() {
        let pkgs = embedded_packages();
        assert!(
            !pkgs.is_empty(),
            "build.rs should index Cargo.lock / package-lock.json"
        );
        assert!(
            pkgs.iter()
                .any(|p| p.ecosystem == "crates.io" && p.name == "serde"),
            "serde from Cargo.lock must be indexed"
        );
    }

    #[test]
    fn builds_and_parses_osv_querybatch() {
        let batch = vec![
            Package {
                ecosystem: "crates.io".into(),
                name: "serde".into(),
                version: "1.0.230".into(),
            },
            Package {
                ecosystem: "npm".into(),
                name: "lodash".into(),
                version: "4.17.15".into(),
            },
        ];
        let req = build_querybatch(&batch);
        let parsed: Value = serde_json::from_str(&req).unwrap();
        assert_eq!(parsed["queries"].as_array().unwrap().len(), 2);
        assert_eq!(parsed["queries"][1]["package"]["ecosystem"], "npm");

        let resp = r#"{"results":[{},{"vulns":[{"id":"GHSA-jf85-cpcp-j695","modified":"2026-01-01T00:00:00Z"}]}]}"#;
        let adv = parse_querybatch_response(&batch, resp).unwrap();
        assert_eq!(adv.len(), 1);
        assert_eq!(adv[0].package, "lodash");
        assert_eq!(adv[0].id, "GHSA-jf85-cpcp-j695");
    }
}
