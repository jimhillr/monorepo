//! Where the packages and their licenses come from: `cargo metadata` for a
//! `Cargo.lock` (it fetches each crate's manifest, so it needs the network
//! the first time) and the `license` field npm writes into each
//! `package-lock.json` entry (no network).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// One third-party package in one lockfile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Package {
    pub ecosystem: &'static str,
    pub name: String,
    pub version: String,
    /// The SPDX expression the package declares, if any.
    pub license: Option<String>,
    /// Built into what we ship: reachable from the workspace through
    /// normal dependencies (cargo), or not `dev` (npm).
    pub shipped: bool,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<CargoPackage>,
    workspace_members: Vec<String>,
    resolve: Option<Resolve>,
}

#[derive(Deserialize)]
struct CargoPackage {
    id: String,
    name: String,
    version: String,
    license: Option<String>,
    source: Option<String>,
}

#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    #[serde(default)]
    deps: Vec<NodeDep>,
}

#[derive(Deserialize)]
struct NodeDep {
    pkg: String,
    #[serde(default)]
    dep_kinds: Vec<DepKind>,
}

#[derive(Deserialize)]
struct DepKind {
    kind: Option<String>,
}

/// Runs `cargo metadata --locked` beside a lockfile.
pub fn cargo(root: &Path, lockfile: &str) -> Result<Vec<Package>> {
    let path = root.join(lockfile);
    let dir = path.parent().unwrap_or(root);
    let out = Command::new("cargo")
        .current_dir(dir)
        .args(["metadata", "--format-version", "1", "--locked"])
        .output()
        .context("running cargo metadata")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last = err
            .lines()
            .rfind(|l| l.starts_with("error"))
            .unwrap_or("cargo metadata failed");
        bail!("{last}");
    }
    cargo_from_json(&String::from_utf8_lossy(&out.stdout))
}

/// The packages in `cargo metadata` output, without our own (path) crates.
pub fn cargo_from_json(json: &str) -> Result<Vec<Package>> {
    let meta: Metadata = serde_json::from_str(json).context("reading cargo metadata output")?;
    let shipped = cargo_shipped(&meta);
    Ok(meta
        .packages
        .into_iter()
        .filter(|p| p.source.is_some())
        .map(|p| Package {
            ecosystem: "cargo",
            shipped: shipped.contains(&p.id),
            name: p.name,
            version: p.version,
            license: p.license,
        })
        .collect())
}

/// Packages reachable from the workspace members through normal
/// dependencies (not dev or build).
fn cargo_shipped(meta: &Metadata) -> BTreeSet<String> {
    let Some(resolve) = &meta.resolve else {
        return meta.packages.iter().map(|p| p.id.clone()).collect();
    };
    let edges: BTreeMap<&str, Vec<&str>> = resolve
        .nodes
        .iter()
        .map(|n| {
            let normal = n
                .deps
                .iter()
                .filter(|d| d.dep_kinds.is_empty() || d.dep_kinds.iter().any(|k| k.kind.is_none()))
                .map(|d| d.pkg.as_str())
                .collect();
            (n.id.as_str(), normal)
        })
        .collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut todo: Vec<&str> = meta.workspace_members.iter().map(String::as_str).collect();
    while let Some(id) = todo.pop() {
        if seen.insert(id.to_string()) {
            todo.extend(edges.get(id).into_iter().flatten().copied());
        }
    }
    seen
}

#[derive(Deserialize)]
struct NpmLock {
    #[serde(default)]
    packages: BTreeMap<String, NpmEntry>,
}

#[derive(Deserialize)]
struct NpmEntry {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    license: Option<serde_json::Value>,
    #[serde(default)]
    dev: bool,
    #[serde(default)]
    link: bool,
}

/// The packages in a `package-lock.json` (v2 or v3), without the root
/// package and workspace links.
pub fn npm(json: &str) -> Result<Vec<Package>> {
    let lock: NpmLock = serde_json::from_str(json).context("reading package-lock.json")?;
    Ok(lock
        .packages
        .into_iter()
        .filter(|(key, e)| !key.is_empty() && !e.link)
        .map(|(key, e)| Package {
            ecosystem: "npm",
            name: key
                .rsplit("node_modules/")
                .next()
                .unwrap_or(&key)
                .to_string(),
            version: e.version.unwrap_or_default(),
            license: e.license.and_then(|v| match v {
                serde_json::Value::String(s) => Some(s),
                // The old `{ "type": "MIT" }` form.
                serde_json::Value::Object(o) => {
                    o.get("type").and_then(|t| t.as_str()).map(str::to_string)
                }
                _ => None,
            }),
            shipped: !e.dev,
        })
        .collect())
}
