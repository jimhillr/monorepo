//! The flags history's hash chain, the same SHA-256 chain as the access
//! history ([`crate::access::chain`]).

use crate::access::chain::hash_fields;
use crate::access::{ChainBreak, HistoryStart};

use super::HistoryEntry;

/// The hash of `entry`'s fields and its `prev_hash`.
#[must_use]
pub fn hash(entry: &HistoryEntry) -> String {
    hash_fields(&[
        Some(&entry.id.to_string()),
        Some(&entry.at.to_string()),
        Some(&entry.actor_sub),
        Some(&entry.sub),
        Some(&entry.flag),
        entry.before.as_deref(),
        entry.after.as_deref(),
        Some(&entry.why),
        Some(&entry.prev_hash),
    ])
}

/// Checks the whole flags history, oldest first: ids run on from `start`
/// with no gap, each row names the hash before it, and each hash is right.
///
/// # Errors
///
/// The first [`ChainBreak`].
pub fn verify(start: &HistoryStart, entries: &[HistoryEntry]) -> Result<(), ChainBreak> {
    let mut prev = start.hash.clone();
    for (expected, entry) in (start.id + 1..).zip(entries) {
        let fail = |message: &str| ChainBreak {
            id: expected,
            message: format!("(flags) {message}"),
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
