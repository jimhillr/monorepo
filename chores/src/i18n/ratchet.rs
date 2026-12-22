//! The `strings` baseline in each project's `docs/i18n.toml`: compare the
//! count from [`super::strings`] with it, and lower it with `--write`.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::Finding;
use super::layout::{self, CONFIG};
use super::review::Config;
use super::strings;

const NEW_CONFIG: &str = "# Internationalization settings (design_system/docs/i18n.md).\n\
# Locales users see; Jim approves each addition.\n\
shipped = []\n";

/// Checks (or with `write`, lowers) the baseline of each project: `only`,
/// or every project with a `locales/` folder.
///
/// # Errors
///
/// A tracked file that can't be read, or a config that can't be written.
pub fn run(root: &Path, tracked: &[String], only: &[String], write: bool) -> Result<Vec<Finding>> {
    let with_locales: Vec<String> = layout::scan(tracked)
        .into_values()
        .filter(|p| !p.catalogs.is_empty())
        .map(|p| p.name)
        .collect();
    let names = if only.is_empty() {
        with_locales.clone()
    } else {
        only.to_vec()
    };
    let mut findings = Vec::new();
    for name in &names {
        let count = count_project(root, tracked, name)?;
        let path = format!("{name}/{CONFIG}");
        let text = fs::read_to_string(root.join(&path)).ok();
        let baseline = match text.as_deref().map(toml::from_str::<Config>) {
            Some(Err(e)) => {
                findings.push(Finding::error("I18N-006", &path, e.message()));
                continue;
            }
            Some(Ok(config)) => config.strings,
            None => None,
        };
        if write && baseline.is_none_or(|b| count < b) {
            fs::write(root.join(&path), with_baseline(text.as_deref(), count))
                .with_context(|| format!("writing {path}"))?;
            println!("i18n strings: {path}: strings = {count}");
            continue;
        }
        if let Some(finding) = compare(&path, count, baseline, with_locales.contains(name)) {
            findings.push(finding);
        }
    }
    Ok(findings)
}

/// The finding for one project's count against its baseline, if any.
pub fn compare(
    path: &str,
    count: usize,
    baseline: Option<usize>,
    has_locales: bool,
) -> Option<Finding> {
    match baseline {
        None if has_locales => Some(Finding::error(
            "I18N-012",
            path,
            format!("no `strings` baseline; the count is {count} (`chores i18n strings --write`)"),
        )),
        None => Some(Finding::warning(
            "I18N-012",
            path,
            format!(
                "{count} text literals in code; no baseline until the project has a `locales/` folder"
            ),
        )),
        Some(b) if count > b => Some(Finding::error(
            "I18N-010",
            path,
            format!(
                "{count} text literals in code, up from {b}: put the new text in a Fluent file"
            ),
        )),
        Some(b) if count < b => Some(Finding::warning(
            "I18N-011",
            path,
            format!(
                "{count} text literals, below the baseline {b}: lower it with `chores i18n strings --write`"
            ),
        )),
        Some(_) => None,
    }
}

fn count_project(root: &Path, tracked: &[String], name: &str) -> Result<usize> {
    let prefix = format!("{name}/");
    let mut total = 0;
    for path in tracked
        .iter()
        .filter(|p| p.starts_with(&prefix) && strings::counts_file(p))
    {
        let text =
            fs::read_to_string(root.join(path)).with_context(|| format!("reading {path}"))?;
        total += strings::count(path, &text);
    }
    Ok(total)
}

/// The config text with `strings = count`, replacing the line if there is
/// one.
pub fn with_baseline(text: Option<&str>, count: usize) -> String {
    let text = text.unwrap_or(NEW_CONFIG);
    let line = format!("strings = {count}");
    let mut replaced = false;
    let mut out: Vec<String> = text
        .lines()
        .map(|l| {
            let is_strings = l.split('=').next().is_some_and(|k| k.trim() == "strings");
            if is_strings && !replaced {
                replaced = true;
                line.clone()
            } else {
                l.to_string()
            }
        })
        .collect();
    if !replaced {
        out.push("# Text literals left in rsx! and index.html; only goes down.".to_string());
        out.push(line);
    }
    out.join("\n") + "\n"
}
