//! The files that say what is reviewed and shipped: a project's
//! `docs/i18n.toml`, a Fluent file's `<feature>.review.toml` and a
//! translated page's front matter.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// `<project>/docs/i18n.toml`.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Locales users see (decision 0002 point 10.6). Jim approves each.
    #[serde(default)]
    pub shipped: Vec<String>,
    /// What may not fall back to `en-US` in a shipped locale: a Fluent
    /// file (`privacy.ftl`), one message (`privacy.ftl#intro`) or a user
    /// guide page (`docs/user/README.md`). A trailing `*` matches a prefix.
    #[serde(default)]
    pub no_fallback: Vec<String>,
    /// `chores i18n strings`: text literals left in `rsx!` and
    /// `index.html`. It only goes down.
    pub strings: Option<usize>,
}

impl Config {
    /// Whether the item named `key` (`file.ftl#id` or `docs/user/page.md`)
    /// may not fall back.
    pub fn must_review(&self, file: &str, key: &str) -> bool {
        self.no_fallback.iter().any(|pattern| {
            let matches = |name: &str| match pattern.strip_suffix('*') {
                Some(prefix) => name.starts_with(prefix),
                None => name == pattern,
            };
            matches(file) || matches(key)
        })
    }
}

/// A translation's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Draft,
    Reviewed,
}

/// One message's line in a review file, or a page's front matter.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    /// Hash of the `en-US` text it was translated from.
    pub source: String,
    pub state: State,
    /// The native reviewer's handle, once reviewed.
    #[serde(default)]
    pub reviewer: Option<String>,
    #[serde(default)]
    pub date: Option<toml::value::Datetime>,
}

/// A review file: message id to review.
pub type ReviewFile = BTreeMap<String, Review>;

/// Where a translated message or page stands against `en-US`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Reviewed,
    Draft,
    Stale,
    Missing,
}

/// The status of a translation given whether it exists, its review, and
/// the current `en-US` hash. No review means a draft.
pub fn status(exists: bool, review: Option<&Review>, source_hash: &str) -> Status {
    match (exists, review) {
        (false, _) => Status::Missing,
        (true, None) => Status::Draft,
        (true, Some(r)) if r.source != source_hash => Status::Stale,
        (true, Some(r)) => match r.state {
            State::Reviewed => Status::Reviewed,
            State::Draft => Status::Draft,
        },
    }
}

/// The review in a translated page's front matter: `key: value` lines
/// between `---` lines at the top (`source`, `state`, `reviewer`,
/// `date`). `Ok(None)` when it has none.
///
/// # Errors
///
/// Front matter without `source` or `state`, or with an unknown key.
pub fn front_matter(text: &str) -> Result<Option<Review>, String> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return Ok(None);
    }
    let mut table = toml::Table::new();
    for line in lines.by_ref() {
        if line.trim_end() == "---" {
            break;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        table.insert(
            key.trim().to_string(),
            toml::Value::String(value.to_string()),
        );
    }
    let keys: BTreeSet<&str> = table.keys().map(String::as_str).collect();
    if !keys.contains("source") && !keys.contains("state") {
        return Ok(None);
    }
    // A date is written plain in front matter; parse it as TOML's.
    if let Some(toml::Value::String(date)) = table.get("date").cloned() {
        let parsed = date
            .parse::<toml::value::Datetime>()
            .map_err(|e| format!("date `{date}`: {e}"))?;
        table.insert("date".to_string(), toml::Value::Datetime(parsed));
    }
    toml::Value::Table(table)
        .try_into()
        .map(Some)
        .map_err(|e| e.to_string())
}
