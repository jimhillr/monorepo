//! A project's `docs/identity-baseline.toml`: the files that still write out
//! the product's identity, with how many lines do. It only shrinks.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Where the baseline lives, from the project folder.
pub const BASELINE: &str = "docs/identity-baseline.toml";

/// Lines per file, by path from the project folder.
pub type Counts = BTreeMap<String, usize>;

const HEADER: &str = "\
# Files that still write out this product's host or a @jimhillr.com address
# instead of reading docs/product.toml, with how many lines do
# (standards/docs/product-identity.md). It only shrinks: take lines out of a
# file, then run `chores isolation --update-identity <project>`.

";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BaselineFile {
    files: Counts,
}

/// The project's baseline, or `None` when it has none.
pub fn read(root: &Path, project: &str) -> Result<Option<Counts>> {
    let path = root.join(project).join(BASELINE);
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let file: BaselineFile =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    Ok(Some(file.files))
}

/// The baseline file's text.
pub fn render(counts: &Counts) -> Result<String> {
    let body = toml::to_string(&BaselineFile {
        files: counts.clone(),
    })?;
    Ok(format!("{HEADER}{body}"))
}

/// What is left of `allowed` once each file is lowered to what it still
/// has. Nothing is added and no count rises.
pub fn lowered(allowed: &Counts, found: &Counts) -> Counts {
    allowed
        .iter()
        .filter_map(|(file, max)| {
            let now = found.get(file)?;
            Some((file.clone(), *now.min(max)))
        })
        .collect()
}

/// Each file over its allowance (ISO-008) or under it (ISO-009).
pub fn compare(project: &str, allowed: &Counts, found: &Counts) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for (file, now) in found {
        let max = allowed.get(file).copied().unwrap_or(0);
        if *now > max {
            out.push((
                "ISO-008",
                format!(
                    "{project}/{file} writes out the product's host or a @jimhillr.com address on {now} line(s), {max} allowed; read it from {project}/docs/product.toml"
                ),
            ));
        }
    }
    for (file, max) in allowed {
        let now = found.get(file).copied().unwrap_or(0);
        if now < *max {
            out.push((
                "ISO-009",
                format!(
                    "{project}/{BASELINE} allows {file} {max} line(s) and it has {now}; run `chores isolation --update-identity {project}`"
                ),
            ));
        }
    }
    out
}
