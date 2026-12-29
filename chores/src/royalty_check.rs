//! `chores royalty-check`: every project's `royalty.toml`, checked with
//! `royalty check` (the royalty project; the format is in
//! `royalty/docs/royalty-toml.md`, the rule in
//! `standards/docs/configuration.md`). Ported from
//! `standards/scripts/royalty-check.sh` (code quality phase 2, QUAL-404).
//!
//!   ROY-001  A project (a directory with a mise.toml, not the repo root)
//!            has no royalty.toml.
//!   RTOML-*  A finding `royalty check` reports for a project's file.
//!
//! Errors fail the check, warnings are only printed. It fails closed: a
//! royalty CLI that doesn't build, or that stops without an answer, is an
//! error of its own (exit 2), never a pass.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

const MANIFEST: &str = "royalty/Cargo.toml";

/// What the check found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The finding lines, as printed.
    pub findings: Vec<String>,
    /// How many of them are errors.
    pub errors: usize,
    /// How many royalty.toml files were checked.
    pub files: usize,
}

impl Report {
    fn error(&mut self, line: String) {
        self.findings.push(line);
        self.errors += 1;
    }

    /// Adds what `royalty check` printed for one file. Only its finding
    /// lines count; its `royalty check: ...` summary is dropped.
    fn add(&mut self, file: &str, code: Option<i32>, stdout: &str, stderr: &str) -> Result<()> {
        let before = self.errors;
        for line in stdout.lines() {
            if line.starts_with("error[") {
                self.error(line.to_string());
            } else if line.starts_with("warning[") {
                self.findings.push(line.to_string());
            }
        }
        self.files += 1;
        // 0 is clean and 1 is findings; anything else is no answer at all.
        let found = self.errors > before;
        ensure!(
            matches!((code, found), (Some(0), false) | (Some(1), true)),
            "`royalty check {file}` gave no answer (exit {}): {}",
            code.map_or_else(|| "by signal".to_string(), |c| c.to_string()),
            stderr.trim()
        );
        Ok(())
    }
}

/// Every project directory: each tracked `mise.toml` below the root.
fn projects(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--", "*/mise.toml"])
        .output()
        .context("running git ls-files")?;
    ensure!(
        out.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|f| f.strip_suffix("/mise.toml"))
        .map(ToString::to_string)
        .collect())
}

/// The royalty CLI: pull request CI's prebuilt one, or built here, where
/// cargo put it. Compiler errors
/// go straight to our stderr.
fn build(root: &Path) -> Result<PathBuf> {
    if let Some(royalty) = crate::prebuilt::find("royalty") {
        return Ok(royalty);
    }
    let out = Command::new("cargo")
        .args(["build", "--quiet", "--manifest-path", MANIFEST])
        .args(["-p", "royalty_cli"])
        .arg("--message-format=json-render-diagnostics")
        .current_dir(root)
        .stderr(std::process::Stdio::inherit())
        .output()
        .context("running cargo build")?;
    if !out.status.success() {
        bail!(
            "the royalty CLI does not build, so no royalty.toml was checked; see the output above"
        );
    }
    executable(&String::from_utf8_lossy(&out.stdout))
        .context("cargo built royalty_cli but named no `royalty` program")
}

/// The `royalty` program in cargo's JSON messages.
fn executable(messages: &str) -> Option<PathBuf> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|message| message["target"]["name"] == "royalty")
        .find_map(|message| message["executable"].as_str().map(PathBuf::from))
}

pub fn check(root: &Path) -> Result<Report> {
    let mut report = Report::default();
    let mut files = Vec::new();
    for project in projects(root)? {
        let file = format!("{project}/royalty.toml");
        if root.join(&file).is_file() {
            files.push(file);
        } else {
            report.error(format!(
                "error[ROY-001] {project} has no royalty.toml; add one with a [project] name and \
                 description (standards/docs/configuration.md)"
            ));
        }
    }
    if files.is_empty() {
        return Ok(report);
    }
    let royalty = build(root)?;
    for file in files {
        let out = Command::new(&royalty)
            .args(["check", &file])
            .current_dir(root)
            .output()
            .with_context(|| format!("running {}", royalty.display()))?;
        report.add(
            &file,
            out.status.code(),
            &String::from_utf8_lossy(&out.stdout),
            &String::from_utf8_lossy(&out.stderr),
        )?;
    }
    Ok(report)
}

pub fn render(report: &Report) -> String {
    let mut text = String::new();
    for line in &report.findings {
        let _ = writeln!(text, "{line}");
    }
    let files = report.files;
    let _ = if report.findings.is_empty() {
        writeln!(text, "royalty check: ok ({files} royalty.toml files)")
    } else {
        writeln!(
            text,
            "royalty check: {} finding(s), {} error(s), in {files} royalty.toml files",
            report.findings.len(),
            report.errors
        )
    };
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warnings_are_kept_and_do_not_count_as_errors() {
        let mut report = Report::default();
        let out = "warning[RTOML-009] a/royalty.toml: odd\nroyalty check: a/royalty.toml: 0 error(s), 1 warning(s)\n";
        report.add("a/royalty.toml", Some(0), out, "").unwrap();
        assert_eq!(report.errors, 0);
        assert_eq!(
            render(&report),
            "warning[RTOML-009] a/royalty.toml: odd\nroyalty check: 1 finding(s), 0 error(s), in 1 royalty.toml files\n"
        );
    }

    #[test]
    fn a_run_without_an_answer_is_an_error() {
        for code in [Some(1), Some(2), Some(101), None] {
            let error = Report::default()
                .add("a/royalty.toml", code, "", "royalty: can't read it")
                .unwrap_err()
                .to_string();
            assert!(error.contains("royalty: can't read it"), "{error}");
        }
        // Findings don't excuse a crash after them.
        assert!(
            Report::default()
                .add("a/royalty.toml", Some(101), "error[RTOML-001] a: bad\n", "")
                .is_err()
        );
    }

    #[test]
    fn finds_the_program_in_cargo_messages() {
        let messages = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"royalty_model"},"executable":null}"#,
            "\n",
            r#"{"reason":"compiler-artifact","target":{"name":"royalty"},"executable":"/t/debug/royalty"}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#,
        );
        assert_eq!(executable(messages), Some("/t/debug/royalty".into()));
        assert_eq!(executable(""), None);
    }
}
