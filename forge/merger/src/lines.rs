//! A three-way merge of one file's lines, for a landing whose branch and
//! main both changed the same file (forge decision 0007, step 2). It merges
//! like `git merge-file`: each side's changes against the base apply where
//! the other side left the lines alone, and changes that overlap or touch
//! are a conflict unless both sides made the same one. A conflict holds the
//! change for its author; this never writes conflict markers.
//!
//! Diffs use the histogram algorithm, git's default for merges.

use similar::{Algorithm, DiffTag, capture_diff_slices};
use std::ops::Range;

/// Files larger than this aren't merged (a conflict): it bounds the CPU a
/// landing spends.
pub const MAX_BYTES: usize = 512 * 1024;

/// Why a file couldn't be merged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// Both sides changed the same or neighbouring lines differently.
    Conflict,
    /// A side is binary (a NUL byte, as git decides) or too large.
    NotText,
}

/// One side's change: base lines `base` became that side's lines `side`.
#[derive(Debug, Clone)]
struct Hunk {
    base: Range<usize>,
    side: Range<usize>,
}

/// Merges `head` and `main`, both changed from `base`.
///
/// # Errors
///
/// [`Refused::Conflict`] when the changes overlap or touch and differ,
/// [`Refused::NotText`] for binary or very large files.
pub fn merge(base: &[u8], head: &[u8], main: &[u8]) -> Result<Vec<u8>, Refused> {
    if [base, head, main]
        .iter()
        .any(|b| b.len() > MAX_BYTES || is_binary(b))
    {
        return Err(Refused::NotText);
    }
    let (in_base, in_head, in_main) = (lines(base), lines(head), lines(main));
    let hh = hunks(&in_base, &in_head);
    let mh = hunks(&in_base, &in_main);
    // Every hunk with its side (0 head, 1 main), in base order.
    let mut all: Vec<(usize, &Hunk)> = hh
        .iter()
        .map(|hunk| (0, hunk))
        .chain(mh.iter().map(|hunk| (1, hunk)))
        .collect();
    all.sort_by_key(|(side, hunk)| (hunk.base.start, hunk.base.end, *side));
    let mut out: Vec<u8> = vec![];
    let mut at = 0;
    let mut first = 0;
    while first < all.len() {
        // A cluster: hunks whose base ranges overlap or touch.
        let lo = all[first].1.base.start;
        let mut hi = all[first].1.base.end;
        let mut next = first + 1;
        while next < all.len() && all[next].1.base.start <= hi {
            hi = hi.max(all[next].1.base.end);
            next += 1;
        }
        let group = &all[first..next];
        for line in &in_base[at..lo] {
            out.extend_from_slice(line);
        }
        let of = |side: usize, lines: &[&[u8]]| -> Option<Vec<u8>> {
            let mine: Vec<&Hunk> = group
                .iter()
                .filter(|(owner, _)| *owner == side)
                .map(|(_, hunk)| *hunk)
                .collect();
            if mine.is_empty() {
                return None;
            }
            let mut text = vec![];
            let mut pos = lo;
            for hunk in mine {
                for line in &in_base[pos..hunk.base.start] {
                    text.extend_from_slice(line);
                }
                for line in &lines[hunk.side.clone()] {
                    text.extend_from_slice(line);
                }
                pos = hunk.base.end;
            }
            for line in &in_base[pos..hi] {
                text.extend_from_slice(line);
            }
            Some(text)
        };
        match (of(0, &in_head), of(1, &in_main)) {
            (Some(one), None) | (None, Some(one)) => out.extend(one),
            (Some(ours), Some(theirs)) if ours == theirs => out.extend(ours),
            _ => return Err(Refused::Conflict),
        }
        at = hi;
        first = next;
    }
    for line in &in_base[at..] {
        out.extend_from_slice(line);
    }
    Ok(out)
}

/// Lines with their endings, so a missing final newline survives.
fn lines(text: &[u8]) -> Vec<&[u8]> {
    text.split_inclusive(|c| *c == b'\n').collect()
}

/// The changed regions of `new` against `old`, adjacent edits joined.
fn hunks(old: &[&[u8]], new: &[&[u8]]) -> Vec<Hunk> {
    let mut out: Vec<Hunk> = vec![];
    for op in capture_diff_slices(Algorithm::Histogram, old, new) {
        let (tag, o, n) = op.as_tag_tuple();
        if tag == DiffTag::Equal {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.base.end == o.start && last.side.end == n.start => {
                last.base.end = o.end;
                last.side.end = n.end;
            }
            _ => out.push(Hunk { base: o, side: n }),
        }
    }
    out
}

/// Git's test: a NUL byte in the first 8000 bytes.
fn is_binary(b: &[u8]) -> bool {
    b.iter().take(8000).any(|c| *c == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn ok(base: &str, head: &str, main: &str) -> String {
        String::from_utf8(merge(base.as_bytes(), head.as_bytes(), main.as_bytes()).expect("merges"))
            .expect("utf-8")
    }

    #[test]
    fn takes_changes_from_both_sides() {
        let base = "a\nb\nc\nd\ne\n";
        assert_eq!(
            ok(base, "A\nb\nc\nd\ne\n", "a\nb\nc\nd\nE\n"),
            "A\nb\nc\nd\nE\n"
        );
        assert_eq!(
            ok(base, "a\nb\nc\nd\ne\nf\n", "z\na\nb\nc\nd\ne\n"),
            "z\na\nb\nc\nd\ne\nf\n"
        );
        assert_eq!(ok(base, base, "a\nc\nd\ne\n"), "a\nc\nd\ne\n");
        assert_eq!(
            ok(base, "a\nB\nc\nd\ne\n", "a\nB\nc\nd\ne\n"),
            "a\nB\nc\nd\ne\n"
        );
        assert_eq!(ok("a\nb\nc", "a\nb\nc\nd", "A\nb\nc"), "A\nb\nc\nd");
    }

    #[test]
    fn overlapping_or_touching_changes_conflict() {
        let base = "a\nb\nc\nd\n";
        let r = |h: &str, m: &str| merge(base.as_bytes(), h.as_bytes(), m.as_bytes());
        assert_eq!(r("a\nX\nc\nd\n", "a\nY\nc\nd\n"), Err(Refused::Conflict));
        // Neighbouring lines conflict, as in git.
        assert_eq!(r("a\nX\nc\nd\n", "a\nb\nY\nd\n"), Err(Refused::Conflict));
        // Two different lines added at the same place.
        assert_eq!(
            r("a\nb\nX\nc\nd\n", "a\nb\nY\nc\nd\n"),
            Err(Refused::Conflict)
        );
        assert_eq!(merge(b"a\0", b"b\0", b"a\0c"), Err(Refused::NotText));
    }

    /// Agrees with `git merge-file` on clean merges and conflicts.
    #[test]
    fn git_agrees() {
        let tmp = std::env::temp_dir().join(format!("lines-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).expect("tmp");
        let base: String = (0..40).fold(String::new(), |mut acc, i| {
            use std::fmt::Write;
            let _ = writeln!(acc, "line {i}");
            acc
        });
        let edit = |text: &str, at: usize, with: &str| -> String {
            let mut v: Vec<String> = text.lines().map(|l| format!("{l}\n")).collect();
            v[at] = with.to_string();
            v.concat()
        };
        let cases = [
            (edit(&base, 3, "head 3\n"), edit(&base, 30, "main 30\n")),
            (edit(&base, 10, "head 10\nmore\n"), edit(&base, 12, "")),
            (edit(&base, 10, "x\n"), edit(&base, 11, "y\n")),
            (edit(&base, 10, "x\n"), edit(&base, 10, "x\n")),
            (
                edit(&edit(&base, 5, "h5\n"), 25, "h25\n"),
                edit(&base, 15, "m15\n"),
            ),
        ];
        for (head, main) in cases {
            for (name, text) in [("base", &base), ("head", &head), ("main", &main)] {
                std::fs::write(tmp.join(name), text).expect("write");
            }
            let git = Command::new("git")
                .args(["merge-file", "-p", "head", "base", "main"])
                .current_dir(&tmp)
                .output()
                .expect("git");
            let ours = merge(base.as_bytes(), head.as_bytes(), main.as_bytes());
            match git.status.code() {
                Some(0) => assert_eq!(ours.as_deref(), Ok(git.stdout.as_slice())),
                _ => assert_eq!(
                    ours,
                    Err(Refused::Conflict),
                    "git: {}",
                    String::from_utf8_lossy(&git.stderr)
                ),
            }
        }
        std::fs::remove_dir_all(&tmp).ok();
    }
}
