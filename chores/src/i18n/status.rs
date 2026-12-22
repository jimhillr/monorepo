//! `chores i18n status`: per project, `locales/` folder and locale, how
//! many messages and pages are reviewed, draft, stale or missing
//! (decision 0002 point 10.5: unreviewed messages fall back to `en-US`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Serialize;

use super::load::Loaded;
use super::review::{Status, status};

/// One message or page in one locale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    /// The Fluent file (`schedule.ftl`) or page (`docs/user/README.md`).
    pub file: String,
    /// `schedule.ftl#game-count` for a message, the page path for a page.
    pub key: String,
    /// The translated file's path from the repo root.
    pub path: String,
    pub status: Status,
}

/// Every `en-US` message and page of the project in `locale`.
pub fn items(loaded: &Loaded, locale: &str) -> Vec<Item> {
    let mut out = Vec::new();
    for catalog in &loaded.catalogs {
        for file in catalog.catalog.source_files() {
            let Some(source) = catalog.messages(super::plurals::SOURCE, &file) else {
                continue;
            };
            let translated = catalog.messages(locale, &file);
            let reviews = catalog.reviews(locale, &file);
            for (id, message) in source {
                let exists = translated.is_some_and(|m| m.contains_key(id));
                let review = reviews.and_then(|r| r.get(id));
                out.push(Item {
                    key: format!("{file}#{id}"),
                    path: catalog.catalog.path(locale, &file),
                    status: status(exists, review, &message.hash),
                    file: file.clone(),
                });
            }
        }
    }
    let translated = loaded.page_reviews.get(locale);
    for (page, hash) in &loaded.pages {
        let review = translated.and_then(|t| t.get(page));
        let file = format!("docs/user/{page}");
        out.push(Item {
            key: file.clone(),
            path: loaded.project.page_path(Some(locale), page),
            status: status(review.is_some(), review.and_then(Option::as_ref), hash),
            file,
        });
    }
    out
}

/// The counts for one project and locale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub project: String,
    pub locale: String,
    pub shipped: bool,
    pub counts: BTreeMap<Status, usize>,
}

/// One row per locale of each project: those with files and those shipped.
pub fn rows(projects: &[Loaded]) -> Vec<Row> {
    let mut rows = Vec::new();
    for loaded in projects {
        let mut locales: BTreeSet<String> = loaded.project.locales();
        locales.extend(loaded.config.shipped.iter().cloned());
        for locale in locales {
            let mut counts = BTreeMap::new();
            for item in items(loaded, &locale) {
                *counts.entry(item.status).or_insert(0) += 1;
            }
            rows.push(Row {
                project: loaded.project.name.clone(),
                shipped: loaded.config.shipped.contains(&locale),
                locale,
                counts,
            });
        }
    }
    rows
}

/// The rows as a text table.
pub fn table(rows: &[Row]) -> String {
    let mut out = String::from("project\tlocale\tshipped\treviewed\tdraft\tstale\tmissing\n");
    for row in rows {
        let n = |s| row.counts.get(&s).copied().unwrap_or(0);
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            row.project,
            row.locale,
            if row.shipped { "yes" } else { "no" },
            n(Status::Reviewed),
            n(Status::Draft),
            n(Status::Stale),
            n(Status::Missing),
        );
    }
    if rows.is_empty() {
        out.push_str("(no translated locales yet)\n");
    }
    out
}
