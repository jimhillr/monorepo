//! The crates in a `Cargo.lock` and their licenses, from `cargo metadata` (it
//! fetches each crate's manifest, so it needs the network the first time).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use license_rules::Package;
use license_rules::built::FUZZING;
use license_rules::lockfile;
use serde::Deserialize;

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
    target: Option<String>,
}

impl NodeDep {
    /// Whether any of the ways it is asked for counts, by `kind`. One under
    /// `cfg(fuzzing)` never does.
    fn counts(&self, kind: impl Fn(Option<&str>) -> bool) -> bool {
        self.dep_kinds.is_empty()
            || self
                .dep_kinds
                .iter()
                .any(|k| k.target.as_deref() != Some(FUZZING) && kind(k.kind.as_deref()))
    }
}

/// Runs `cargo metadata --locked` beside a lockfile, with every feature on: a
/// lockfile holds them all, and some of what we ship is built with one that is
/// off by default (a desktop app).
pub fn cargo(root: &Path, lock: &str) -> Result<Vec<Package>> {
    let path = root.join(lock);
    let dir = path.parent().unwrap_or(root);
    let out = Command::new("cargo")
        .current_dir(dir)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--all-features",
        ])
        .output()
        .context("running cargo metadata")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let last = err
            .lines()
            .rfind(|l| l.starts_with("error"))
            .unwrap_or("cargo metadata failed");
        if last.contains("lock file") {
            bail!("{last}; {}", lockfile::fix(lock));
        }
        bail!("{last}");
    }
    cargo_from_json(&String::from_utf8_lossy(&out.stdout))
}

/// The packages in `cargo metadata` output, without our own (path) crates.
pub fn cargo_from_json(json: &str) -> Result<Vec<Package>> {
    let meta: Metadata = serde_json::from_str(json).context("reading cargo metadata output")?;
    let shipped = cargo_shipped(&meta);
    let mut built_by = built_by(&meta);
    Ok(meta
        .packages
        .into_iter()
        .filter(|p| p.source.is_some())
        .map(|p| Package {
            ecosystem: "cargo",
            shipped: shipped.contains(&p.id),
            built_by: built_by.remove(&p.id).unwrap_or_default(),
            name: p.name,
            version: p.version,
            license: p.license,
        })
        .collect())
}

/// Who builds in each package, by its id (`Package::built_by`).
fn built_by(meta: &Metadata) -> BTreeMap<String, Vec<String>> {
    let packages: BTreeMap<&str, &CargoPackage> =
        meta.packages.iter().map(|p| (p.id.as_str(), p)).collect();
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in meta.resolve.iter().flat_map(|r| &r.nodes) {
        let by = packages.get(node.id.as_str());
        let ours = by.is_none_or(|p| p.source.is_none());
        let name = by.map_or(node.id.as_str(), |p| p.name.as_str());
        for dep in &node.deps {
            if ours || dep.counts(|kind| kind != Some("dev")) {
                out.entry(dep.pkg.clone())
                    .or_default()
                    .push(name.to_string());
            }
        }
    }
    out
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
                .filter(|d| d.counts(|kind| kind.is_none()))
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
