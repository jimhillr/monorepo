//! Runs every schema's examples: each product's `<project>/authz/schema.zed`
//! in the repo with the `examples.txt` beside it, and the decisions'
//! schemas in `tests/schemas/`. A schema without examples fails, so no
//! product's rules go untested.

use std::fs;
use std::path::{Path, PathBuf};

use auth_sdk_authz::{Schema, examples};

/// Folders never searched for schemas.
const SKIP: [&str; 4] = [".git", "target", "node_modules", "dist"];

/// How deep below the repo root a project folder can sit
/// (`sparkhill/blue_eel_manage_worker/authz` is three).
const MAX_DEPTH: usize = 3;

#[expect(
    clippy::disallowed_methods,
    reason = "walks the repo for authz folders to test"
)]
fn authz_folders(dir: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if !path.is_dir() || SKIP.iter().any(|skip| name == *skip) {
            continue;
        }
        if name == "authz" && path.join("schema.zed").is_file() {
            found.push(path);
        } else if depth < MAX_DEPTH {
            authz_folders(&path, depth + 1, found);
        }
    }
}

#[expect(clippy::disallowed_methods, reason = "reads a schema and its examples")]
fn run_folder(folder: &Path) -> Result<usize, String> {
    let read = |name: &str| {
        fs::read_to_string(folder.join(name))
            .map_err(|e| format!("{}: {e}", folder.join(name).display()))
    };
    let schema = Schema::parse(&read("schema.zed")?).map_err(|e| e.to_string())?;
    examples::run(&schema, &read("examples.txt")?).map_err(|e| e.to_string())
}

#[test]
#[expect(clippy::disallowed_methods, reason = "lists the repo's authz folders")]
fn every_schema_in_the_repo_passes_its_examples() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut folders = Vec::new();
    authz_folders(&crate_dir.join("../.."), 1, &mut folders);
    let fixtures =
        fs::read_dir(crate_dir.join("tests/schemas")).expect("tests/schemas is readable");
    folders.extend(fixtures.flatten().map(|entry| entry.path()));
    folders.sort();
    assert!(folders.len() >= 2, "the decisions' schemas are missing");

    let failures: Vec<String> = folders
        .iter()
        .filter_map(|folder| {
            run_folder(folder)
                .err()
                .map(|e| format!("{}: {e}", folder.display()))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
