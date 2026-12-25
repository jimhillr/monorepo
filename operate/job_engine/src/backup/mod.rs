//! The nightly database backup (reliability decision 0004, phase 1): every
//! production D1 database, read with a token that can only read, written as
//! one gzipped SQL file and a plain manifest to the locked backup bucket.
//!
//! - [`sql`] builds the queries and the statements of the file.
//! - [`export`] reads one database through a [`export::Source`] and writes
//!   its file. No I/O of its own, so `cargo test` backs up and restores
//!   every product's real tables on SQLite.
//! - This file says which databases, under which names, and the report.
//!
//! Nothing is listed by hand: a new product's database is backed up from
//! the night it exists.

pub mod export;
pub mod sql;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::free_tiers::Status;
use export::Export;

/// The job's name: its report is `reports/database-backup.json`.
pub const JOB: &str = "database-backup";

/// How long the bucket keeps each copy, set on it by `free-tiers.sh`
/// (`cf_r2_set_backup_retention`; a test keeps the two in step). Every copy
/// is gone within a year, which is what Blue Eel promises guardians.
pub const DAILY_DAYS: u64 = 35;
pub const WEEKLY_DAYS: u64 = 358;

/// The storage the backups may grow to: 1 GiB of R2's free 10 GB
/// (reliability decision 0004, item 8). Past it the report turns yellow.
pub const STORAGE_BUDGET_BYTES: u64 = 1024 * 1024 * 1024;

/// One live database, from `GET /accounts/{id}/d1/database`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Database {
    pub name: String,
    pub uuid: String,
}

/// The live databases in a `GET /accounts/{id}/d1/database` answer.
///
/// # Errors
///
/// When the answer isn't a success, a database has no name or ID, or there
/// are more than the page holds: a database left out must never go unseen.
pub fn parse_databases(body: &str) -> Result<Vec<Database>, String> {
    let v: Value =
        serde_json::from_str(body).map_err(|e| format!("databases: invalid JSON: {e}"))?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("databases: Cloudflare API error: {}", v["errors"]));
    }
    let list = v["result"].as_array().ok_or("databases: no list")?;
    let total = v["result_info"]["total_count"].as_u64().unwrap_or(0);
    if total > list.len() as u64 {
        return Err(format!("databases: read {} of {total}", list.len()));
    }
    list.iter()
        .map(|d| match (d["name"].as_str(), d["uuid"].as_str()) {
            (Some(name), Some(uuid)) if is_plain(name) && is_plain(uuid) => Ok(Database {
                name: name.to_owned(),
                uuid: uuid.to_owned(),
            }),
            _ => Err("databases: one has no usable name or ID".to_owned()),
        })
        .collect()
}

/// Letters, digits, `-` and `_`: safe in a URL and an object key.
fn is_plain(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Whether a database is production, so backed up. A resource ID says so
/// (`jhr-db-p1-...`, NAM-209); the ones named before resource IDs all are.
/// The evidence copy of a recovery (`p2`, reliability decision 0005 item 11)
/// must be gone in 30 days, so it never goes into a bucket locked for a
/// year.
#[must_use]
pub fn is_production(name: &str) -> bool {
    name.strip_prefix("jhr-db-")
        .is_none_or(|rest| rest.starts_with("p1-"))
}

/// Where tonight's copies of a database go, without their ending. The full
/// time is in the name because a locked object can't be written again, not
/// even by a second try moments later. Sundays
/// also write the weekly copy.
#[must_use]
pub fn object_stems(database: &str, taken_at: &str, sunday: bool) -> Vec<String> {
    let time = taken_at.trim_end_matches('Z').replace([':', '.'], "-");
    let mut stems = vec![format!("daily/{database}/{time}Z")];
    if sunday {
        stems.push(format!("weekly/{database}/{time}Z"));
    }
    stems
}

/// Whether a time in milliseconds since the Unix epoch is on a Sunday, UTC.
#[must_use]
pub fn is_sunday(ms: i64) -> bool {
    // 1970-01-01 was a Thursday.
    (ms.div_euclid(86_400_000) + 4).rem_euclid(7) == 0
}

/// The plain record beside each file (secrets decision 0005, item 6), so a
/// copy can be checked, and is known to have existed even if it is lost.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub database: String,
    pub taken_at: String,
    /// Of the `.sql.gz` file.
    pub sha256: String,
    pub bytes: u64,
    /// The whole database was read in one transaction.
    pub one_moment: bool,
    /// Rows in the file, per table.
    pub rows: BTreeMap<String, u64>,
    /// Rows left out because their owner deleted their account, per table
    /// (PRIV-401).
    pub left_out: BTreeMap<String, u64>,
}

impl Manifest {
    #[must_use]
    pub fn new(database: &str, taken_at: &str, export: &Export) -> Self {
        Self {
            version: 1,
            database: database.to_owned(),
            taken_at: taken_at.to_owned(),
            sha256: export.sha256_hex(),
            bytes: export.gzip.len() as u64,
            one_moment: export.one_moment,
            rows: export.rows.clone(),
            left_out: export.left_out.clone(),
        }
    }
}

/// How one database's backup went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseResult {
    pub database: String,
    pub status: Status,
    /// The files written, newest night only.
    pub keys: Vec<String>,
    pub bytes: u64,
    pub rows: u64,
    pub left_out: u64,
    /// Why it failed, or empty.
    pub error: String,
}

impl DatabaseResult {
    #[must_use]
    pub fn done(manifest: &Manifest, keys: Vec<String>) -> Self {
        Self {
            database: manifest.database.clone(),
            status: Status::Green,
            keys,
            bytes: manifest.bytes,
            rows: manifest.rows.values().sum(),
            left_out: manifest.left_out.values().sum(),
            error: String::new(),
        }
    }

    #[must_use]
    pub fn failed(database: &str, error: String) -> Self {
        Self {
            database: database.to_owned(),
            status: Status::Red,
            keys: Vec::new(),
            bytes: 0,
            rows: 0,
            left_out: 0,
            error,
        }
    }
}

/// `reports/database-backup.json`. Counts and names only, never a row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupReport {
    pub version: u32,
    pub taken_at: String,
    /// Red when any database has no copy from tonight, or none was found.
    pub status: Status,
    pub databases: Vec<DatabaseResult>,
    /// Live databases that are not production, so not backed up.
    pub not_backed_up: Vec<String>,
    /// What the bucket grows to if every night is like this one.
    pub kept_bytes: u64,
    /// Why the job couldn't start, or empty.
    pub error: String,
}

impl BackupReport {
    #[must_use]
    pub fn new(
        taken_at: String,
        databases: Vec<DatabaseResult>,
        not_backed_up: Vec<String>,
    ) -> Self {
        let night: u64 = databases.iter().map(|d| d.bytes).sum();
        let kept_bytes = night.saturating_mul(DAILY_DAYS + WEEKLY_DAYS.div_ceil(7));
        let status = if databases.is_empty() || databases.iter().any(|d| d.status == Status::Red) {
            Status::Red
        } else if kept_bytes > STORAGE_BUDGET_BYTES {
            Status::Yellow
        } else {
            Status::Green
        };
        Self {
            version: 1,
            taken_at,
            status,
            databases,
            not_backed_up,
            kept_bytes,
            error: String::new(),
        }
    }

    #[must_use]
    pub fn failed(taken_at: String, error: String) -> Self {
        Self {
            error,
            ..Self::new(taken_at, Vec::new(), Vec::new())
        }
    }

    /// One line for the log.
    #[must_use]
    pub fn summary(&self) -> String {
        let done = self
            .databases
            .iter()
            .filter(|d| d.status == Status::Green)
            .count();
        format!(
            "{JOB}: {done} of {} databases backed up, about {} bytes kept",
            self.databases.len(),
            self.kept_bytes
        )
    }
}
