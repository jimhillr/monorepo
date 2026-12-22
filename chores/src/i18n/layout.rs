//! Where the i18n files are, from the list of tracked paths
//! ([`design_system` decision 0002](../../../design_system/docs/decisions/0002-internationalization.md)
//! points 2, 10 and 11):
//!
//! - `<dir>/locales/<locale>/<feature>.ftl`: messages, `en-US` by hand.
//! - `<dir>/locales/<locale>/<feature>.review.toml`: review state.
//! - `<project>/docs/user/<locale>/<page>.md`: a translated user guide page
//!   of `<project>/docs/user/<page>.md`.
//! - `<project>/docs/i18n.toml`: shipped locales, what may not fall back,
//!   the `strings` baseline.
//!
//! A project is a top-level folder; it may hold several `locales/` folders
//! (an app and a shared crate).

use std::collections::{BTreeMap, BTreeSet};

use super::has_extension;
use super::plurals::{PSEUDO, SOURCE, is_locale};

pub const CONFIG: &str = "docs/i18n.toml";
const REVIEW: &str = ".review.toml";
const USER_DOCS: &str = "docs/user/";

/// One `locales/` folder.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Catalog {
    /// Path from the repo root, ending in `locales`.
    pub dir: String,
    /// Fluent files (path under the locale folder) by locale.
    pub ftl: BTreeMap<String, BTreeSet<String>>,
    /// Review files, named by their Fluent file, by locale.
    pub reviews: BTreeMap<String, BTreeSet<String>>,
}

impl Catalog {
    pub fn path(&self, locale: &str, file: &str) -> String {
        format!("{}/{locale}/{file}", self.dir)
    }

    pub fn review_path(&self, locale: &str, file: &str) -> String {
        let stem = file.strip_suffix(".ftl").unwrap_or(file);
        format!("{}/{locale}/{stem}{REVIEW}", self.dir)
    }

    /// The `en-US` Fluent files.
    pub fn source_files(&self) -> BTreeSet<String> {
        self.ftl.get(SOURCE).cloned().unwrap_or_default()
    }
}

/// One top-level project's i18n files.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    /// Whether `docs/i18n.toml` is tracked.
    pub has_config: bool,
    /// `locales/` folders by path.
    pub catalogs: BTreeMap<String, Catalog>,
    /// `en-US` user guide pages, as paths under `docs/user/`.
    pub pages: BTreeSet<String>,
    /// Translated pages by locale, as paths under `docs/user/<locale>/`.
    pub translated_pages: BTreeMap<String, BTreeSet<String>>,
}

impl Project {
    pub fn config_path(&self) -> String {
        format!("{}/{CONFIG}", self.name)
    }

    pub fn page_path(&self, locale: Option<&str>, page: &str) -> String {
        match locale {
            Some(locale) => format!("{}/{USER_DOCS}{locale}/{page}", self.name),
            None => format!("{}/{USER_DOCS}{page}", self.name),
        }
    }

    /// Translated locales found in files (not pseudo, not `en-US`).
    pub fn locales(&self) -> BTreeSet<String> {
        let from_catalogs = self.catalogs.values().flat_map(|c| c.ftl.keys());
        from_catalogs
            .chain(self.translated_pages.keys())
            .filter(|l| l.as_str() != SOURCE && !PSEUDO.contains(&l.as_str()))
            .cloned()
            .collect()
    }

    /// Whether anything here is about i18n: a `locales/` folder, a
    /// translated page or a config.
    fn is_i18n(&self) -> bool {
        self.has_config || !self.catalogs.is_empty() || !self.translated_pages.is_empty()
    }
}

/// The projects that have i18n files, by name, from tracked paths.
pub fn scan(paths: &[String]) -> BTreeMap<String, Project> {
    let mut projects: BTreeMap<String, Project> = BTreeMap::new();
    for path in paths {
        let Some((name, rest)) = path.split_once('/') else {
            continue;
        };
        let project = projects.entry(name.to_string()).or_default();
        project.name = name.to_string();
        if rest == CONFIG {
            project.has_config = true;
        } else if let Some(page) = rest.strip_prefix(USER_DOCS) {
            add_page(project, page);
        } else if let Some((dir, locale, file)) = split_locales(path) {
            let catalog = project.catalogs.entry(dir.to_string()).or_default();
            catalog.dir = dir.to_string();
            if let Some(stem) = file.strip_suffix(REVIEW) {
                let reviews = catalog.reviews.entry(locale.to_string()).or_default();
                reviews.insert(format!("{stem}.ftl"));
            } else if has_extension(file, "ftl") {
                let ftl = catalog.ftl.entry(locale.to_string()).or_default();
                ftl.insert(file.to_string());
            }
        }
    }
    projects.retain(|_, p| p.is_i18n());
    projects
}

fn add_page(project: &mut Project, page: &str) {
    if !has_extension(page, "md") {
        return;
    }
    match page.split_once('/') {
        Some((locale, rest)) if is_locale(locale) => {
            let pages = project.translated_pages.entry(locale.to_string());
            pages.or_default().insert(rest.to_string());
        }
        _ => {
            project.pages.insert(page.to_string());
        }
    }
}

/// Splits `<dir>/locales/<locale>/<file>` into its parts. `dir` keeps the
/// trailing `locales`.
pub fn split_locales(path: &str) -> Option<(&str, &str, &str)> {
    let at = path.rfind("/locales/")?;
    let dir = &path[..at + "/locales".len()];
    let (locale, file) = path[at + "/locales/".len()..].split_once('/')?;
    (!locale.is_empty() && !file.is_empty()).then_some((dir, locale, file))
}
