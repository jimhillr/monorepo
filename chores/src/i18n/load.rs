//! Reads a project's i18n files once, for `check` and `status`. Files
//! that don't parse become findings (I18N-001, I18N-006) and are left out.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::Finding;
use super::fluent::{self, MessageInfo};
use super::layout::{Catalog, Project};
use super::review::{self, Config, Review, ReviewFile};

/// Messages by id.
pub type Messages = BTreeMap<String, MessageInfo>;

/// One `locales/` folder, read.
#[derive(Debug, Default)]
pub struct LoadedCatalog {
    pub catalog: Catalog,
    /// Messages of each Fluent file that parsed, by (locale, file).
    pub messages: BTreeMap<(String, String), Messages>,
    /// Review files that parsed, by (locale, Fluent file).
    pub reviews: BTreeMap<(String, String), ReviewFile>,
}

impl LoadedCatalog {
    pub fn messages(&self, locale: &str, file: &str) -> Option<&Messages> {
        self.messages.get(&(locale.to_string(), file.to_string()))
    }

    pub fn reviews(&self, locale: &str, file: &str) -> Option<&ReviewFile> {
        self.reviews.get(&(locale.to_string(), file.to_string()))
    }
}

/// A project, read.
#[derive(Debug, Default)]
pub struct Loaded {
    pub project: Project,
    pub config: Config,
    pub catalogs: Vec<LoadedCatalog>,
    /// Hash of each `en-US` user guide page, by path under `docs/user/`.
    pub pages: BTreeMap<String, String>,
    /// Front matter of each translated page, by locale and page.
    pub page_reviews: BTreeMap<String, BTreeMap<String, Option<Review>>>,
    /// Files that didn't parse.
    pub findings: Vec<Finding>,
}

/// Reads `project`'s files under `root`.
///
/// # Errors
///
/// A tracked file that can't be read.
pub fn load(root: &Path, project: &Project) -> Result<Loaded> {
    let mut loaded = Loaded {
        project: project.clone(),
        ..Loaded::default()
    };
    if project.has_config {
        let path = project.config_path();
        match toml::from_str::<Config>(&read(root, &path)?) {
            Ok(config) => loaded.config = config,
            Err(e) => loaded
                .findings
                .push(Finding::error("I18N-006", &path, e.message())),
        }
    }
    for catalog in project.catalogs.values() {
        let read_catalog = load_catalog(root, catalog, &mut loaded.findings)?;
        loaded.catalogs.push(read_catalog);
    }
    for page in &project.pages {
        let text = read(root, &project.page_path(None, page))?;
        loaded
            .pages
            .insert(page.clone(), fluent::short_hash(text.as_bytes()));
    }
    for (locale, pages) in &project.translated_pages {
        for page in pages {
            let path = project.page_path(Some(locale), page);
            let review = match review::front_matter(&read(root, &path)?) {
                Ok(review) => review,
                Err(e) => {
                    loaded.findings.push(Finding::error("I18N-006", &path, e));
                    None
                }
            };
            let by_page = loaded.page_reviews.entry(locale.clone()).or_default();
            by_page.insert(page.clone(), review);
        }
    }
    Ok(loaded)
}

fn load_catalog(
    root: &Path,
    catalog: &Catalog,
    findings: &mut Vec<Finding>,
) -> Result<LoadedCatalog> {
    let mut out = LoadedCatalog {
        catalog: catalog.clone(),
        ..LoadedCatalog::default()
    };
    for (locale, files) in &catalog.ftl {
        for file in files {
            let path = catalog.path(locale, file);
            let text = read(root, &path)?;
            match fluent::parse(&text) {
                Ok(resource) => {
                    let key = (locale.clone(), file.clone());
                    out.messages.insert(key, fluent::messages(&resource));
                }
                Err(errors) => {
                    let message = format!("doesn't parse: {}", errors.join("; "));
                    findings.push(Finding::error("I18N-001", &path, message));
                }
            }
        }
    }
    for (locale, files) in &catalog.reviews {
        for file in files {
            let path = catalog.review_path(locale, file);
            match toml::from_str::<ReviewFile>(&read(root, &path)?) {
                Ok(reviews) => {
                    out.reviews.insert((locale.clone(), file.clone()), reviews);
                }
                Err(e) => findings.push(Finding::error("I18N-006", &path, e.message())),
            }
        }
    }
    Ok(out)
}

fn read(root: &Path, path: &str) -> Result<String> {
    fs::read_to_string(root.join(path)).with_context(|| format!("reading {path}"))
}
