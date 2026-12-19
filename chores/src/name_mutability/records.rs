//! Resource records, `<project>/docs/resources/<id>.toml` (NAM-203).

use serde::{Deserialize, Serialize};

/// One resource record.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Record {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub lifecycle: String,
    /// What the resource is for, in words.
    pub purpose: String,
    #[serde(default)]
    pub created: Option<String>,
    /// The config files that bind it.
    #[serde(default)]
    pub bound_in: Vec<String>,
}

/// A record file as read: its path from the repo root, and the record or
/// why it couldn't be parsed.
#[derive(Debug, Clone)]
pub struct RecordFile {
    pub path: String,
    pub record: Result<Record, String>,
}

/// Whether `path` is a resource record's path.
pub fn is_record_path(path: &str) -> bool {
    let p = std::path::Path::new(path);
    p.extension().is_some_and(|e| e == "toml")
        && p.parent().is_some_and(|d| d.ends_with("docs/resources"))
}

/// The ID a record file's name says it holds.
pub fn stem(path: &str) -> &str {
    std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
}

/// Parse one record file.
pub fn parse(path: &str, text: &str) -> RecordFile {
    RecordFile {
        path: path.to_string(),
        record: toml::from_str(text).map_err(|e| e.to_string()),
    }
}
