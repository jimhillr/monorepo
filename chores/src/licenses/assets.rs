//! LIC-003 and LIC-005: vendored files (fonts and the like) that no
//! lockfile names must be claimed by an `[[asset]]` in their project's
//! `docs/licenses.toml`, with an allowed license and, when it owes a
//! notice, its license text beside it.

use std::path::Path;

use super::policy::{Asset, Owes, Policy};

/// `*` matches any run of characters within one path segment.
pub fn matches(pattern: &str, path: &str) -> bool {
    let (p, s): (Vec<&str>, Vec<&str>) = (pattern.split('/').collect(), path.split('/').collect());
    p.len() == s.len()
        && p.iter()
            .zip(&s)
            .all(|(p, s)| segment(p.as_bytes(), s.as_bytes()))
}

fn segment(p: &[u8], s: &[u8]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| segment(rest, &s[i..])),
        Some((c, rest)) => s.first() == Some(c) && segment(rest, &s[1..]),
    }
}

/// Whether a tracked path is a vendored asset the policy asks about.
pub fn is_asset(policy: &Policy, path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    let ext_ok = policy
        .asset_extensions
        .iter()
        .any(|e| lower.ends_with(&format!(".{e}")));
    let skipped = path
        .split('/')
        .any(|seg| policy.skip_dirs.iter().any(|d| d == seg));
    ext_ok && !skipped
}

/// The asset entry, if any, that claims a path (from the project folder).
pub fn claim<'a>(assets: &'a [Asset], rel: &str) -> Option<&'a Asset> {
    assets
        .iter()
        .find(|a| a.files.iter().any(|f| matches(f, rel)))
}

/// Problems with one asset entry: its patterns match nothing, or the
/// license text it owes isn't there.
pub fn entry_problems(
    root: &Path,
    project: &str,
    asset: &Asset,
    tracked: &[String],
    owes: Option<Owes>,
) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for pattern in &asset.files {
        let hit = tracked
            .iter()
            .filter_map(|t| t.strip_prefix(&format!("{project}/")))
            .any(|rel| matches(pattern, rel));
        if !hit {
            out.push((
                "LIC-005",
                format!(
                    "asset {:?}: `{pattern}` matches no tracked file",
                    asset.name
                ),
            ));
        }
    }
    if owes.is_some_and(|o| o > Owes::Nothing) {
        match &asset.license_file {
            None => out.push((
                "LIC-003",
                format!(
                    "asset {:?} ({}) owes a notice but names no license_file",
                    asset.name, asset.license
                ),
            )),
            Some(f) if !root.join(project).join(f).is_file() => {
                out.push((
                    "LIC-003",
                    format!("asset {:?}: license_file {f} doesn't exist", asset.name),
                ));
            }
            Some(_) => {}
        }
        if asset.source.is_none() {
            out.push((
                "LIC-003",
                format!("asset {:?} is third-party but names no source", asset.name),
            ));
        }
    }
    out
}
