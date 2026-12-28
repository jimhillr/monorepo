//! Checks the built review decks against pane's Content-Security-Policy.
//!
//! Agents write the decks and pane serves them from its own origin, so
//! `/reviews/*` lets only Marp's own two slideshow scripts run, each named by
//! its hash in `web/public/_headers`. A new Marp version changes the hashes,
//! and a script that got into a deck has one that isn't listed: both are
//! found here, before a release, rather than by a deck that doesn't move.

use std::collections::BTreeSet;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

/// The path rule in `_headers` that covers the decks.
const RULE: &str = "/reviews/*";

/// A CSP source for an inline script, such as `sha256-iLCt...=`.
fn source(script: &str) -> String {
    format!("sha256-{}", STANDARD.encode(Sha256::digest(script)))
}

/// The CSP hash of every inline script in `html`, or why one can't have any.
fn script_sources(html: &str) -> Result<BTreeSet<String>, String> {
    // Same length as `html`, so its offsets hold in both.
    let lower = html.to_ascii_lowercase();
    let mut found = BTreeSet::new();
    let mut at = 0;
    while let Some(tag) = lower[at..].find("<script").map(|i| at + i) {
        let open = lower[tag..].find('>').ok_or("a script tag isn't closed")? + tag;
        if lower[tag..open].contains("src") {
            return Err(format!("loads a script: {}>", &html[tag..open]));
        }
        let end = lower[open..]
            .find("</script")
            .ok_or("a script isn't closed")?
            + open;
        found.insert(source(&html[open + 1..end]));
        at = end;
    }
    Ok(found)
}

/// The script hashes `_headers` allows on the decks. Anything else in their
/// `script-src` is an error, since it would let more than Marp's scripts run.
fn allowed_sources(headers: &str) -> Result<BTreeSet<String>, String> {
    let policy = headers
        .lines()
        .skip_while(|l| l.trim_end() != RULE)
        .skip(1)
        .take_while(|l| l.starts_with(' '))
        .find_map(|l| l.trim().strip_prefix("Content-Security-Policy:"))
        .ok_or_else(|| format!("no Content-Security-Policy under {RULE}"))?;
    let scripts = policy
        .split(';')
        .find_map(|d| d.trim().strip_prefix("script-src "))
        .ok_or_else(|| format!("no script-src under {RULE}"))?;
    scripts
        .split_whitespace()
        .map(|s| {
            let hash = s.trim_matches('\'');
            hash.starts_with("sha256-")
                .then(|| hash.to_owned())
                .ok_or_else(|| format!("script-src under {RULE} allows {s}, not only hashes"))
        })
        .collect()
}

/// Checks every `<folder>/deck.html` in `dir`, and says how many it read.
///
/// # Errors
///
/// When there is no deck, a deck has a script `headers` doesn't allow, or
/// `headers` allows one that no deck has.
pub fn check(dir: &Path, headers: &str) -> Result<usize, String> {
    let allowed = allowed_sources(headers)?;
    let mut used = BTreeSet::new();
    let mut decks = 0;
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let file = entry.map_err(|e| e.to_string())?.path().join("deck.html");
        if !file.is_file() {
            continue;
        }
        let at = |e: String| format!("{}: {e}", file.display());
        let html = std::fs::read_to_string(&file).map_err(|e| at(e.to_string()))?;
        let scripts = script_sources(&html).map_err(at)?;
        if let Some(new) = scripts.difference(&allowed).next() {
            return Err(at(format!(
                "has a script pane doesn't allow ('{new}'). If the deck has no script of its \
                 own, Marp changed: put its new hashes in pane/web/public/_headers"
            )));
        }
        used.extend(scripts);
        decks += 1;
    }
    if decks == 0 {
        return Err(format!("{}: no built decks", dir.display()));
    }
    match allowed.difference(&used).next() {
        Some(old) => Err(format!(
            "pane/web/public/_headers allows '{old}', which no deck uses: remove it"
        )),
        None => Ok(decks),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `echo -n 'go()' | openssl dgst -sha256 -binary | base64`
    const GO: &str = "sha256-5KYv+PUboo5h+0+YAtGRPbwv5d/QxzHslP4YGnUaxRw=";

    fn headers(scripts: &str) -> String {
        format!(
            "/*\n  Content-Security-Policy: script-src 'self'\n\n{RULE}\n  ! Content-Security-Policy\n  \
             Content-Security-Policy: default-src 'none'; script-src {scripts}; img-src 'self'\n"
        )
    }

    /// A folder of built decks, gone when the test ends.
    struct Decks(std::path::PathBuf);

    impl Decks {
        fn new(test: &str, pages: &[&str]) -> Result<Self, String> {
            let dir =
                std::env::temp_dir().join(format!("pane-decks-{test}-{}", std::process::id()));
            for (i, page) in pages.iter().enumerate() {
                let folder = dir.join(i.to_string());
                std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
                std::fs::write(folder.join("deck.html"), page).map_err(|e| e.to_string())?;
            }
            Ok(Self(dir))
        }
    }

    impl Drop for Decks {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn decks_with_only_the_allowed_scripts_pass() -> Result<(), String> {
        let page = "<p>é</p><script>go()</script>";
        let decks = Decks::new("pass", &[page, page])?;
        assert_eq!(check(&decks.0, &headers(&format!("'{GO}'")))?, 2);
        Ok(())
    }

    #[test]
    fn a_script_that_is_not_listed_fails() -> Result<(), String> {
        let decks = Decks::new("new", &["<script>go()</script><SCRIPT>steal()</SCRIPT>"])?;
        let error = check(&decks.0, &headers(&format!("'{GO}'"))).err();
        assert!(error.is_some_and(|e| e.contains(&source("steal()"))));
        Ok(())
    }

    #[test]
    fn a_loaded_script_fails() -> Result<(), String> {
        let decks = Decks::new("src", &["<script src=\"x.js\"></script>"])?;
        let error = check(&decks.0, &headers(&format!("'{GO}'"))).err();
        assert!(error.is_some_and(|e| e.contains("loads a script")));
        Ok(())
    }

    #[test]
    fn a_hash_no_deck_uses_fails() -> Result<(), String> {
        let decks = Decks::new("old", &["<script>go()</script>"])?;
        let error = check(&decks.0, &headers(&format!("'{GO}' 'sha256-old='"))).err();
        assert!(error.is_some_and(|e| e.contains("sha256-old=")));
        Ok(())
    }

    #[test]
    fn no_decks_fails() -> Result<(), String> {
        let decks = Decks::new("none", &[])?;
        std::fs::create_dir_all(&decks.0).map_err(|e| e.to_string())?;
        assert!(check(&decks.0, &headers(&format!("'{GO}'"))).is_err());
        Ok(())
    }

    #[test]
    fn anything_but_a_hash_is_refused() {
        assert!(allowed_sources(&headers("'unsafe-inline'")).is_err());
        assert!(allowed_sources(&headers("'self'")).is_err());
        assert!(allowed_sources("/*\n  X: y\n").is_err());
    }

    /// The policies pane ships: only hashes on the decks, no eval in pane.
    #[test]
    fn pane_ships_policies_that_run_no_other_script() -> Result<(), String> {
        let shipped = include_str!("../../web/public/_headers");
        assert_eq!(allowed_sources(shipped)?.len(), 2);
        let rules = shipped.lines().filter(|l| !l.starts_with('#'));
        for line in rules {
            assert!(!line.contains("'unsafe-eval'"), "{line}");
        }
        Ok(())
    }
}
