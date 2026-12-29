//! The licenses npm writes into each `package-lock.json` entry.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::Package;

#[derive(Deserialize)]
struct NpmLock {
    #[serde(default)]
    packages: BTreeMap<String, NpmEntry>,
}

#[derive(Deserialize)]
struct NpmEntry {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    license: Option<serde_json::Value>,
    #[serde(default)]
    dev: bool,
    #[serde(default)]
    link: bool,
}

/// The packages in a `package-lock.json` (v2 or v3), without the root
/// package and workspace links.
///
/// # Errors
///
/// When it isn't JSON.
pub fn packages(json: &str) -> Result<Vec<Package>> {
    let lock: NpmLock = serde_json::from_str(json).context("reading package-lock.json")?;
    Ok(lock
        .packages
        .into_iter()
        .filter(|(key, e)| !key.is_empty() && !e.link)
        .map(|(key, e)| Package {
            ecosystem: "npm",
            name: key
                .rsplit("node_modules/")
                .next()
                .unwrap_or(&key)
                .to_string(),
            version: e.version.unwrap_or_default(),
            license: e.license.and_then(|v| match v {
                serde_json::Value::String(s) => Some(s),
                // The old `{ "type": "MIT" }` form.
                serde_json::Value::Object(o) => {
                    o.get("type").and_then(|t| t.as_str()).map(str::to_string)
                }
                _ => None,
            }),
            shipped: !e.dev,
            built_by: if e.dev {
                Vec::new()
            } else {
                vec!["package-lock.json".to_string()]
            },
        })
        .collect())
}
