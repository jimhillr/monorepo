//! Short, stable IDs for human tasks (`id: HUM-7K3Q` in the front matter of
//! `issues/human/<slug>.md`), so Jim can name a task when he reports back
//! ("HUM-7K3Q is done"). See "Human issues" in
//! standards/docs/issue-management.md (ISS-005).
//!
//! An ID is a hash of the task's slug, not a counter: two PRs that add tasks
//! at the same time never edit the same file or pick the same number. The
//! ID is written once and kept, so renaming the file doesn't change it. When
//! a hash is already taken, the next try hashes `<slug>#1`, `<slug>#2`, and
//! so on. `evals_model::human_id` uses the same algorithm.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

/// Every ID starts with this.
pub const PREFIX: &str = "HUM-";

/// Crockford base32: no I, L, O or U, so an ID reads back without doubt.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// The ID for `slug` on try number `attempt` (0 first).
pub fn candidate(slug: &str, attempt: u32) -> String {
    let key = if attempt == 0 {
        slug.to_string()
    } else {
        format!("{slug}#{attempt}")
    };
    // FNV-1a, 64 bit.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in key.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    let mut id = String::from(PREFIX);
    for i in (0..4).rev() {
        let index = usize::try_from((hash >> (i * 5)) & 31).unwrap_or(0);
        id.push(char::from(ALPHABET[index]));
    }
    id
}

/// The `id` front matter field of a task file, if it has one.
pub fn read_id(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    lines
        .take_while(|l| l.trim_end() != "---")
        .find_map(|l| l.strip_prefix("id:"))
        .map(|v| v.trim().trim_matches('"').to_string())
}

/// The IDs already used in `root/issues/human/`.
pub fn existing_ids(root: &Path) -> Result<BTreeSet<String>> {
    let dir = root.join("issues/human");
    let mut ids = BTreeSet::new();
    if !dir.is_dir() {
        return Ok(ids);
    }
    for entry in fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "md") {
            let text =
                fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
            ids.extend(read_id(&text));
        }
    }
    Ok(ids)
}

/// The first candidate for `slug` that no task in `taken` uses.
pub fn free_id(slug: &str, taken: &BTreeSet<String>) -> String {
    (0..u32::MAX)
        .map(|attempt| candidate(slug, attempt))
        .find(|id| !taken.contains(id))
        .unwrap_or_else(|| candidate(slug, 0))
}

/// One line per task in `root/issues/human/` (`HUM-7K3Q issues/human/x.md`),
/// sorted by path. With `write`, first gives each task without an ID its
/// free ID, as the first front matter field; marks those lines `added`.
pub fn list(root: &Path, write: bool) -> Result<String> {
    let dir = root.join("issues/human");
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension().is_some_and(|e| e == "md")
                && p.file_name().is_some_and(|n| n != "README.md")
        })
        .collect();
    paths.sort();
    let mut taken = existing_ids(root)?;
    let mut out = String::new();
    for path in paths {
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let rel = crate::issues::relative(root, &path);
        if let Some(id) = read_id(&text) {
            let _ = writeln!(out, "{id} {rel}");
            continue;
        }
        let Some(rest) = text.strip_prefix("---\n").filter(|_| write) else {
            let _ = writeln!(out, "missing {rel}");
            continue;
        };
        let slug = rel
            .trim_start_matches("issues/human/")
            .trim_end_matches(".md");
        let id = free_id(slug, &taken);
        fs::write(&path, format!("---\nid: {id}\n{rest}"))
            .with_context(|| format!("writing {}", path.display()))?;
        let _ = writeln!(out, "{id} {rel} added");
        taken.insert(id);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_stable() {
        // Pinned: evals_model::human_id has the same vectors.
        assert_eq!(candidate("make-the-backup-key", 0), "HUM-4JJG");
        assert_eq!(candidate("make-the-backup-key", 1), "HUM-FJ48");
    }

    #[test]
    fn skips_taken_ids() {
        let taken: BTreeSet<String> = [candidate("x", 0), candidate("x", 1)].into();
        assert_eq!(free_id("x", &taken), candidate("x", 2));
        assert_eq!(free_id("x", &BTreeSet::new()), candidate("x", 0));
    }

    #[test]
    fn reads_the_id_field() -> Result<()> {
        assert_eq!(
            read_id("---\nid: HUM-7K3Q\nadded: 2026-12-08\n---\n\nText id: no\n").as_deref(),
            Some("HUM-7K3Q")
        );
        assert_eq!(
            read_id("---\nadded: 2026-12-08\n---\n\nid: HUM-7K3Q\n"),
            None
        );
        let dir = tempfile::tempdir()?;
        fs::create_dir_all(dir.path().join("issues/human"))?;
        fs::write(
            dir.path().join("issues/human/a.md"),
            "---\nid: HUM-AAAA\n---\n\nx\n",
        )?;
        fs::write(dir.path().join("issues/human/README.txt"), "id: HUM-BBBB")?;
        let ids = existing_ids(dir.path())?;
        assert_eq!(ids.into_iter().collect::<Vec<_>>(), ["HUM-AAAA"]);
        Ok(())
    }

    #[test]
    fn lists_and_backfills() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir_all(root.join("issues/human"))?;
        fs::write(root.join("issues/human/README.md"), "# Human issues\n")?;
        fs::write(
            root.join("issues/human/a.md"),
            "---\nid: HUM-AAAA\n---\n\nx\n",
        )?;
        fs::write(
            root.join("issues/human/b.md"),
            "---\nadded: 2026-12-08\n---\n\ny\n",
        )?;
        assert_eq!(
            list(root, false)?,
            "HUM-AAAA issues/human/a.md\nmissing issues/human/b.md\n"
        );
        let id = candidate("b", 0);
        assert_eq!(
            list(root, true)?,
            format!("HUM-AAAA issues/human/a.md\n{id} issues/human/b.md added\n")
        );
        assert_eq!(
            fs::read_to_string(root.join("issues/human/b.md"))?,
            format!("---\nid: {id}\nadded: 2026-12-08\n---\n\ny\n")
        );
        Ok(())
    }
}
