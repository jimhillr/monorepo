//! Favicons: every project has an icon in the jimhillr favicon system
//! (design_system/docs/favicons.md).
//!
//!   FAV-001  A project (a top-level folder with a `mise.toml`) has no
//!            `docs/favicon.toml`, or it breaks the system's rules.
//!   FAV-002  A generated SVG (`docs/favicon.svg` or an `.svg` output) is
//!            missing or doesn't match its `favicon.toml`, or a PNG or ICO
//!            output is missing.
//!
//! The SVGs are composed here from the shared `design_system_favicon`
//! crate. PNG and ICO need a rasterizer, so this only checks they exist;
//! design_system's CI checks their bytes (`favicons check`).

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::Result;
use design_system_favicon::{Format, load};
use serde::Serialize;

use crate::user_docs::projects;

/// One problem found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub rule: &'static str,
    pub project: String,
    pub message: String,
}

/// What `chores favicons` found.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub passing: Vec<String>,
    pub findings: Vec<Finding>,
}

const FIX: &str = "write or fix it, then run `mise run favicons` in design_system";

/// Check one project.
fn check_project(root: &Path, project: &str) -> Vec<Finding> {
    let finding = |rule, message: String| Finding {
        rule,
        project: project.to_string(),
        message,
    };
    let icons = match load(root, project) {
        Ok(i) => i,
        Err(problems) => {
            return problems
                .into_iter()
                .map(|p| finding("FAV-001", format!("{p}; {FIX}")))
                .collect();
        }
    };
    let mut out = Vec::new();
    for c in &icons {
        let mut svgs = vec![c.svg_file.clone()];
        for o in &c.icon.output {
            let path = format!("{project}/{}", o.path);
            match o.format() {
                Ok(Format::Svg) => svgs.push(path),
                Ok(_) if !root.join(&path).is_file() => {
                    out.push(finding("FAV-002", format!("{path} is missing; {FIX}")));
                }
                _ => {}
            }
        }
        for path in svgs {
            if fs::read_to_string(root.join(&path)).ok().as_deref() != Some(c.rounded.as_str()) {
                out.push(finding(
                    "FAV-002",
                    format!("{path} is missing or stale; {FIX}"),
                ));
            }
        }
    }
    out
}

/// Check every project.
///
/// # Errors
/// The repo root can't be read.
pub fn check(root: &Path) -> Result<Report> {
    let mut report = Report::default();
    for project in projects(root)? {
        let found = check_project(root, &project);
        if found.is_empty() {
            report.passing.push(project);
        } else {
            report.findings.extend(found);
        }
    }
    Ok(report)
}

/// The report as text.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    for f in &report.findings {
        let _ = writeln!(out, "{} {}: {}", f.rule, f.project, f.message);
    }
    let _ = writeln!(
        out,
        "favicons: {} project(s) passing, {} finding(s)",
        report.passing.len(),
        report.findings.len()
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = r##"motif = "a sun"
sky = "#2b6cb0"
art = '<circle cx="16" cy="14" r="6" fill="{ink}"/>'

[[output]]
path = "web/favicon.svg"

[[output]]
path = "web/favicon.ico"
"##;

    fn project(root: &Path, name: &str, spec: Option<&str>) {
        let docs = root.join(name).join("docs");
        fs::create_dir_all(&docs).unwrap();
        fs::write(root.join(name).join("mise.toml"), "").unwrap();
        fs::write(docs.join("project.toml"), "plane = \"product\"\n").unwrap();
        if let Some(s) = spec {
            fs::write(docs.join("favicon.toml"), s).unwrap();
        }
    }

    fn rules(r: &Report) -> Vec<&str> {
        r.findings.iter().map(|f| f.rule).collect()
    }

    #[test]
    fn a_project_without_a_spec_fails() {
        let dir = tempfile::tempdir().unwrap();
        project(dir.path(), "a", None);
        let r = check(dir.path()).unwrap();
        assert_eq!(rules(&r), ["FAV-001"]);
        assert!(render(&r).contains("a: a: no docs/favicon.toml"));
    }

    #[test]
    fn stale_and_missing_outputs_fail_until_rendered() {
        let dir = tempfile::tempdir().unwrap();
        project(dir.path(), "a", Some(SPEC));
        let r = check(dir.path()).unwrap();
        // docs/favicon.svg, web/favicon.svg and web/favicon.ico.
        assert_eq!(rules(&r), ["FAV-002", "FAV-002", "FAV-002"]);

        let icons = load(dir.path(), "a").unwrap();
        fs::create_dir_all(dir.path().join("a/web")).unwrap();
        for path in ["a/docs/favicon.svg", "a/web/favicon.svg"] {
            fs::write(dir.path().join(path), &icons[0].rounded).unwrap();
        }
        fs::write(dir.path().join("a/web/favicon.ico"), b"x").unwrap();
        let r = check(dir.path()).unwrap();
        assert!(r.findings.is_empty(), "{:?}", r.findings);
        assert_eq!(r.passing, ["a"]);
    }

    #[test]
    fn a_broken_drawing_fails() {
        let dir = tempfile::tempdir().unwrap();
        project(
            dir.path(),
            "a",
            Some(&SPEC.replace("<circle", "<image href=\"x\"")),
        );
        let r = check(dir.path()).unwrap();
        assert!(
            rules(&r).iter().all(|r| *r == "FAV-001"),
            "{:?}",
            r.findings
        );
    }
}
