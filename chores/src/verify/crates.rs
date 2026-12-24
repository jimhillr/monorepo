//! Which crates to prove: the ones each project's `docs/verification.toml`
//! lists (FV-001), with how many harnesses their tracked sources hold.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

const LIST: &str = "docs/verification.toml";

#[derive(Debug, Deserialize)]
struct File {
    #[serde(rename = "crate", default)]
    crates: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct Entry {
    path: String,
}

/// One listed crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// Its folder, from the repo root.
    pub path: String,
    /// Kani harnesses in its tracked sources.
    pub harnesses: usize,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub listed: Vec<Listed>,
    /// Files with harnesses that belong to no listed crate.
    pub unlisted: Vec<String>,
}

/// The crate folder an entry names: `path` is relative to the project, and
/// `.` is the project itself.
fn crate_dir(list: &str, path: &str) -> String {
    let project = list.strip_suffix(LIST).unwrap_or_default();
    let path = path.trim_end_matches('/');
    if path == "." {
        project.trim_end_matches('/').to_string()
    } else {
        format!("{project}{path}")
    }
}

/// How many harnesses a source file holds: `#[kani::proof]` and
/// `#[kani::proof_for_contract(..)]` attributes on their own line.
pub fn harnesses(text: &str) -> usize {
    text.lines()
        .filter(|l| l.trim_start().starts_with("#[kani::proof"))
        .count()
}

/// Gives each file's harnesses to the deepest listed crate that holds it.
pub fn assign(mut listed: Vec<Listed>, files: &[(String, usize)]) -> Found {
    let mut unlisted = Vec::new();
    for (file, count) in files.iter().filter(|(_, n)| *n > 0) {
        let owner = listed
            .iter_mut()
            .filter(|c| {
                file.strip_prefix(&c.path)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
            .max_by_key(|c| c.path.len());
        match owner {
            Some(c) => c.harnesses += count,
            None => unlisted.push(file.clone()),
        }
    }
    Found { listed, unlisted }
}

fn tracked(root: &Path, pathspecs: &[&str]) -> Result<Vec<String>> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z", "--"])
        .args(pathspecs)
        .output()
        .context("running git ls-files")?;
    ensure!(
        out.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&out.stdout)
        .split_terminator('\0')
        .map(str::to_string)
        .collect())
}

fn read(root: &Path, path: &str) -> Result<String> {
    std::fs::read_to_string(root.join(path)).with_context(|| format!("reading {path}"))
}

pub fn find(root: &Path) -> Result<Found> {
    let mut listed = Vec::new();
    for list in tracked(root, &["*/docs/verification.toml"])? {
        let file: File =
            toml::from_str(&read(root, &list)?).with_context(|| format!("parsing {list}"))?;
        for entry in file.crates {
            let path = crate_dir(&list, &entry.path);
            ensure!(
                root.join(&path).join("Cargo.toml").is_file(),
                "FV-001: {list} lists {}, but {path} has no Cargo.toml",
                entry.path
            );
            listed.push(Listed { path, harnesses: 0 });
        }
    }
    let mut files = Vec::new();
    for path in tracked(root, &["*.rs"])? {
        let count = harnesses(&read(root, &path)?);
        files.push((path, count));
    }
    Ok(assign(listed, &files))
}
