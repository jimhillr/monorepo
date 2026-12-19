//! The page's privacy lists name every key it keeps in the browser
//! (user trust, standards/docs/user-trust.md): the in-app note
//! (`src/stored.rs`) and the user guide's Privacy section, served at
//! `/help#privacy`. A key the page writes that either one leaves out fails
//! here, so a new stored choice can't ship without being disclosed.

use std::path::{Path, PathBuf};

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

fn web_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The page's own Rust sources, without `stored.rs`, which only lists them.
fn sources() -> Vec<(String, String)> {
    let dir = web_dir().join("src");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|err| panic!("read {}: {err}", dir.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .filter(|path| path.file_name().is_some_and(|name| name != "stored.rs"))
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

/// Keys the page only deletes, never writes: named in the guide, not in the
/// short in-app note.
const CLEARED_ONLY: &[&str] = &["bear_down.team"];

fn all_keys() -> Vec<String> {
    let mut keys: Vec<String> = sources()
        .iter()
        .flat_map(|(_, text)| app_keys(text))
        .collect();
    keys.push(theme_key());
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
        "bear_down.seen",
        "bear_down.star",
        "bear_down.watch_market",
        "ds-theme",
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

#[test]
fn the_in_app_note_names_every_key_it_writes() {
    let note = read(&web_dir().join("src/stored.rs"));
    let note = note
        .split("pub const NOTE")
        .nth(1)
        .unwrap_or_else(|| panic!("stored.rs has NOTE"));
    for key in all_keys()
        .iter()
        .filter(|key| !CLEARED_ONLY.contains(&key.as_str()))
    {
        assert!(
            note.contains(key.as_str()),
            "the in-app privacy note doesn't name {key}"
        );
    }
}
