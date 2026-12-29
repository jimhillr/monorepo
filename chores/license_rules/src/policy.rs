//! The license policy (`standards/licenses.toml`) and each project's
//! `docs/licenses.toml` (vendored assets and exceptions). The rules are in
//! standards/docs/licenses.md.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::Repo;

/// What a license asks of us when we ship its code or asset, cheapest
/// first, so an `OR` can take the minimum and an `AND` the maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Owes {
    /// Nothing: public domain and zero-clause licenses, and our own work.
    Nothing,
    /// Keep the copyright and license text with what we ship.
    Notice,
    /// As `Notice`, and also ship the package's own NOTICE file
    /// (Apache-2.0 section 4d).
    NoticeFile,
    /// As `Notice`, and offer the source of the licensed files, changes
    /// included (MPL-2.0, file-level copyleft).
    Source,
}

impl Owes {
    pub fn label(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::Notice => "notice",
            Self::NoticeFile => "notice and NOTICE file",
            Self::Source => "notice and source of the licensed files",
        }
    }
}

/// `standards/licenses.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// SPDX id (or `id WITH exception`) to what it owes. Anything not
    /// listed is denied.
    pub allowed: BTreeMap<String, Owes>,
    /// Tracked file extensions that are vendored assets and must be claimed
    /// by a project's `[[asset]]` (LIC-003).
    pub asset_extensions: Vec<String>,
    /// Folders whose files are never shipped (others' work kept for
    /// reading, test data).
    #[serde(default)]
    pub skip_dirs: Vec<String>,
}

impl Policy {
    pub fn load(repo: &dyn Repo) -> Result<Self> {
        let path = "standards/licenses.toml";
        let text = repo
            .read(path)?
            .with_context(|| format!("reading {path}: no such file"))?;
        Self::parse(&text).context("LIC-004: standards/licenses.toml doesn't parse")
    }

    pub fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }

    pub fn owes(&self, id: &str) -> Option<Owes> {
        self.allowed.get(id).copied()
    }
}

/// `<project>/docs/licenses.toml`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectFile {
    #[serde(default)]
    pub asset: Vec<Asset>,
    #[serde(default)]
    pub exception: Vec<Exception>,
}

/// A third-party (or our own) file the lockfiles don't name: a font,
/// icon, image or data set.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub name: String,
    /// Paths from the project folder; `*` matches within a file name.
    pub files: Vec<String>,
    /// SPDX expression; `LicenseRef-jimhillr` for our own work.
    pub license: String,
    /// Where it came from (a URL), for third-party assets.
    #[serde(default)]
    pub source: Option<String>,
    /// The license text shipped beside it, from the project folder.
    #[serde(default)]
    pub license_file: Option<String>,
}

/// A package whose metadata is missing or wrong, or whose license needs
/// Jim's approval.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    pub package: String,
    /// Only this version, when set.
    #[serde(default)]
    pub version: Option<String>,
    /// The license the package really carries (read from its files).
    pub license: String,
    pub reason: String,
    /// "Jim, YYYY-MM-DD" when `license` isn't allowed by the policy.
    #[serde(default)]
    pub approved: Option<String>,
    /// Required with `approved`: nothing we build holds the package, so its
    /// license asks nothing of what we ship. The audit proves it (LIC-007).
    #[serde(default)]
    pub never_built: bool,
    /// An issue file (from the project folder) that removes the package.
    /// While it exists, a license the policy doesn't allow is a warning,
    /// not an error; once it is closed, the package must be gone.
    #[serde(default)]
    pub pending: Option<String>,
}

impl ProjectFile {
    pub fn load(repo: &dyn Repo, project: &str) -> Result<Self> {
        let Some(text) = repo.read(&format!("{project}/docs/licenses.toml"))? else {
            return Ok(Self::default());
        };
        toml::from_str(&text)
            .with_context(|| format!("LIC-004: {project}/docs/licenses.toml doesn't parse"))
    }

    pub fn exception(&self, name: &str, version: &str) -> Option<&Exception> {
        self.exception
            .iter()
            .find(|e| e.package == name && e.version.as_deref().is_none_or(|v| v == version))
    }
}
