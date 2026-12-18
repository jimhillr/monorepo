//! Checks deployed app code for public-GitHub dependencies that break when
//! `jimhillr/monorepo` goes private (`forge/issues/private-github-phase-6-public-dependencies.md`):
//!
//! - `PRV-001`: anonymous `api.github.com` reads in browser/client/eval code
//!   (server-side Cloudflare Workers that authenticate via GitHub App are
//!   allowed).
//! - `PRV-002`: hardcoded `github.com/jimhillr/monorepo` links in deployed app
//!   source files (outside `#[cfg(test)]` modules).
//!
//! Existing findings listed in `standards/private-ready-baseline.toml` are
//! suppressed so the baseline only shrinks to zero before Phase 7 flips
//! repository visibility.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// One private-repo readiness finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub rule: String,
    pub message: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct Baseline {
    #[serde(default)]
    entry: Vec<BaselineEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
struct BaselineEntry {
    file: String,
    rule: String,
}

/// Output of `chores private-ready`.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub errors: Vec<Finding>,
    pub baselined: usize,
}

/// Deployed app prefixes whose non-test source files must not depend on a
/// public GitHub repository.
const DEPLOYED_PREFIXES: &[&str] = &[
    "bear_down/web/src/",
    "bear_down/cli/src/",
    "cahokia/web/src/",
    "cookbook/web/src/",
    "controlled_chaos/src/",
    "controlled_chaos/evals.toml",
    "design_system/preview/src/",
    "jimhillr/www/src/",
    "pane/web/src/",
    "pane/model/src/",
    "sparkhill/blue_eel/",
    "sparkhill/website/",
];

/// Internal apps whose only user (Jim) signs in through Cloudflare Access
/// and has read access to the private repository, so links into it keep
/// working after the flip. `PRV-002` does not apply to them; `PRV-001`
/// still does (their browsers must not make anonymous API reads).
const PRV002_EXEMPT_PREFIXES: &[&str] = &["pane/web/src/", "pane/model/src/"];

/// Whether `rule` applies to the file at `rel`.
fn applies(rel: &str, rule: &str) -> bool {
    !(rule == "PRV-002" && PRV002_EXEMPT_PREFIXES.iter().any(|p| rel.starts_with(p)))
}

/// Checks all tracked deployed-app source files under `root`.
pub fn check(root: &Path) -> Result<Report> {
    let files = tracked_files(root)?;
    let baseline = load_baseline(root)?;
    let mut errors = Vec::new();
    let mut baselined = 0usize;

    for rel in &files {
        if !is_checked_path(rel) {
            continue;
        }
        let Ok(text) = fs::read_to_string(root.join(rel)) else {
            continue;
        };
        for f in scan_source(rel, &text) {
            if !applies(rel, &f.rule) {
                continue;
            }
            let key = BaselineEntry {
                file: f.file.clone(),
                rule: f.rule.clone(),
            };
            if baseline.contains(&key) {
                baselined += 1;
            } else {
                errors.push(f);
            }
        }
    }

    Ok(Report { errors, baselined })
}

/// Generates a TOML baseline covering every current finding.
pub fn generate_baseline_toml(root: &Path) -> Result<String> {
    let files = tracked_files(root)?;
    let mut entries = BTreeSet::new();
    for rel in &files {
        if !is_checked_path(rel) {
            continue;
        }
        if let Ok(text) = fs::read_to_string(root.join(rel)) {
            for f in scan_source(rel, &text) {
                if !applies(rel, &f.rule) {
                    continue;
                }
                entries.insert(BaselineEntry {
                    file: f.file,
                    rule: f.rule,
                });
            }
        }
    }

    let mut out = String::from(
        "# Remaining public-GitHub dependencies in deployed code (forge Phase 6).\n\
         # This baseline only shrinks; clear every entry before flipping GitHub private.\n\n",
    );
    for e in entries {
        out.push_str(&format!(
            "[[entry]]\nfile = \"{}\"\nrule = \"{}\"\n\n",
            e.file, e.rule
        ));
    }
    Ok(out)
}

/// Formats a human-readable summary of `report`.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    for e in &report.errors {
        out.push_str(&format!(
            "error[{}] {}:{}: {}\n",
            e.rule, e.file, e.line, e.message
        ));
    }
    if report.errors.is_empty() {
        out.push_str(&format!(
            "private-ready: ok ({} baselined)\n",
            report.baselined
        ));
    } else {
        out.push_str(&format!(
            "private-ready: {} error(s), {} baselined\n",
            report.errors.len(),
            report.baselined
        ));
    }
    out
}

fn is_checked_path(rel: &str) -> bool {
    if rel.contains("/tests/") || rel.ends_with("_tests.rs") {
        return false;
    }
    DEPLOYED_PREFIXES.iter().any(|p| rel.starts_with(p))
}

fn load_baseline(root: &Path) -> Result<BTreeSet<BaselineEntry>> {
    let path = root.join("standards/private-ready-baseline.toml");
    if !path.exists() {
        return Ok(BTreeSet::new());
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let parsed: Baseline =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    Ok(parsed.entry.into_iter().collect())
}

fn tracked_files(root: &Path) -> Result<Vec<String>> {
    let output = Command::new("git")
        .args(["ls-files"])
        .current_dir(root)
        .output()
        .context("running git ls-files for private-ready check")?;
    if !output.status.success() {
        anyhow::bail!("git ls-files failed");
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

/// Scans a source file outside `#[cfg(test)]` modules and comments for
/// anonymous `api.github.com` reads (`PRV-001`) and `github.com/jimhillr/monorepo`
/// links (`PRV-002`).
#[must_use]
pub fn scan_source(file: &str, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let is_rust = file.ends_with(".rs");
    for (idx, raw) in text.lines().enumerate() {
        let trimmed = raw.trim();
        if is_rust && trimmed.starts_with("#[cfg(test)]") {
            // Stop at unit-test module at the bottom of a Rust source file.
            break;
        }
        if trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.contains("api.github.com") {
            out.push(Finding {
                file: file.to_string(),
                line: idx + 1,
                rule: "PRV-001".to_string(),
                message: "anonymous api.github.com reference in deployed code breaks when repo is private"
                    .to_string(),
            });
        }
        if trimmed.contains("github.com/jimhillr/monorepo") {
            out.push(Finding {
                file: file.to_string(),
                line: idx + 1,
                rule: "PRV-002".to_string(),
                message: "public github.com/jimhillr/monorepo link in deployed code breaks when repo is private"
                    .to_string(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prv002_skips_access_gated_pane_but_prv001_still_applies() {
        assert!(!applies("pane/web/src/main.rs", "PRV-002"));
        assert!(!applies("pane/model/src/lib.rs", "PRV-002"));
        assert!(applies("pane/web/src/main.rs", "PRV-001"));
        assert!(applies("bear_down/web/src/main.rs", "PRV-002"));
    }

    #[test]
    fn flags_public_github_reads_and_links_but_ignores_tests_and_comments() {
        let src = r#"
// https://github.com/jimhillr/monorepo/blob/main/README.md
const API: &str = "https://api.github.com/repos/jimhillr/monorepo/pulls";
const DOC: &str = "https://github.com/jimhillr/monorepo/blob/main/app/README.md";

#[cfg(test)]
mod tests {
    const TEST_URL: &str = "https://github.com/jimhillr/monorepo/pull/1";
}
"#;
        let findings = scan_source("pane/web/src/main.rs", src);
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].rule, "PRV-001");
        assert_eq!(findings[1].rule, "PRV-002");
    }
}
