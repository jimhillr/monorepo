//! The page's privacy lists name every key it keeps in the browser
//! (user trust, standards/docs/user-trust.md): the privacy manifest
//! (`docs/privacy.toml`) and the user guide's Privacy section, served at
//! `/help#privacy`. A key the page writes that either one leaves out fails
//! here, so a new stored choice can't ship without being disclosed.

use std::path::{Path, PathBuf};

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

fn web_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The page's own Rust sources.
fn sources() -> Vec<(String, String)> {
    let dir = web_dir().join("src");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|err| panic!("read {}: {err}", dir.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|path| (path.display().to_string(), read(&path)))
        .collect()
}

/// Every `"bear_down.<name>` string the page uses: its storage keys, and for
/// a key built with `format!` (the per-visit mark), its fixed prefix.
fn app_keys(source: &str) -> Vec<String> {
    source
        .match_indices("\"bear_down.")
        .map(|(at, _)| {
            source[at + 1..]
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '_' || *c == '.')
                .collect::<String>()
                .trim_end_matches('.')
                .to_string()
        })
        .collect()
}

/// The `localStorage` key the shared design system keeps Dark or Light under.
fn theme_key() -> String {
    let lib = read(&web_dir().join("../../design_system/dioxus/src/lib.rs"));
    let marker = "const KEY: &str = \"";
    let start = lib
        .find(marker)
        .unwrap_or_else(|| panic!("design_system_dioxus names its theme key"))
        + marker.len();
    lib[start..]
        .split('"')
        .next()
        .unwrap_or_default()
        .to_string()
}

/// The `localStorage` key the shared consent banner keeps the visitor's answer
/// under.
fn consent_key() -> String {
    let consent = read(&web_dir().join("../../design_system/dioxus/src/consent.rs"));
    let marker = "pub const CONSENT_KEY: &str = \"";
    let start = consent
        .find(marker)
        .unwrap_or_else(|| panic!("design_system_dioxus names its consent key"))
        + marker.len();
    consent[start..]
        .split('"')
        .next()
        .unwrap_or_default()
        .to_string()
}

fn all_keys() -> Vec<String> {
    let mut keys: Vec<String> = sources()
        .iter()
        .flat_map(|(_, text)| app_keys(text))
        .collect();
    keys.push(theme_key());
    keys.push(consent_key());
    keys.sort();
    keys.dedup();
    keys
}

/// The guide's `## Privacy` section, up to the next heading.
fn guide_privacy() -> String {
    let guide = read(&web_dir().join("../docs/user/README.md"));
    let start = guide
        .find("\n## Privacy\n")
        .unwrap_or_else(|| panic!("the guide has a Privacy section"));
    let rest = &guide[start + 1..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |at| at + 3);
    rest[..end].to_string()
}

#[test]
fn finds_the_keys_the_page_writes() {
    let keys = all_keys();
    for expected in [
        "bear_down.ab_id",
        "bear_down.ranking",
        "bear_down.seen",
        "bear_down.star",
        "bear_down.watch_market",
        "ds-theme",
        "jimhillr.consent.v1",
    ] {
        assert!(
            keys.iter().any(|key| key == expected),
            "{expected} missing from {keys:?}"
        );
    }
}

#[test]
fn every_storage_key_constant_uses_the_page_prefix() {
    // A key outside `bear_down.` would slip past the scan above.
    for (file, text) in sources() {
        for line in text.lines().filter(|line| line.contains("_KEY: &str = \"")) {
            assert!(
                line.contains("= \"bear_down."),
                "{file}: storage key without the bear_down. prefix: {line}"
            );
        }
    }
}

#[test]
fn the_guide_names_every_key() {
    let privacy = guide_privacy();
    for key in all_keys() {
        assert!(
            privacy.contains(&format!("`{key}")),
            "the guide's Privacy section doesn't name {key}"
        );
    }
}

/// Bear Down's privacy manifest, `docs/privacy.toml` (design_system
/// decision 0001, point 3), which the standard privacy page is built from.
fn manifest() -> design_system_privacy::Manifest {
    let text = read(&web_dir().join("../docs/privacy.toml"));
    design_system_privacy::Manifest::parse(&text)
        .unwrap_or_else(|err| panic!("docs/privacy.toml is not a valid manifest: {err}"))
}

#[test]
fn the_privacy_manifest_names_every_key() {
    let manifest = manifest();
    assert_eq!(manifest.app, "Bear Down");
    for key in all_keys() {
        assert!(
            manifest.stored.iter().any(|stored| stored.key == key),
            "docs/privacy.toml has no [[stored]] entry for {key}"
        );
    }
}

#[test]
fn the_privacy_manifest_names_every_host_the_page_may_reach() {
    // Every third-party host the Content Security Policy allows is either a
    // script the manifest lists or a service it says data is sent to.
    let manifest = manifest();
    let headers = read(&web_dir().join("public/_headers"));
    let hosts: Vec<&str> = headers
        .split_whitespace()
        .filter_map(|word| word.trim_end_matches(';').strip_prefix("https://"))
        .collect();
    assert!(!hosts.is_empty(), "the CSP names its hosts");
    for host in hosts {
        let listed = manifest.stored.iter().any(|stored| stored.key == host)
            || manifest.sent.iter().any(|sent| sent.to.contains(host))
            || host == "cloudflareinsights.com";
        assert!(listed, "docs/privacy.toml doesn't name {host}");
    }
}

#[test]
fn the_consent_hash_matches_the_manifest() {
    // A saved consent answer counts only while it matches the manifest, so
    // adding or changing a consent-needing entry asks again.
    let source = read(&web_dir().join("src/feedback.rs"));
    let expected = format!(
        "pub const CONSENT_HASH: &str = \"{}\";",
        manifest().consent_hash()
    );
    assert!(
        source.contains(&expected),
        "set CONSENT_HASH in src/feedback.rs: {expected}"
    );
}
