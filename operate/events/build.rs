//! Builds every `<project>/subscriptions/<name>.toml` into the hub, so who
//! listens is what the repo says. A bad file fails the build; `chores
//! subscriptions --check` says so first, with every fault at once.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use events_envelope::subscription::{Subscription, check_all, parse};

#[expect(
    clippy::disallowed_methods,
    reason = "a build script: reads cargo's own variables and the repo's subscription files"
)]
fn main() -> Result<(), Box<dyn Error>> {
    let here = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?);
    let root = here
        .ancestors()
        .nth(2)
        .ok_or("operate/events is two below the root")?;
    let mut all = Vec::new();
    for project in fs::read_dir(root)? {
        let project = project?;
        let name = project.file_name();
        let Some(name) = name.to_str() else { continue };
        if name.starts_with('.') || !project.path().is_dir() {
            continue;
        }
        let dir = project.path().join("subscriptions");
        // Named even when it isn't there yet, so a new one is noticed.
        println!("cargo::rerun-if-changed={}", dir.display());
        if dir.is_dir() {
            read_project(name, &dir, &mut all)?;
        }
    }
    if let Some(fault) = check_all(&all).first() {
        return Err(fault.clone().into());
    }
    all.sort_by(|a, b| a.key.cmp(&b.key));
    let out = PathBuf::from(std::env::var("OUT_DIR")?).join("subscriptions.json");
    fs::write(out, serde_json::to_string(&all)?)?;
    Ok(())
}

#[expect(
    clippy::disallowed_methods,
    reason = "a build script: reads the repo's subscription files"
)]
fn read_project(
    project: &str,
    dir: &Path,
    all: &mut Vec<Subscription>,
) -> Result<(), Box<dyn Error>> {
    for file in fs::read_dir(dir)? {
        let path = file?.path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let text = fs::read_to_string(&path)?;
        all.push(parse(project, stem, &text).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    Ok(())
}
