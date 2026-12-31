//! The access history's SHA-256 hash chain (decision 0002 item 5). Each
//! row's hash covers its fields and the hash before it, so a row edited
//! or deleted with a deploy token breaks the chain, and [`verify`] finds
//! where.

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

use super::HistoryEntry;

/// The `prev_hash` of the first row.
pub const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// The hash of `entry`'s fields and its `prev_hash`.
#[must_use]
pub fn hash(entry: &HistoryEntry) -> String {
    hash_fields(&[
        Some(&entry.id.to_string()),
        Some(&entry.at.to_string()),
        Some(&entry.actor_sub),
        Some(&entry.sub),
        entry.level_before.as_deref(),
        entry.level_after.as_deref(),
        Some(&entry.reason),
        Some(&entry.prev_hash),
    ])
}

/// The SHA-256 of `fields`, as lowercase hex. Each field is written with
/// its length (`None` as `~`), so no two different rows write the same
/// bytes. The flags history ([`crate::flags`]) chains the same way.
#[must_use]
pub fn hash_fields(fields: &[Option<&str>]) -> String {
    let mut text = String::new();
    for field in fields {
        match field {
            Some(v) => {
                let _ = write!(text, "{}:{v};", v.len());
            }
            None => text.push_str("~;"),
        }
    }
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Where a history starts: the number and hash of the row before its first,
/// which is `0` and [`GENESIS`] until its oldest rows end
/// ([`super::HISTORY_SECS`]).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct HistoryStart {
    /// The last row that ended.
    pub id: u64,
    /// Its hash, which the first row kept names as its `prev_hash`.
    pub hash: String,
}

impl Default for HistoryStart {
    fn default() -> Self {
        Self {
            id: 0,
            hash: GENESIS.to_owned(),
        }
    }
}

/// Where the chain broke: the first row whose id, `prev_hash` or hash
/// isn't what the rows before it say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainBreak {
    /// The id of the first bad row, or of the row expected next.
    pub id: u64,
    /// What is wrong with it.
    pub message: String,
}

impl std::fmt::Display for ChainBreak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "access history row {}: {}", self.id, self.message)
    }
}

impl std::error::Error for ChainBreak {}

/// Checks the whole history, oldest first: ids run on from `start` with no
/// gap, each row names the hash before it, and each hash is right.
///
/// # Errors
///
/// The first [`ChainBreak`].
pub fn verify(start: &HistoryStart, entries: &[HistoryEntry]) -> Result<(), ChainBreak> {
    let mut prev = start.hash.clone();
    for (expected, entry) in (start.id + 1..).zip(entries) {
        let fail = |message: &str| ChainBreak {
            id: expected,
            message: message.to_owned(),
        };
        if entry.id != expected {
            return Err(fail(&format!(
                "found id {}: a row is missing or out of order",
                entry.id
            )));
        }
        if entry.prev_hash != prev {
            return Err(fail("its prev_hash isn't the hash of the row before"));
        }
        if entry.hash != hash(entry) {
            return Err(fail("its hash doesn't match its fields: it was edited"));
        }
        prev.clone_from(&entry.hash);
    }
    Ok(())
}
