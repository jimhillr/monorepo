//! All of history as the patch `git log -p -U0` prints, for the secrets scan
//! ([`crate::gitleaks`]): every commit the checkout has, on every branch and
//! tag, and the lines each one added. In Rust (gitoxide), so the image needs
//! no git binary.
//!
//! Only what gitleaks reads is written: the commit, the file and its added
//! lines with their line numbers. Removed lines are left out, since an earlier
//! commit added each of them. Like `git log -p`, a merge commit shows nothing
//! of its own, a binary file is skipped, and a renamed file shows only the
//! lines that changed.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;

use gix::ObjectId;
use gix::bstr::{BStr, ByteSlice};
use gix::diff::blob::{Algorithm, InternedInput, diff_with_slider_heuristics};
use gix::object::tree::diff::ChangeDetached as Change;
use gix::objs::tree::EntryMode;

/// How much of a file git looks at for a NUL byte, which makes it binary.
const BINARY_LOOK: usize = 8000;

/// Writes the patch of every commit `repo`'s references reach to `out`.
/// Answers how many commits added lines, which is how many a reader of the
/// patch must find in it.
///
/// # Errors
///
/// When an object can't be read or `out` can't be written: never a part of
/// history without saying so.
pub fn write(repo: &gix::Repository, out: &mut impl Write) -> Result<usize, String> {
    let commits = repo
        .rev_walk(tips(repo)?)
        .all()
        .map_err(|e| format!("walking the history: {e}"))?;
    let mut with_lines = 0;
    for commit in commits {
        let commit = commit.map_err(|e| format!("walking the history: {e}"))?;
        let parents: Vec<ObjectId> = commit.parent_ids().map(gix::Id::detach).collect();
        if parents.len() > 1 {
            continue;
        }
        let patch = commit_patch(repo, commit.id, parents.first().copied())
            .map_err(|e| format!("reading {}: {e}", commit.id))?;
        if !patch.is_empty() {
            with_lines += 1;
            out.write_all(&patch)
                .map_err(|e| format!("writing the patch: {e}"))?;
        }
    }
    out.flush().map_err(|e| format!("writing the patch: {e}"))?;
    Ok(with_lines)
}

/// The commit each reference points at. A tag of anything else has no
/// history to read.
fn tips(repo: &gix::Repository) -> Result<BTreeSet<ObjectId>, String> {
    let fail = |e: &dyn std::fmt::Display| format!("reading the references: {e}");
    let mut tips = BTreeSet::new();
    for reference in repo
        .references()
        .map_err(|e| fail(&e))?
        .all()
        .map_err(|e| fail(&e))?
    {
        let id = reference
            .map_err(|e| fail(&e))?
            .into_fully_peeled_id()
            .map_err(|e| fail(&e))?;
        if id.header().map_err(|e| fail(&e))?.kind().is_commit() {
            tips.insert(id.detach());
        }
    }
    Ok(tips)
}

/// One commit's header and added lines, or nothing when it added none.
fn commit_patch(
    repo: &gix::Repository,
    id: ObjectId,
    parent: Option<ObjectId>,
) -> Result<Vec<u8>, String> {
    let tree = |id: ObjectId| {
        let commit = repo.find_commit(id).map_err(|e| e.to_string())?;
        commit.tree().map_err(|e| e.to_string())
    };
    let old = parent.map(tree).transpose()?;
    let new = tree(id)?;
    let mut files = Vec::new();
    for change in repo
        .diff_tree_to_tree(old.as_ref(), Some(&new), None)
        .map_err(|e| e.to_string())?
    {
        if let Some((path, before, after)) = sides(&change) {
            file_patch(repo, path, before, after, &mut files)?;
        }
    }
    if files.is_empty() {
        return Ok(files);
    }
    let mut patch = header(repo, id)?;
    patch.append(&mut files);
    Ok(patch)
}

/// A changed file's path, what it held before (`None` for a new one) and what
/// it holds now; `None` for a deletion and for what isn't a file.
fn sides(change: &Change) -> Option<(&BStr, Option<ObjectId>, ObjectId)> {
    let file = |mode: &EntryMode| mode.is_blob_or_symlink();
    match change {
        Change::Addition {
            location,
            entry_mode,
            id,
            ..
        } if file(entry_mode) => Some((location.as_bstr(), None, *id)),
        Change::Modification {
            location,
            previous_entry_mode,
            previous_id,
            entry_mode,
            id,
        } if file(entry_mode) => {
            let before = file(previous_entry_mode).then_some(*previous_id);
            Some((location.as_bstr(), before, *id))
        }
        Change::Rewrite {
            location,
            source_id,
            entry_mode,
            id,
            ..
        } if file(entry_mode) => Some((location.as_bstr(), Some(*source_id), *id)),
        _ => None,
    }
}

/// The commit the way `git log` heads its patch.
fn header(repo: &gix::Repository, id: ObjectId) -> Result<Vec<u8>, String> {
    let mut text = crate::checkout::log_one(repo, id)?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// Adds the lines `after` has and `before` doesn't, as one file's patch.
fn file_patch(
    repo: &gix::Repository,
    path: &BStr,
    before: Option<ObjectId>,
    after: ObjectId,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    if before == Some(after) {
        return Ok(());
    }
    let read = |id: ObjectId| {
        repo.find_blob(id)
            .map(|mut blob| blob.take_data())
            .map_err(|e| format!("{path}: {e}"))
    };
    let new = read(after)?;
    if new.is_empty() || is_binary(&new) {
        return Ok(());
    }
    // Git shows no lines when either side is binary. The new side's are shown
    // here all the same, all of them: they are text, and may hold a secret.
    let old = before.map(read).transpose()?.unwrap_or_default();
    let old = if is_binary(&old) { Vec::new() } else { old };
    let input = InternedInput::new(old.as_slice(), new.as_slice());
    let diff = diff_with_slider_heuristics(Algorithm::Myers, &input);
    let lines: Vec<&[u8]> = new.lines_with_terminator().collect();
    let mut hunks = String::new();
    let mut body = Vec::new();
    for hunk in diff.hunks() {
        let added = hunk.after.start as usize..hunk.after.end as usize;
        let (Some(first), count) = (lines.get(added.clone()), added.len()) else {
            return Err(format!("{path}: the diff names lines that aren't there"));
        };
        if first.is_empty() {
            continue;
        }
        hunks.clear();
        let _ = writeln!(hunks, "@@ -0,0 +{},{count} @@", added.start + 1);
        body.extend_from_slice(hunks.as_bytes());
        for line in first {
            body.push(b'+');
            body.extend_from_slice(line);
        }
        if !body.ends_with(b"\n") {
            body.extend_from_slice(b"\n\\ No newline at end of file\n");
        }
    }
    if body.is_empty() {
        return Ok(());
    }
    let (a, b) = (quoted("a/", path), quoted("b/", path));
    // As git does, a tab ends a name with a space in it.
    let tab = if path.contains(&b' ') { "\t" } else { "" };
    let head = format!("diff --git {a} {b}\n--- {a}{tab}\n+++ {b}{tab}\n");
    out.extend_from_slice(head.as_bytes());
    out.append(&mut body);
    Ok(())
}

fn is_binary(data: &[u8]) -> bool {
    data.iter().take(BINARY_LOOK).any(|&byte| byte == 0)
}

/// `path` after `prefix`, in quotes with octal escapes when it holds a
/// character git quotes.
fn quoted(prefix: &str, path: &BStr) -> String {
    let plain = |byte: u8| (b' '..0x7f).contains(&byte) && byte != b'"' && byte != b'\\';
    let mut name = String::from(prefix);
    let mut quote = false;
    for &byte in path.iter() {
        if plain(byte) {
            name.push(char::from(byte));
            continue;
        }
        quote = true;
        match byte {
            b'"' => name.push_str("\\\""),
            b'\\' => name.push_str("\\\\"),
            _ => {
                let _ = write!(name, "\\{byte:03o}");
            }
        }
    }
    if quote { format!("\"{name}\"") } else { name }
}

#[cfg(test)]
pub(crate) mod tests;
