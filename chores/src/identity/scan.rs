//! Counts the lines of a project's own files that write out its product's
//! hosts or an address on the operator's or the product's mail domain.
//! Docs, issues and tests are left out: they talk about the product.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use jimhillr_model::{OPERATOR_DOMAIN, Product};

use super::baseline::Counts;
use crate::isolation::{EXTENSIONS, SKIP_DIRS};

/// Folders of browser tests, besides the ones the isolation scan skips.
const TEST_DIRS: [&str; 1] = ["e2e"];

/// Files without a scanned extension that carry a site's address.
const SITE_FILES: [&str; 2] = ["_headers", "_redirects"];

/// Ends of the names of test files kept beside the code they test.
const TEST_ENDINGS: [&str; 4] = ["_tests.rs", ".spec.ts", ".test.ts", ".test.js"];

/// Whether the scan reads this file, by its path from the project folder.
pub fn reads(path: &str) -> bool {
    let (dirs, name) = path.rsplit_once('/').unwrap_or(("", path));
    let skipped = dirs
        .split('/')
        .any(|d| d.starts_with('.') || SKIP_DIRS.contains(&d) || TEST_DIRS.contains(&d));
    let test = name == "tests.rs" || TEST_ENDINGS.iter().any(|end| name.ends_with(end));
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    !skipped && !test && (EXTENSIONS.contains(&ext) || SITE_FILES.contains(&name))
}

/// Whether `line` has `host` as a whole name: not the end of a longer one
/// (`api.` before the site's host) nor the start of one.
fn has_host(line: &str, host: &str) -> bool {
    let part_of_name = |c: char| c.is_ascii_alphanumeric() || c == '-';
    line.match_indices(host).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let mut after = line[at + host.len()..].chars();
        let goes_on = match after.next() {
            Some('.') => after.next().is_some_and(part_of_name),
            Some(c) => part_of_name(c),
            None => false,
        };
        !goes_on && !before.is_some_and(|c| part_of_name(c) || c == '.' || c == '@')
    })
}

/// Whether `line` has a mail address on `domain`.
fn has_address(line: &str, domain: &str) -> bool {
    let at_domain = format!("@{domain}");
    line.match_indices(&at_domain).any(|(at, _)| {
        let named = line[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        named && has_host(&line[at + 1..], domain)
    })
}

/// How many lines of `text` write out the product's identity. A Rust
/// file's own test module, at its end, doesn't count.
pub fn lines(text: &str, rust: bool, product: &Product) -> usize {
    let hosts = [Some(&product.site_host), product.api_host.as_ref()];
    let mut count = 0;
    let mut rows = text.lines().peekable();
    while let Some(line) = rows.next() {
        let opens_module = rows
            .peek()
            .is_some_and(|l| l.starts_with("mod ") && l.trim_end().ends_with('{'));
        if rust && line == "#[cfg(test)]" && opens_module {
            break;
        }
        if hosts.iter().flatten().any(|host| has_host(line, host))
            || has_address(line, OPERATOR_DOMAIN)
            || has_address(line, &product.mail_domain)
        {
            count += 1;
        }
    }
    count
}

/// The project's tracked files, by path from the project folder.
fn tracked(root: &Path, project: &str) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root.join(project))
        .args(["ls-files", "-z"])
        .output()
        .context("running git ls-files")?;
    ensure!(
        out.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(ToString::to_string)
        .collect())
}

/// Each of the project's files that writes out the product's identity.
pub fn count(root: &Path, project: &str, product: &Product) -> Result<Counts> {
    let mut out = Counts::new();
    for path in tracked(root, project)? {
        if !reads(&path) {
            continue;
        }
        let Ok(text) = fs::read_to_string(root.join(project).join(&path)) else {
            continue; // not text, or deleted and not yet committed
        };
        let found = lines(&text, path.ends_with(".rs"), product);
        if found > 0 {
            out.insert(path, found);
        }
    }
    Ok(out)
}
