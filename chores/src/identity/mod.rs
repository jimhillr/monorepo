//! Product identity: a product's name, hosts and addresses are written once,
//! in its project's `docs/product.toml`, and read from there
//! (standards/docs/product-identity.md, standards decision 0055 item 2).
//! Part of `chores isolation`, as errors:
//!
//!   ISO-006  a product people use (phase preview, live or promoted) has no
//!            `docs/product.toml`;
//!   ISO-007  the file doesn't read, or `docs/api.toml` or
//!            `docs/public.toml` gives the product another host;
//!   ISO-008  a file of the product's writes out its host or a
//!            `@jimhillr.com` address on more lines than the project's
//!            baseline, `docs/identity-baseline.toml`, allows (none, when
//!            the file isn't in it);
//!   ISO-009  the baseline allows more than a file still has: lower it with
//!            `--update-identity`, so it only shrinks.

mod baseline;
mod records;
mod scan;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, anyhow};
use jimhillr_model::{PRODUCT_FILE, Product};
use serde::Deserialize;

use crate::isolation::Finding;
use baseline::{BASELINE, Counts};

/// The rules this check reports; each finding fails `chores isolation`.
pub const RULES: [&str; 4] = ["ISO-006", "ISO-007", "ISO-008", "ISO-009"];

/// The phases in which people use a product, so it needs an identity.
const USED_PHASES: [&str; 3] = ["preview", "live", "promoted"];

#[derive(Deserialize)]
struct ProjectToml {
    plane: Option<String>,
    phase: Option<String>,
}

/// Whether the project is a product people use today.
fn is_used_product(root: &Path, project: &str) -> bool {
    fs::read_to_string(root.join(project).join("docs/project.toml"))
        .ok()
        .and_then(|text| toml::from_str::<ProjectToml>(&text).ok())
        .is_some_and(|p| {
            p.plane.as_deref() == Some("product")
                && p.phase.is_some_and(|p| USED_PHASES.contains(&p.as_str()))
        })
}

/// Check one project's identity.
pub fn check(root: &Path, project: &str) -> Result<Vec<Finding>> {
    let finding = |rule, message: String| Finding {
        rule,
        project: project.to_string(),
        message,
    };
    let Ok(text) = fs::read_to_string(root.join(project).join(PRODUCT_FILE)) else {
        return Ok(if is_used_product(root, project) {
            vec![finding(
                "ISO-006",
                format!("{project} is a product people use but has no {PRODUCT_FILE}"),
            )]
        } else {
            Vec::new()
        });
    };
    let product = match Product::parse(&text) {
        Ok(product) => product,
        Err(why) => {
            return Ok(vec![finding(
                "ISO-007",
                format!("{project}/{PRODUCT_FILE}: {}", why.replace('\n', "; ")),
            )]);
        }
    };
    let mut out: Vec<Finding> = records::disagreements(root, project, &product)?
        .into_iter()
        .map(|message| finding("ISO-007", message))
        .collect();
    let allowed = baseline::read(root, project)?.unwrap_or_default();
    let found = scan::count(root, project, &product)?;
    out.extend(
        baseline::compare(project, &allowed, &found)
            .into_iter()
            .map(|(rule, message)| finding(rule, message)),
    );
    Ok(out)
}

/// Write the project's baseline: the first one as found, a later one only
/// where counts fell. Returns how many lines are left.
pub fn update(root: &Path, project: &str) -> Result<usize> {
    let path = root.join(project).join(PRODUCT_FILE);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let product = Product::parse(&text).map_err(|why| anyhow!("{}: {why}", path.display()))?;
    let found = scan::count(root, project, &product)?;
    let kept: Counts = match baseline::read(root, project)? {
        Some(allowed) => baseline::lowered(&allowed, &found),
        None => found,
    };
    let path = root.join(project).join(BASELINE);
    if kept.is_empty() {
        if path.exists() {
            fs::remove_file(&path).with_context(|| format!("removing {}", path.display()))?;
        }
    } else {
        fs::write(&path, baseline::render(&kept)?)
            .with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(kept.values().sum())
}
