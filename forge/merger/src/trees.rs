//! Tree swapping for a landing when main moved since the branch's base
//! (forge decision 0007, step 2): a three-way merge of git trees, path by
//! path, with no checkout and no file contents.
//!
//! For each directory it compares the base's entry for a name with the
//! head's and main's. Whichever s                .filter(|id| known(id).is_none()),e changed it wins; if both changed it the
//! same way, that's kept; if both changed a directory, it merges inside it;
//! if both changed a regular file, its lines are merged like `git
//! merge-file` ([`crate::lines`]); anything else (overlapping line changes,
//! a symlink or submodule both changed, or one made a file what the other
//! made a directory) is a conflict, and the change is held for its author.
//! Only the trees along changed paths, and the files both sides changed,
//! are read, so a landing fetches a few small objects.
//!
//! Pure and resumable: [`merge`] works from the trees it has and says which
//! ones it still needs, and the glue fetches those and calls it again.

use crate::lines;
use crate::wire::{Id, Kind, Object, hex};
use std::collections::HashMap;
use std::hash::BuildHasher;

/// A tree entry's mode for a directory.
pub const DIR: &str = "40000";

/// The ID of the tree with no entries. Forges may not serve it, so it is
/// never fetched.
const EMPTY_TREE: Id = [
    0x4b, 0x82, 0x5d, 0xc6, 0x42, 0xcb, 0x6e, 0xb9, 0xa0, 0x60, 0xe5, 0x4b, 0xf8, 0xd6, 0x92, 0x88,
    0xfb, 0xee, 0x49, 0x04,
];

/// One entry of a tree object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Octal mode as git writes it: `100644`, `100755`, `120000`, `40000`,
    /// `160000`.
    pub mode: String,
    pub name: Vec<u8>,
    pub id: Id,
}

impl Entry {
    #[must_use]
    pub fn is_dir(&self) -> bool {
        self.mode == DIR
    }
}

/// Reads a tree object: `<mode> <name>\0<20-byte id>` entries.
#[must_use]
pub fn parse_tree(data: &[u8]) -> Option<Vec<Entry>> {
    let mut out = vec![];
    let mut rest = data;
    while !rest.is_empty() {
        let sp = rest.iter().position(|b| *b == b' ')?;
        let mode = std::str::from_utf8(&rest[..sp]).ok()?.to_string();
        rest = &rest[sp + 1..];
        let nul = rest.iter().position(|b| *b == 0)?;
        let name = rest[..nul].to_vec();
        rest = &rest[nul + 1..];
        let id: Id = rest.get(..20)?.try_into().ok()?;
        rest = &rest[20..];
        out.push(Entry { mode, name, id });
    }
    Some(out)
}

/// Writes a tree object in git's order: by name, a directory's name
/// compared as if it ended in `/`.
#[must_use]
pub fn write_tree(entries: &[Entry]) -> Object {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_key(|e| sort_key(e));
    let mut data = vec![];
    for e in sorted {
        data.extend_from_slice(e.mode.as_bytes());
        data.push(b' ');
        data.extend_from_slice(&e.name);
        data.push(0);
        data.extend_from_slice(&e.id);
    }
    Object {
        kind: Kind::Tree,
        data,
    }
}

fn sort_key(e: &Entry) -> Vec<u8> {
    let mut k = e.name.clone();
    if e.is_dir() {
        k.push(b'/');
    }
    k
}

/// Where a merge stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Merged {
    /// The merged root tree's ID and the new tree objects to push (the
    /// forges have every other object already).
    Done { root: Id, new: Vec<Object> },
    /// Fetch these trees and file contents (blobs) and call [`merge`]
    /// again.
    Need { trees: Vec<Id>, blobs: Vec<Id> },
    /// Both sides changed this path: hold the change.
    Conflict(String),
}

/// Three-way merges the trees `base`, `head` and `main`, using the tree
/// objects in `have` (by ID).
#[must_use]
pub fn merge<S: BuildHasher, B: BuildHasher>(
    base: Id,
    head: Id,
    main: Id,
    have: &HashMap<Id, Vec<Entry>, S>,
    blobs: &HashMap<Id, Vec<u8>, B>,
) -> Merged {
    let mut need = Need::default();
    let mut new = vec![];
    let mut cx = Cx {
        have,
        blobs,
        need: &mut need,
        new: &mut new,
    };
    match merge_dir(base, head, main, "", &mut cx) {
        Err(path) => Merged::Conflict(path),
        Ok(_) if !need.trees.is_empty() || !need.blobs.is_empty() => {
            for v in [&mut need.trees, &mut need.blobs] {
                v.sort_unstable();
                v.dedup();
            }
            Merged::Need {
                trees: need.trees,
                blobs: need.blobs,
            }
        }
        Ok(root) => Merged::Done { root, new },
    }
}

#[derive(Default)]
struct Need {
    trees: Vec<Id>,
    blobs: Vec<Id>,
}

/// What a merge reads and writes as it walks.
struct Cx<'a, S, B> {
    have: &'a HashMap<Id, Vec<Entry>, S>,
    blobs: &'a HashMap<Id, Vec<u8>, B>,
    need: &'a mut Need,
    new: &'a mut Vec<Object>,
}

/// A regular file's mode (not a symlink, submodule or directory).
fn regular(mode: &str) -> bool {
    mode == "100644" || mode == "100755"
}

/// Both sides changed a regular file: merge its lines. `Ok(None)` when its
/// contents still have to be fetched.
fn merge_file<S: BuildHasher, B: BuildHasher>(
    b: &Entry,
    h: &Entry,
    m: &Entry,
    here: &str,
    cx: &mut Cx<'_, S, B>,
) -> Result<Option<Entry>, String> {
    let mode = if h.mode == b.mode {
        m.mode.clone()
    } else if m.mode == b.mode || m.mode == h.mode {
        h.mode.clone()
    } else {
        return Err(format!("{here} (mode)"));
    };
    let (Some(xb), Some(xh), Some(xm)) = (
        cx.blobs.get(&b.id),
        cx.blobs.get(&h.id),
        cx.blobs.get(&m.id),
    ) else {
        cx.need.blobs.extend(
            [b.id, h.id, m.id]
                .into_iter()
                .filter(|id| !cx.blobs.contains_key(id)),
        );
        return Ok(None);
    };
    let data = lines::merge(xb, xh, xm).map_err(|why| match why {
        lines::Refused::Conflict => here.to_string(),
        lines::Refused::NotText => format!("{here} (binary or large)"),
    })?;
    let blob = Object {
        kind: Kind::Blob,
        data,
    };
    let id = blob.id();
    cx.new.push(blob);
    Ok(Some(Entry {
        mode,
        name: m.name.clone(),
        id,
    }))
}

fn merge_dir<S: BuildHasher, B: BuildHasher>(
    base: Id,
    head: Id,
    main: Id,
    path: &str,
    cx: &mut Cx<'_, S, B>,
) -> Result<Id, String> {
    let have = cx.have;
    if head == base || head == main {
        return Ok(main);
    }
    if main == base {
        return Ok(head);
    }
    let known = |id: &Id| -> Option<&[Entry]> {
        if *id == EMPTY_TREE {
            return Some(&[]);
        }
        have.get(id).map(Vec::as_slice)
    };
    let (Some(in_base), Some(in_head), Some(in_main)) = (known(&base), known(&head), known(&main))
    else {
        cx.need.trees.extend(
            [base, head, main]
                .into_iter()
                .filter(|id| known(id).is_none()),
        );
        return Ok(main);
    };
    let find = |list: &[Entry], name: &[u8]| list.iter().find(|e| e.name == name).cloned();
    let mut names: Vec<&[u8]> = in_base
        .iter()
        .chain(in_head)
        .chain(in_main)
        .map(|e| e.name.as_slice())
        .collect();
    names.sort_unstable();
    names.dedup();
    let mut out = vec![];
    for name in names {
        let (eb, eh, em) = (
            find(in_base, name),
            find(in_head, name),
            find(in_main, name),
        );
        let here = format!("{path}{}", String::from_utf8_lossy(name));
        let same = |x: &Option<Entry>, y: &Option<Entry>| match (x, y) {
            (Some(x), Some(y)) => x.mode == y.mode && x.id == y.id,
            (None, None) => true,
            _ => false,
        };
        let pick = if same(&eh, &eb) || same(&eh, &em) {
            em
        } else if same(&em, &eb) {
            eh
        } else {
            match (&eb, &eh, &em) {
                (Some(xb), Some(xh), Some(xm)) if xb.is_dir() && xh.is_dir() && xm.is_dir() => {
                    let id = merge_dir(xb.id, xh.id, xm.id, &format!("{here}/"), cx)?;
                    Some(Entry { id, ..xm.clone() })
                }
                (Some(xb), Some(xh), Some(xm))
                    if regular(&xb.mode) && regular(&xh.mode) && regular(&xm.mode) =>
                {
                    match merge_file(xb, xh, xm, &here, cx)? {
                        Some(e) => Some(e),
                        // Its contents come next round; keep main's for now.
                        None => Some(xm.clone()),
                    }
                }
                // Both added the same new directory: merge it from empty, so
                // only a path they both added differently is a conflict.
                (None, Some(xh), Some(xm)) if xh.is_dir() && xm.is_dir() => {
                    let id = merge_dir(EMPTY_TREE, xh.id, xm.id, &format!("{here}/"), cx)?;
                    Some(Entry { id, ..xm.clone() })
                }
                _ => return Err(here),
            }
        };
        out.extend(pick);
    }
    let tree = write_tree(&out);
    let id = tree.id();
    if id != main && id != head {
        cx.new.push(tree);
    }
    Ok(id)
}

/// A short form of an ID for notes.
#[must_use]
pub fn short(id: &Id) -> String {
    hex(id)[..8].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::object_id;

    fn blob(s: &str) -> Id {
        object_id(Kind::Blob, s.as_bytes())
    }

    fn file(name: &str, s: &str) -> Entry {
        Entry {
            mode: "100644".into(),
            name: name.into(),
            id: blob(s),
        }
    }

    fn dir(name: &str, t: &Object) -> Entry {
        Entry {
            mode: DIR.into(),
            name: name.into(),
            id: t.id(),
        }
    }

    struct Store(HashMap<Id, Vec<Entry>>);

    static NONE: std::sync::LazyLock<HashMap<Id, Vec<u8>>> = std::sync::LazyLock::new(HashMap::new);

    /// File contents by blob ID, as a fetch would give them.
    fn contents(texts: &[&str]) -> HashMap<Id, Vec<u8>> {
        texts
            .iter()
            .map(|t| (blob(t), t.as_bytes().to_vec()))
            .collect()
    }

    impl Store {
        fn new() -> Self {
            Store(HashMap::new())
        }
        fn tree(&mut self, entries: &[Entry]) -> Object {
            let t = write_tree(entries);
            self.0.insert(t.id(), parse_tree(&t.data).unwrap());
            t
        }
    }

    #[test]
    fn trees_round_trip_in_git_order() {
        let sub = write_tree(&[file("x", "1")]);
        // "a.txt" sorts before "a/" ('.' < '/'), and "a/" before "a0".
        let entries = vec![file("a0", "3"), dir("a", &sub), file("a.txt", "2")];
        let t = write_tree(&entries);
        let back = parse_tree(&t.data).unwrap();
        let names: Vec<_> = back
            .iter()
            .map(|e| String::from_utf8_lossy(&e.name).into_owned())
            .collect();
        assert_eq!(names, ["a.txt", "a", "a0"]);
        assert!(parse_tree(b"100644 x\0short").is_none());
        assert_eq!(parse_tree(b"").unwrap(), vec![]);
    }

    /// The tree git writes for the same entries has the same ID. Skipped
    /// where git isn't installed.
    #[test]
    fn git_agrees_on_tree_ids() {
        use std::fmt::Write as _;
        use std::io::Write;
        use std::process::{Command, Stdio};
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("jimhillr-trees-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .current_dir(&tmp)
                .status()
                .unwrap()
                .success()
        );
        let sub = write_tree(&[file("x", "1")]);
        let t = write_tree(&[file("a0", "3"), dir("a", &sub), file("a.txt", "2")]);
        // mktree reads ls-tree lines; --missing allows objects it lacks.
        let mut lines = String::new();
        for e in parse_tree(&t.data).unwrap() {
            let kind = if e.is_dir() { "tree" } else { "blob" };
            let mode = if e.is_dir() {
                "040000"
            } else {
                e.mode.as_str()
            };
            let _ = writeln!(
                lines,
                "{mode} {kind} {}\t{}",
                hex(&e.id),
                String::from_utf8_lossy(&e.name)
            );
        }
        let mut child = Command::new("git")
            .args(["mktree", "--missing"])
            .current_dir(&tmp)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(lines.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), hex(&t.id()));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn takes_each_sides_change() {
        let mut s = Store::new();
        let base = s.tree(&[file("a", "1"), file("b", "1")]);
        let head = s.tree(&[file("a", "2"), file("b", "1")]);
        let main = s.tree(&[file("a", "1"), file("b", "2"), file("c", "new")]);
        let want = write_tree(&[file("a", "2"), file("b", "2"), file("c", "new")]);
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Done {
                root: want.id(),
                new: vec![want]
            }
        );
    }

    #[test]
    fn deletes_and_same_changes() {
        let mut s = Store::new();
        let base = s.tree(&[file("a", "1"), file("b", "1"), file("c", "1")]);
        // Head deletes a; both change c the same way.
        let head = s.tree(&[file("b", "1"), file("c", "2")]);
        // Main deletes b.
        let main = s.tree(&[file("a", "1"), file("c", "2")]);
        let want = write_tree(&[file("c", "2")]);
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Done {
                root: want.id(),
                new: vec![want]
            }
        );
    }

    #[test]
    fn same_file_on_both_sides_conflicts() {
        let mut s = Store::new();
        let sub_b = s.tree(&[file("f.rs", "1")]);
        let sub_h = s.tree(&[file("f.rs", "2")]);
        let sub_m = s.tree(&[file("f.rs", "3")]);
        let base = s.tree(&[dir("src", &sub_b)]);
        let head = s.tree(&[dir("src", &sub_h)]);
        let main = s.tree(&[dir("src", &sub_m)]);
        // Both changed one file: its three versions are fetched first.
        let mut want = vec![blob("1"), blob("2"), blob("3")];
        want.sort_unstable();
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Need {
                trees: vec![],
                blobs: want
            }
        );
        // Then the line merge decides: the one line changed both ways.
        assert_eq!(
            merge(
                base.id(),
                head.id(),
                main.id(),
                &s.0,
                &contents(&["1", "2", "3"])
            ),
            Merged::Conflict("src/f.rs".into())
        );
        // A file on one side, a directory on the other.
        let base = s.tree(&[file("x", "1")]);
        let head = s.tree(&[file("x", "2")]);
        let main = s.tree(&[dir("x", &sub_m)]);
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Conflict("x".into())
        );
        // A symlink both sides changed isn't merged by lines.
        let link = |t: &str| Entry {
            mode: "120000".into(),
            ..file("ln", t)
        };
        let base = s.tree(&[link("1")]);
        let head = s.tree(&[link("2")]);
        let main = s.tree(&[link("3")]);
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Conflict("ln".into())
        );
    }

    #[test]
    fn merges_lines_of_a_file_both_sides_changed() {
        let mut s = Store::new();
        let (b, h, m) = ("a\nb\nc\nd\n", "A\nb\nc\nd\n", "a\nb\nc\nD\n");
        let base = s.tree(&[file("f", b), file("g", "1")]);
        // Head also makes f executable; main also changes g.
        let head = s.tree(&[
            Entry {
                mode: "100755".into(),
                ..file("f", h)
            },
            file("g", "1"),
        ]);
        let main = s.tree(&[file("f", m), file("g", "2")]);
        let merged = Object {
            kind: Kind::Blob,
            data: b"A\nb\nc\nD\n".to_vec(),
        };
        let want = write_tree(&[
            Entry {
                mode: "100755".into(),
                ..file("f", "A\nb\nc\nD\n")
            },
            file("g", "2"),
        ]);
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &contents(&[b, h, m])),
            Merged::Done {
                root: want.id(),
                new: vec![merged, want]
            }
        );
    }

    #[test]
    fn merges_inside_directories_and_asks_for_what_it_lacks() {
        let mut s = Store::new();
        let untouched = s.tree(&[file("keep", "k")]);
        let sub_b = s.tree(&[file("a", "1"), file("b", "1")]);
        let sub_h = write_tree(&[file("a", "2"), file("b", "1")]);
        let sub_m = write_tree(&[file("a", "1"), file("b", "2")]);
        let base = s.tree(&[dir("src", &sub_b), dir("docs", &untouched)]);
        let head = s.tree(&[dir("src", &sub_h), dir("docs", &untouched)]);
        let main = s.tree(&[
            dir("src", &sub_m),
            dir("docs", &untouched),
            file("new", "n"),
        ]);
        // The changed subtrees aren't fetched yet: it asks for exactly those.
        let mut want_need = vec![sub_h.id(), sub_m.id()];
        want_need.sort_unstable();
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Need {
                trees: want_need,
                blobs: vec![]
            }
        );
        s.0.insert(sub_h.id(), parse_tree(&sub_h.data).unwrap());
        s.0.insert(sub_m.id(), parse_tree(&sub_m.data).unwrap());
        let Merged::Done { root, new } = merge(base.id(), head.id(), main.id(), &s.0, &NONE) else {
            panic!("done")
        };
        let merged_src = write_tree(&[file("a", "2"), file("b", "2")]);
        let want = write_tree(&[
            dir("src", &merged_src),
            dir("docs", &untouched),
            file("new", "n"),
        ]);
        assert_eq!(root, want.id());
        assert_eq!(new, vec![merged_src, want]);
    }

    /// #1210 and #1151, 2026-12-05: main had just added the same folder.
    #[test]
    fn a_folder_both_sides_added_merges_from_empty() {
        let mut s = Store::new();
        let base = s.tree(&[file("a", "1")]);
        let in_head = write_tree(&[file("0002.md", "h"), file("same.md", "s")]);
        let in_main = write_tree(&[file("0001.md", "m"), file("same.md", "s")]);
        let head = s.tree(&[file("a", "1"), dir("decisions", &in_head)]);
        let main = s.tree(&[file("a", "1"), dir("decisions", &in_main)]);
        // It asks for the two folders, never for the empty tree.
        let mut want_need = vec![in_head.id(), in_main.id()];
        want_need.sort_unstable();
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Need {
                trees: want_need,
                blobs: vec![]
            }
        );
        s.0.insert(in_head.id(), parse_tree(&in_head.data).unwrap());
        s.0.insert(in_main.id(), parse_tree(&in_main.data).unwrap());
        let both = write_tree(&[
            file("0001.md", "m"),
            file("0002.md", "h"),
            file("same.md", "s"),
        ]);
        let want = write_tree(&[file("a", "1"), dir("decisions", &both)]);
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Done {
                root: want.id(),
                new: vec![both, want]
            }
        );
        // The same new path with different contents is still a conflict.
        let other = s.tree(&[file("0001.md", "not m")]);
        let head = s.tree(&[file("a", "1"), dir("decisions", &other)]);
        assert_eq!(
            merge(base.id(), head.id(), main.id(), &s.0, &NONE),
            Merged::Conflict("decisions/0001.md".into())
        );
    }

    #[test]
    fn the_empty_tree_has_gits_id() {
        assert_eq!(write_tree(&[]).id(), EMPTY_TREE);
    }

    #[test]
    fn one_sided_changes_need_no_fetch_or_new_trees() {
        let s = Store::new();
        let (b, h) = (blob("b"), blob("h"));
        assert_eq!(
            merge(b, h, b, &s.0, &NONE),
            Merged::Done {
                root: h,
                new: vec![]
            }
        );
        assert_eq!(
            merge(b, b, h, &s.0, &NONE),
            Merged::Done {
                root: h,
                new: vec![]
            }
        );
        assert_eq!(
            merge(b, h, h, &s.0, &NONE),
            Merged::Done {
                root: h,
                new: vec![]
            }
        );
    }

    #[test]
    fn short_ids() {
        assert_eq!(short(&blob("")), "e69de29b");
    }
}

/// Against `git merge-tree --write-tree` on a real repository: the same
/// merged root when the sides touch different files, and a conflict when
/// they touch the same one. Skipped where git is missing or too old.
#[cfg(test)]
mod against_git {
    use super::*;
    use crate::wire::parse_id;
    use std::path::Path;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) -> (bool, String) {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_AUTHOR_DATE", "1764464400 +0000")
            .env("GIT_COMMITTER_DATE", "1764464400 +0000")
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).trim().to_string(),
        )
    }

    fn write(dir: &Path, path: &str, text: &str) {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn commit(dir: &Path, msg: &str) -> String {
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-q", "-m", msg]);
        git(dir, &["rev-parse", "HEAD^{tree}"]).1
    }

    /// Every tree in the repository, as `merge` takes them.
    fn all_trees(dir: &Path) -> (HashMap<Id, Vec<Entry>>, HashMap<Id, Vec<u8>>) {
        let (_, list) = git(
            dir,
            &[
                "cat-file",
                "--batch-all-objects",
                "--batch-check=%(objectname) %(objecttype)",
            ],
        );
        let mut have = HashMap::new();
        let mut blobs = HashMap::new();
        for line in list.lines() {
            let (id, kind) = line.split_once(' ').unwrap();
            if kind == "tree" || kind == "blob" {
                let raw = Command::new("git")
                    .args(["cat-file", kind, id])
                    .current_dir(dir)
                    .output()
                    .unwrap()
                    .stdout;
                if kind == "tree" {
                    have.insert(parse_id(id).unwrap(), parse_tree(&raw).unwrap());
                } else {
                    blobs.insert(parse_id(id).unwrap(), raw);
                }
            }
        }
        (have, blobs)
    }

    #[test]
    fn matches_git_merge_tree() {
        let Ok(v) = Command::new("git").arg("merge-tree").arg("-h").output() else {
            return;
        };
        if !String::from_utf8_lossy(&v.stdout).contains("write-tree")
            && !String::from_utf8_lossy(&v.stderr).contains("write-tree")
        {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("jimhillr-merge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        git(&tmp, &["init", "-q", "-b", "main"]);
        git(&tmp, &["config", "user.name", "Claude"]);
        git(&tmp, &["config", "user.email", "noreply@anthropic.com"]);
        write(&tmp, "forge/merger/src/a.rs", "a\n");
        write(&tmp, "forge/merger/src/b.rs", "b\n");
        write(&tmp, "docs/readme.md", "r\n");
        write(&tmp, "cookbook/x.md", "x\n");
        let base = commit(&tmp, "base");
        git(&tmp, &["checkout", "-q", "-b", "topic"]);
        write(&tmp, "forge/merger/src/a.rs", "a2\n");
        write(&tmp, "forge/merger/src/new.rs", "n\n");
        std::fs::remove_file(tmp.join("cookbook/x.md")).unwrap();
        let head = commit(&tmp, "topic");
        git(&tmp, &["checkout", "-q", "main"]);
        write(&tmp, "forge/merger/src/b.rs", "b2\n");
        write(&tmp, "docs/more/deep.md", "d\n");
        let main = commit(&tmp, "main moved");
        let (ok, want) = git(&tmp, &["merge-tree", "--write-tree", "main", "topic"]);
        assert!(ok, "git merge-tree");
        let (have, blobs) = all_trees(&tmp);
        let id = |s: &str| parse_id(s).unwrap();
        match merge(id(&base), id(&head), id(&main), &have, &blobs) {
            Merged::Done { root, .. } => assert_eq!(hex(&root), want.lines().next().unwrap()),
            other => panic!("{other:?}"),
        }
        // Both sides change b.rs: git conflicts, and so do we.
        git(&tmp, &["checkout", "-q", "topic"]);
        write(&tmp, "forge/merger/src/b.rs", "b3\n");
        let head2 = commit(&tmp, "topic touches b");
        let (ok, _) = git(&tmp, &["merge-tree", "--write-tree", "main", "topic"]);
        assert!(!ok, "git sees the conflict");
        let (have, blobs) = all_trees(&tmp);
        assert_eq!(
            merge(id(&base), id(&head2), id(&main), &have, &blobs),
            Merged::Conflict("forge/merger/src/b.rs".into())
        );
        // Both sides change different lines of one file: git merges it
        // cleanly, and so do we, to the same tree.
        git(&tmp, &["checkout", "-q", "main"]);
        write(&tmp, "docs/list.md", "one\ntwo\nthree\nfour\nfive\n");
        let base3 = commit(&tmp, "list");
        git(&tmp, &["checkout", "-q", "-b", "topic3"]);
        write(&tmp, "docs/list.md", "ONE\ntwo\nthree\nfour\nfive\n");
        let head3 = commit(&tmp, "topic3");
        git(&tmp, &["checkout", "-q", "main"]);
        write(&tmp, "docs/list.md", "one\ntwo\nthree\nfour\nfive\nsix\n");
        let main3 = commit(&tmp, "main adds");
        let (ok, want) = git(&tmp, &["merge-tree", "--write-tree", "main", "topic3"]);
        assert!(ok, "git merges the lines");
        let (have, blobs) = all_trees(&tmp);
        match merge(id(&base3), id(&head3), id(&main3), &have, &blobs) {
            Merged::Done { root, .. } => assert_eq!(hex(&root), want.lines().next().unwrap()),
            other => panic!("{other:?}"),
        }
        // Both sides add the same new folder, and a folder inside it, with
        // different files.
        git(&tmp, &["checkout", "-q", "-b", "topic4"]);
        write(&tmp, "genai/docs/decisions/0002.md", "two\n");
        let head4 = commit(&tmp, "topic4");
        git(&tmp, &["checkout", "-q", "main"]);
        write(&tmp, "genai/docs/decisions/0001.md", "one\n");
        write(&tmp, "genai/README.md", "genai\n");
        let main4 = commit(&tmp, "main adds genai");
        let (ok, want) = git(&tmp, &["merge-tree", "--write-tree", "main", "topic4"]);
        assert!(ok, "git merges the folders");
        let (have, blobs) = all_trees(&tmp);
        match merge(id(&main3), id(&head4), id(&main4), &have, &blobs) {
            Merged::Done { root, .. } => assert_eq!(hex(&root), want.lines().next().unwrap()),
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
