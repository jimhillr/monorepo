//! Guards the workspace release profile that keeps the deployed wasm small
//! (WEB-307, web/README.md "Release size"). `dx bundle --release` builds
//! with it; only the main-branch deploy builds the bundle, so these tests are
//! what catch a broken profile on a pull request.

use std::path::Path;

/// The `key = value` lines of one `[section]` of the workspace Cargo.toml.
fn section(manifest: &str, name: &str) -> Vec<(String, String)> {
    let header = format!("[{name}]");
    manifest
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .collect()
}

fn workspace_manifest() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.toml");
    std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

fn sets(section: &[(String, String)], key: &str, value: &str) -> bool {
    section.iter().any(|(k, v)| k == key && v == value)
}

#[test]
fn release_profile_optimizes_the_page_for_size() {
    let manifest = workspace_manifest();
    let release = section(&manifest, "profile.release");
    for (key, value) in [
        ("lto", "true"),
        ("codegen-units", "1"),
        ("strip", "\"debuginfo\""),
    ] {
        assert!(
            sets(&release, key, value),
            "[profile.release] should set {key} = {value}, found {release:?}"
        );
    }
    for package in [
        "profile.release.package.bear_down_web",
        "profile.release.package.\"*\"",
    ] {
        let s = section(&manifest, package);
        assert!(
            sets(&s, "opt-level", "\"z\""),
            "[{package}] should set opt-level = \"z\", found {s:?}"
        );
    }
}

/// The simulator runs 100,000 seasons per team nightly: it keeps opt-level 3.
#[test]
fn release_profile_keeps_the_simulator_fast() {
    let manifest = workspace_manifest();
    assert!(!sets(
        &section(&manifest, "profile.release"),
        "opt-level",
        "\"z\""
    ));
    assert!(section(&manifest, "profile.release.package.bear_down_core").is_empty());
}

/// `strip = true` drops the `target_features` section wasm-bindgen needs, so
/// `dx bundle --release` fails.
#[test]
fn release_profile_keeps_wasm_bindgen_working() {
    let release = section(&workspace_manifest(), "profile.release");
    assert!(
        !sets(&release, "strip", "true") && !sets(&release, "strip", "\"symbols\""),
        "strip = true breaks wasm-bindgen; use strip = \"debuginfo\", found {release:?}"
    );
}

#[test]
fn section_stops_at_next_header() {
    let manifest = "[a]\nx = 1\n# note\n\n[b]\ny = 2\n";
    assert_eq!(section(manifest, "a"), vec![("x".into(), "1".into())]);
    assert!(section(manifest, "missing").is_empty());
}
