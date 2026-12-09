//! Short, stable IDs for human tasks (`id: HUM-7K3Q` in the front matter of
//! `issues/human/<slug>.md`), so Jim can name a task when he reports back.
//! The same algorithm as `chores/src/human_id.rs` (ISS-005 in
//! `standards/scripts/issues.sh`): an FNV-1a hash of the slug in four
//! Crockford base32 characters, then of `<slug>#1`, `<slug>#2` and so on
//! while the ID is taken. No counter, so parallel PRs never collide on one.

use std::collections::BTreeSet;

/// Crockford base32: no I, L, O or U.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The ID for `slug` on try number `attempt` (0 first).
#[must_use]
pub fn human_task_id(slug: &str, attempt: u32) -> String {
    let key = if attempt == 0 {
        slug.to_string()
    } else {
        format!("{slug}#{attempt}")
    };
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    let mut id = String::from("HUM-");
    for i in (0..4).rev() {
        let index = usize::try_from((hash >> (i * 5)) & 31).unwrap_or(0);
        id.push(char::from(ALPHABET[index]));
    }
    id
}

/// The first ID for `slug` that `taken` doesn't hold.
#[must_use]
pub fn free_human_task_id(slug: &str, taken: &BTreeSet<String>) -> String {
    (0..u32::MAX)
        .map(|attempt| human_task_id(slug, attempt))
        .find(|id| !taken.contains(id))
        .unwrap_or_else(|| human_task_id(slug, 0))
}

/// The `id` front matter field of a human task file, if it has one.
#[must_use]
pub fn read_human_task_id(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    lines
        .take_while(|l| l.trim_end() != "---")
        .find_map(|l| l.strip_prefix("id:"))
        .map(|v| v.trim().trim_matches('"').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_chores() {
        // Pinned: chores/src/human_id.rs has the same vectors.
        assert_eq!(human_task_id("make-the-backup-key", 0), "HUM-4JJG");
        assert_eq!(human_task_id("make-the-backup-key", 1), "HUM-FJ48");
        let taken: BTreeSet<String> = ["HUM-4JJG".to_string()].into();
        assert_eq!(
            free_human_task_id("make-the-backup-key", &taken),
            "HUM-FJ48"
        );
        assert_eq!(
            read_human_task_id("---\nid: HUM-4JJG\n---\n").as_deref(),
            Some("HUM-4JJG")
        );
        assert_eq!(read_human_task_id("no front matter"), None);
    }
}
