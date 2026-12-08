//! A project's `docs/spelling.toml`: the words it uses on purpose and
//! whether its cleanup is still `pending`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

/// Where a project keeps its words, from the project directory.
pub const FILE: &str = "docs/spelling.toml";

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    words: Vec<String>,
    #[serde(default)]
    pending: Option<String>,
}

/// One project's spelling settings.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ProjectWords {
    /// Words allowed in this project, lowercased.
    pub words: BTreeSet<String>,
    /// Why findings are still warnings (an issue file), while set.
    pub pending: Option<String>,
    /// The file didn't parse (SPL-002).
    pub broken: bool,
}

impl ProjectWords {
    /// Parse a `docs/spelling.toml`.
    pub fn parse(text: &str) -> Self {
        match toml::from_str::<File>(text) {
            Ok(f) => Self {
                words: f.words.iter().map(|w| w.to_lowercase()).collect(),
                pending: f.pending,
                broken: false,
            },
            Err(_) => Self {
                broken: true,
                ..Self::default()
            },
        }
    }

    /// Whether `word` is one this project uses on purpose.
    pub fn allows(&self, word: &str) -> bool {
        self.words.contains(&word.to_lowercase())
    }
}

/// Every top-level project's settings (or only `only`'s, when given).
pub fn load_all(root: &Path, only: &[String]) -> Result<BTreeMap<String, ProjectWords>> {
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(root).context("listing the repo root")? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !only.is_empty() && !only.contains(&name) {
            continue;
        }
        let path = entry.path().join(FILE);
        if path.is_file() {
            let text =
                fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            out.insert(name, ProjectWords::parse(&text));
        }
    }
    Ok(out)
}
