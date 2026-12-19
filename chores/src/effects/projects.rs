//! Which folders are Rust projects, which are checked, and which
//! clippy.toml files carry the effect list.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::Deserialize;

use super::BASELINE;

#[derive(Debug, Default, Deserialize)]
struct Baseline {
    #[serde(default)]
    projects: Vec<String>,
}

/// The Rust projects of the repo.
#[derive(Debug, Default, Clone)]
pub struct Projects {
    /// Every folder with a tracked `Cargo.lock`, from the repo root.
    pub all: BTreeSet<String>,
    /// The ones in the baseline: not checked yet.
    pub baseline: BTreeSet<String>,
    /// Every tracked clippy.toml or .clippy.toml.
    pub configs: BTreeSet<String>,
    /// Every tracked `.rs` file.
    pub sources: Vec<String>,
    /// Every tracked `Cargo.toml` and `mise.toml`.
    pub manifests: Vec<String>,
    /// The shared task files in standards/tasks/.
    pub tasks: Vec<String>,
}

impl Projects {
    /// Read the repo at `root`.
    pub fn load(root: &Path) -> Result<Self> {
        let text = fs::read_to_string(root.join(BASELINE))
            .with_context(|| format!("reading {BASELINE}"))?;
        let baseline: Baseline =
            toml::from_str(&text).with_context(|| format!("parsing {BASELINE}"))?;
        let files = tracked(root)?;
        Ok(Self::from_files(&files, baseline.projects))
    }

    /// Build from a list of tracked files and the baseline's projects.
    pub fn from_files(files: &[String], baseline: Vec<String>) -> Self {
        let mut p = Self {
            baseline: baseline.into_iter().collect(),
            ..Self::default()
        };
        for f in files {
            if f.starts_with("standards/tasks/") && super::has_ext(f, "toml") {
                p.tasks.push(f.clone());
            }
            let name = f.rsplit('/').next().unwrap_or(f);
            match name {
                "Cargo.lock" => {
                    p.all.insert(parent(f).to_string());
                }
                "clippy.toml" | ".clippy.toml" => {
                    p.configs.insert(f.clone());
                }
                "Cargo.toml" | "mise.toml" => p.manifests.push(f.clone()),
                _ if super::has_ext(name, "rs") => p.sources.push(f.clone()),
                _ => {}
            }
        }
        p
    }

    /// The project a file belongs to: the deepest project folder above it.
    pub fn owner(&self, file: &str) -> Option<&str> {
        self.all
            .iter()
            .filter(|dir| file.starts_with(&format!("{dir}/")))
            .max_by_key(|dir| dir.len())
            .map(String::as_str)
    }

    /// Whether the file belongs to a project the check covers.
    pub fn is_checked(&self, file: &str) -> bool {
        self.owner(file)
            .is_some_and(|dir| !self.baseline.contains(dir))
    }

    /// The projects the check covers.
    pub fn checked(&self) -> impl Iterator<Item = &String> {
        self.all.iter().filter(|dir| !self.baseline.contains(*dir))
    }

    /// Every clippy.toml that must carry the list: each checked project's
    /// own (clippy reads only the nearest one), and every other one inside
    /// a checked project.
    pub fn config_files(&self) -> Vec<String> {
        let mut out = BTreeSet::new();
        for dir in self.checked() {
            let dotted = format!("{dir}/.clippy.toml");
            if self.configs.contains(&dotted) {
                out.insert(dotted);
            } else {
                out.insert(format!("{dir}/clippy.toml"));
            }
        }
        for file in &self.configs {
            if self.is_checked(file) {
                out.insert(file.clone());
            }
        }
        out.into_iter().collect()
    }
}

fn parent(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn tracked(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .context("running git ls-files")?;
    anyhow::ensure!(
        out.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|l| !l.is_empty())
        .map(ToString::to_string)
        .collect())
}
