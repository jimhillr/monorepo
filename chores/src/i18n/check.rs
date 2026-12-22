//! `chores i18n check` (decision 0002 point 12), in the audit:
//!
//!   I18N-001  A Fluent file doesn't parse.
//!   I18N-002  A translated message uses a variable its `en-US` message
//!             lacks, so it would show a raw `{$name}` error.
//!   I18N-003  A plural select misses a category its locale's language
//!             needs (Polish needs `one`, `few` and `many` beside `other`).
//!   I18N-004  A shipped locale has a message or page listed in
//!             `no_fallback` that isn't reviewed (missing, draft or stale).
//!   I18N-005  A review file or translated page whose `en-US` message,
//!             file or page no longer exists.
//!   I18N-006  `docs/i18n.toml`, a review file or a page's front matter
//!             doesn't parse, or `shipped` names a pseudo-locale, `en-US`
//!             or a tag CLDR doesn't know.
//!   I18N-007  A locale folder isn't a BCP 47 tag CLDR has plural rules
//!             for.
//!   I18N-008  A warning: a translated message `en-US` doesn't have (left
//!             over after a rename); delete it.

use std::collections::BTreeSet;

use super::Finding;
use super::load::{Loaded, LoadedCatalog};
use super::plurals::{PSEUDO, SOURCE, is_locale, needed};
use super::review::Status;
use super::status::items;

/// Every finding in one project.
pub fn check(loaded: &Loaded) -> Vec<Finding> {
    let mut out = loaded.findings.clone();
    shipped(loaded, &mut out);
    for catalog in &loaded.catalogs {
        locale_folders(catalog, &mut out);
        messages(catalog, &mut out);
        orphan_reviews(catalog, &mut out);
    }
    orphan_pages(loaded, &mut out);
    out
}

fn shipped(loaded: &Loaded, out: &mut Vec<Finding>) {
    let config = loaded.project.config_path();
    for locale in &loaded.config.shipped {
        if locale == SOURCE || PSEUDO.contains(&locale.as_str()) || !is_locale(locale) {
            let why =
                format!("`shipped` names `{locale}`: only a translated locale CLDR knows can ship");
            out.push(Finding::error("I18N-006", &config, why));
            continue;
        }
        for item in items(loaded, locale) {
            if item.status != Status::Reviewed && loaded.config.must_review(&item.file, &item.key) {
                let why = format!(
                    "`{}` is {:?} in shipped `{locale}` and is in `no_fallback`; have it reviewed",
                    item.key, item.status
                )
                .to_lowercase();
                out.push(Finding::error("I18N-004", &item.path, why));
            }
        }
    }
}

fn locale_folders(catalog: &LoadedCatalog, out: &mut Vec<Finding>) {
    let folders = catalog
        .catalog
        .ftl
        .keys()
        .chain(catalog.catalog.reviews.keys());
    let unique: BTreeSet<&String> = folders.collect();
    for locale in unique {
        if !PSEUDO.contains(&locale.as_str()) && !is_locale(locale) {
            let path = format!("{}/{locale}", catalog.catalog.dir);
            let why = "not a BCP 47 tag CLDR has plural rules for (such as `es` or `pt-BR`)";
            out.push(Finding::error("I18N-007", &path, why.to_string()));
        }
    }
}

fn messages(catalog: &LoadedCatalog, out: &mut Vec<Finding>) {
    for ((locale, file), translated) in &catalog.messages {
        if PSEUDO.contains(&locale.as_str()) {
            continue;
        }
        let path = catalog.catalog.path(locale, file);
        let source = catalog.messages(SOURCE, file);
        let needs = needed(locale).unwrap_or_default();
        for (id, message) in translated {
            for keys in &message.plurals {
                let missing: Vec<&str> = needs
                    .iter()
                    .copied()
                    .filter(|c| !keys.contains(*c))
                    .collect();
                if !missing.is_empty() {
                    let why = format!(
                        "`{id}`: a plural select lacks [{}] that `{locale}` needs",
                        missing.join("], [")
                    );
                    out.push(Finding::error("I18N-003", &path, why));
                }
            }
            if locale == SOURCE {
                continue;
            }
            let Some(original) = source.and_then(|s| s.get(id)) else {
                let why = format!("`{id}` isn't in the `en-US` file; delete it");
                out.push(Finding::warning("I18N-008", &path, why));
                continue;
            };
            for var in message.vars.difference(&original.vars) {
                let why = format!("`{id}` uses `${var}`, which the `en-US` message doesn't have");
                out.push(Finding::error("I18N-002", &path, why));
            }
        }
    }
}

fn orphan_reviews(catalog: &LoadedCatalog, out: &mut Vec<Finding>) {
    for ((locale, file), reviews) in &catalog.reviews {
        let path = catalog.catalog.review_path(locale, file);
        let source = catalog.messages(SOURCE, file);
        if source.is_none() && !catalog.catalog.source_files().contains(file) {
            let why = format!("there is no `en-US/{file}`; delete it");
            out.push(Finding::error("I18N-005", &path, why));
            continue;
        }
        for id in reviews.keys() {
            if source.is_some_and(|s| !s.contains_key(id)) {
                let why = format!("`{id}` isn't an `en-US` message in `{file}`; remove it");
                out.push(Finding::error("I18N-005", &path, why));
            }
        }
    }
}

fn orphan_pages(loaded: &Loaded, out: &mut Vec<Finding>) {
    for (locale, pages) in &loaded.project.translated_pages {
        for page in pages {
            if !loaded.pages.contains_key(page) {
                let path = loaded.project.page_path(Some(locale), page);
                let why = format!("there is no `en-US` page docs/user/{page}");
                out.push(Finding::error("I18N-005", &path, why));
            }
        }
    }
}
