//! Running typos and reading its JSON lines.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// The pinned typos version: one dictionary for everyone. Bump it here
/// only, and fix what the new dictionary finds in the same PR.
pub const VERSION: &str = "1.53.0";

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Typo {
    pub path: String,
    #[serde(default)]
    pub line_num: u64,
    #[serde(rename = "typo")]
    pub word: String,
    #[serde(default)]
    pub corrections: Vec<String>,
}

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    #[serde(flatten)]
    typo: Option<Typo>,
}

/// The findings in typos' `--format json` output.
pub fn parse(output: &str) -> Vec<Typo> {
    output
        .lines()
        .filter_map(|l| serde_json::from_str::<Line>(l).ok())
        .filter(|l| l.kind == "typo")
        .filter_map(|l| l.typo)
        .map(|mut t| {
            if let Some(p) = t.path.strip_prefix("./") {
                t.path = p.to_string();
            }
            t
        })
        .collect()
}

fn works(cmd: &[&str]) -> bool {
    let Some((first, rest)) = cmd.split_first() else {
        return false;
    };
    Command::new(first)
        .args(rest)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains(VERSION))
}

/// The command that runs the pinned typos: `typos` on PATH when it is
/// that version, else `mise exec typos@VERSION`.
fn command() -> Option<Vec<String>> {
    let spec = format!("typos@{VERSION}");
    let mise = ["mise", "exec", spec.as_str(), "--", "typos"];
    if works(&["typos"]) {
        Some(vec!["typos".into()])
    } else if works(&mise) {
        Some(mise.iter().map(ToString::to_string).collect())
    } else {
        None
    }
}

/// SPL-004: what to do when typos can't run. In CI it fails the check;
/// elsewhere (a cloud sandbox that can't download it) it warns, and PR CI
/// runs the check.
pub fn missing_is_ok() -> bool {
    let ci = std::env::var_os("CI").is_some();
    let level = if ci { "error" } else { "warning" };
    eprintln!(
        "{level}[SPL-004] typos {VERSION} isn't installed and mise couldn't fetch it, \
         so spelling wasn't checked{}",
        if ci {
            ""
        } else {
            "; PR CI checks it. Say so in the PR"
        }
    );
    !ci
}

/// Run typos over `projects` (or the whole repo). `None` when it can't run.
pub fn run(root: &Path, projects: &[String]) -> Result<Option<Vec<Typo>>> {
    let Some(cmd) = command() else {
        return Ok(None);
    };
    let (first, rest) = cmd.split_first().context("empty typos command")?;
    let mut c = Command::new(first);
    c.current_dir(root)
        .args(rest)
        .args(["--format", "json", "--config", ".typos.toml"]);
    if projects.is_empty() {
        c.arg(".");
    } else {
        c.args(projects);
    }
    let out = c.output().context("running typos")?;
    // typos exits 2 when it finds typos.
    if !matches!(out.status.code(), Some(0 | 2)) {
        bail!(
            "typos failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(Some(parse(&String::from_utf8_lossy(&out.stdout))))
}
