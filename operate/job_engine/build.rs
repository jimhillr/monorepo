//! Builds in what the jobs need from the monorepo's files, so they hold no
//! forge token and clone nothing at runtime: the deduplicated third-party
//! `(ecosystem, name, version)` tuples of every `Cargo.lock` and
//! `package-lock.json` (`src/osv.rs`), and every file the public surfaces
//! inventory reads (`src/public_surfaces.rs`).

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(&manifest_dir);

    let mut packages: BTreeSet<(String, String, String)> = BTreeSet::new();
    walk(repo_root, 0, &mut packages);

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap_or_default());
    let mut tsv = String::new();
    for (eco, name, ver) in &packages {
        tsv.push_str(eco);
        tsv.push('\t');
        tsv.push_str(name);
        tsv.push('\t');
        tsv.push_str(ver);
        tsv.push('\n');
    }
    let _ = fs::write(out_dir.join("packages.tsv"), tsv);

    let mut files = Vec::new();
    surface_files(repo_root, "", &mut files);
    files.sort();
    let mut rust = String::from("pub static FILES: &[(&str, &str)] = &[\n");
    for path in &files {
        let full = repo_root.join(path);
        println!("cargo:rerun-if-changed={}", full.display());
        let full = full.display().to_string();
        rust.push_str(&format!("    ({path:?}, include_str!({full:?})),\n"));
    }
    rust.push_str("];\n");
    let _ = fs::write(out_dir.join("surface_files.rs"), rust);
}

/// Folders of build output and installed packages, never the repo's files.
fn generated(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | "dist" | "build" | ".wrangler"
    )
}

/// The repo-relative path of every file the public surfaces inventory reads.
fn surface_files(root: &Path, dir: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root.join(dir)) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if dir.is_empty() {
            name.clone()
        } else {
            format!("{dir}/{name}")
        };
        match entry.file_type() {
            Ok(t) if t.is_dir() && !generated(&name) && !name.starts_with('.') => {
                surface_files(root, &path, out);
            }
            Ok(t) if t.is_file() && risk_model::inventory_reads(&path) => out.push(path),
            _ => {}
        }
    }
}

fn walk(dir: &Path, depth: usize, out: &mut BTreeSet<(String, String, String)>) {
    if depth > 3 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if path.is_dir() {
            if generated(name_str) {
                continue;
            }
            walk(&path, depth + 1, out);
        } else if name_str == "Cargo.lock" {
            println!("cargo:rerun-if-changed={}", path.display());
            if let Ok(text) = fs::read_to_string(&path) {
                collect_cargo_lock(&text, out);
            }
        } else if name_str == "package-lock.json" {
            println!("cargo:rerun-if-changed={}", path.display());
            if let Ok(text) = fs::read_to_string(&path) {
                collect_package_lock(&text, out);
            }
        }
    }
}

fn collect_cargo_lock(text: &str, out: &mut BTreeSet<(String, String, String)>) {
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    let mut has_source = false;

    let flush = |n: &mut Option<String>,
                 v: &mut Option<String>,
                 src: &mut bool,
                 out: &mut BTreeSet<(String, String, String)>| {
        if *src && let (Some(name), Some(ver)) = (n.take(), v.take()) {
            out.insert(("crates.io".to_string(), name, ver));
        }
        *n = None;
        *v = None;
        *src = false;
    };

    for raw in text.lines() {
        let line = raw.trim();
        if line == "[[package]]" {
            flush(&mut name, &mut version, &mut has_source, out);
            continue;
        }
        if let Some(rest) = line.strip_prefix("name = \"") {
            name = rest.strip_suffix('"').map(ToOwned::to_owned);
        } else if let Some(rest) = line.strip_prefix("version = \"") {
            version = rest.strip_suffix('"').map(ToOwned::to_owned);
        } else if line.starts_with("source = \"") {
            has_source = true;
        }
    }
    flush(&mut name, &mut version, &mut has_source, out);
}

fn collect_package_lock(text: &str, out: &mut BTreeSet<(String, String, String)>) {
    // Lightweight line scanner for npm lockfile v2/v3 `"node_modules/<pkg>": { "version": "..." }`.
    let mut current_pkg: Option<String> = None;
    let mut depth_after_pkg = 0i32;

    for raw in text.lines() {
        let line = raw.trim();
        if current_pkg.is_none() {
            if let Some(rest) = line.strip_prefix('"')
                && let Some((key, after)) = rest.split_once("\": {")
                && let Some(pkg) = key.rsplit("node_modules/").next()
                && key.contains("node_modules/")
                && !pkg.is_empty()
            {
                current_pkg = Some(pkg.to_string());
                depth_after_pkg = 1 - after.matches('}').count() as i32;
                if depth_after_pkg <= 0 {
                    current_pkg = None;
                }
            }
            continue;
        }

        if depth_after_pkg == 1
            && let Some(rest) = line.strip_prefix("\"version\": \"")
            && let Some(ver) = rest.split('"').next()
            && !ver.is_empty()
            && let Some(pkg) = current_pkg.take()
        {
            out.insert(("npm".to_string(), pkg, ver.to_string()));
            continue;
        }

        depth_after_pkg += line.matches('{').count() as i32;
        depth_after_pkg -= line.matches('}').count() as i32;
        if depth_after_pkg <= 0 {
            current_pkg = None;
        }
    }
}
