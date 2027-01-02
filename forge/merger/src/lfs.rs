//! Git LFS objects before landing (forge decision 0021 point 7): before the
//! gate moves any main it checks that the LFS store holds the object behind
//! every LFS pointer a change adds or changes, and holds the change when
//! one is missing. The gate moves the pointers only, never the objects.
//!
//! Pure: [`crate::land_glue`] reads the landing's new trees and small files
//! and [`crate::lfs_glue`] asks the store (`forge/lfs_worker`) over a
//! service binding. A change with no pointer never asks the store, so the
//! store being away holds only changes that add big files.
//!
//! A held change keeps no place in the line. Every landing run asks the
//! store again for the objects it lacked (no forge is read for that), so it
//! lands within minutes of its objects arriving, with no new commit.

use crate::trees::parse_tree;
use crate::wire::{Id, Kind, Object};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Git LFS pointers are always smaller than this (its spec's limit).
pub const POINTER_MAX: u64 = 1024;
/// No pointer is shorter than this: the version line alone is 43 bytes and
/// the oid line 76.
pub const POINTER_MIN: u64 = 120;
/// The fetch filter that leaves out every file too big to be a pointer.
pub const SMALL_FILES: &str = "blob:limit=1024";
/// How many missing files a hold keeps in the coordinator's state. The
/// rest are found again when the change is next landed.
pub const KEPT: usize = 200;
/// How many missing files the note names.
const NAMED: usize = 20;
/// How many objects are asked for at once.
pub const ASK_AT_ONCE: usize = 50;
/// How many held changes one landing run asks about.
pub const RECHECKED: usize = 5;

/// A file whose content is in the LFS store: where the pointer is, and the
/// object it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    pub path: String,
    /// SHA-256 as 64 lowercase hex characters.
    pub oid: String,
    pub size: u64,
}

/// Why a change waits: objects the store lacks, or a store that couldn't be
/// asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hold {
    /// Files whose object is missing (or not yet asked for), at most
    /// [`KEPT`].
    pub files: Vec<File>,
    /// How many there are in all.
    pub total: usize,
    /// Why the store couldn't be asked. Then nothing is known to be
    /// missing: it is the gate's trouble, not the author's.
    #[serde(default)]
    pub unasked: Option<String>,
}

impl Hold {
    fn of(mut files: Vec<File>, unasked: Option<String>) -> Option<Self> {
        let total = files.len();
        files.truncate(KEPT);
        (total > 0).then_some(Self {
            files,
            total,
            unasked,
        })
    }

    /// The hold after asking again about the `asked` first files:
    /// `answers` says which the store has. `None` lets the change land,
    /// and the landing checks every pointer once more.
    #[must_use]
    pub fn asked_again(&self, asked: usize, answers: Result<Vec<bool>, String>) -> Option<Self> {
        let answers = match answers {
            Ok(a) => a,
            Err(why) => {
                return Some(Self {
                    unasked: Some(why),
                    ..self.clone()
                });
            }
        };
        let (first, rest) = self.files.split_at(asked.min(self.files.len()));
        let mut files = lacking(first, &answers);
        files.extend_from_slice(rest);
        let found = self.files.len() - files.len();
        (!files.is_empty()).then(|| Self {
            total: self.total - found,
            files,
            unasked: None,
        })
    }

    /// One line for the log and the page.
    #[must_use]
    pub fn why(&self) -> String {
        match &self.unasked {
            Some(why) => format!(
                "the LFS store couldn't be asked for the objects of {} file(s): {why}",
                self.total
            ),
            None => format!("the LFS store lacks the objects of {} file(s)", self.total),
        }
    }
}

/// The files whose answer isn't yes. A missing answer is a no.
fn lacking(files: &[File], answers: &[bool]) -> Vec<File> {
    files
        .iter()
        .enumerate()
        .filter(|(i, _)| !answers.get(*i).copied().unwrap_or(false))
        .map(|(_, f)| f.clone())
        .collect()
}

/// Whether a change that adds `files` may land, from the store's answers in
/// the same order: `None` when it holds every object.
#[must_use]
pub fn decide(files: &[File], answers: Result<Vec<bool>, String>) -> Option<Hold> {
    match answers {
        Ok(a) => Hold::of(lacking(files, &a), None),
        Err(why) => Hold::of(files.to_vec(), Some(why)),
    }
}

/// The object a Git LFS pointer names, as (oid, size); `None` when `blob`
/// isn't a pointer (<https://github.com/git-lfs/git-lfs/blob/main/docs/spec.md>).
/// The same rules as `chores big-files` (BIG-002).
#[must_use]
pub fn pointer(blob: &[u8]) -> Option<(String, u64)> {
    if blob.len() as u64 >= POINTER_MAX || !blob.ends_with(b"\n") {
        return None;
    }
    let mut lines = std::str::from_utf8(blob).ok()?.lines();
    if !matches!(
        lines.next()?,
        "version https://git-lfs.github.com/spec/v1" | "version https://hawser.github.com/spec/v1"
    ) {
        return None;
    }
    let (mut oid, mut size, mut last) = (None, None, "");
    for line in lines {
        let (key, value) = line.split_once(' ')?;
        if key <= last {
            return None;
        }
        match key {
            "oid" => {
                let hex = value.strip_prefix("sha256:")?;
                let ok =
                    hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
                oid = Some(ok.then(|| hex.to_string())?);
            }
            "size" => {
                let ok = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
                size = Some(ok.then(|| value.parse().ok())??);
            }
            _ => {}
        }
        last = key;
    }
    Some((oid?, size?))
}

/// The LFS files a landing with tree `root` adds or changes, sorted by path.
/// `new` holds the trees and small files main lacks (the forge leaves out
/// what main has), so a tree or file that isn't there is one main already
/// has, or a file too big to be a pointer.
#[must_use]
pub fn files(root: Id, new: &[&Object]) -> Vec<File> {
    let by_id: HashMap<Id, &Object> = new.iter().map(|o| (o.id(), *o)).collect();
    let mut out = vec![];
    let mut seen: HashSet<(Id, String)> = HashSet::new();
    let mut todo = vec![(root, String::new())];
    while let Some((id, dir)) = todo.pop() {
        if !seen.insert((id, dir.clone())) {
            continue;
        }
        let Some(tree) = by_id.get(&id).filter(|o| o.kind == Kind::Tree) else {
            continue;
        };
        for e in parse_tree(&tree.data).unwrap_or_default() {
            let path = format!("{dir}{}", String::from_utf8_lossy(&e.name));
            if e.is_dir() {
                todo.push((e.id, format!("{path}/")));
            } else if e.mode.starts_with("100")
                && let Some(o) = by_id.get(&e.id).filter(|o| o.kind == Kind::Blob)
                && let Some((oid, size)) = pointer(&o.data)
            {
                out.push(File { path, oid, size });
            }
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// Whether a file of `size` bytes could be a pointer, so it is worth
/// reading.
#[must_use]
pub fn pointer_sized(size: u64) -> bool {
    (POINTER_MIN..POINTER_MAX).contains(&size)
}

/// A path as it can stand in a comment's code span: no backtick or control
/// character ends the span or the line.
pub(crate) fn in_code(path: &str) -> String {
    path.chars()
        .map(|c| if c == '`' || c.is_control() { '?' } else { c })
        .collect()
}

/// What a held change's author is told, once per head.
#[must_use]
pub fn missing_note(hold: &Hold) -> String {
    use std::fmt::Write as _;
    let mut list = String::new();
    for f in hold.files.iter().take(NAMED) {
        let _ = writeln!(
            list,
            "- `{}` ({} bytes, `sha256:{}`)",
            in_code(&f.path),
            f.size,
            f.oid
        );
    }
    let more = hold.total.saturating_sub(hold.files.len().min(NAMED));
    if more > 0 {
        let _ = writeln!(list, "- and {more} more");
    }
    format!(
        "**This change can't land yet: the content of {} Git LFS file(s) isn't \
         in the LFS store.**\n\n\
         The branch has their pointers, but nobody could download the files. \
         Missing:\n\n{list}\n\
         Author: push the missing objects from the clone that has them, with \
         `git lfs push --object-id <remote> <oid>...` and `lfs.url` set to \
         our store (forge/lfs_worker/README.md). No new commit is needed: the \
         gate asks the store again every few minutes, this approval stands, \
         and the change lands once every object is there.\n\n\
         ---\n_Generated by the jimhillr-gate coordinator_",
        hold.total
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trees::{DIR, Entry, write_tree};

    const OID: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    fn pointer_text(oid: &str, size: u64) -> String {
        format!("version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize {size}\n")
    }

    fn blob(text: &str) -> Object {
        Object {
            kind: Kind::Blob,
            data: text.as_bytes().to_vec(),
        }
    }

    fn entry(mode: &str, name: &str, o: &Object) -> Entry {
        Entry {
            mode: mode.into(),
            name: name.into(),
            id: o.id(),
        }
    }

    fn file(path: &str) -> File {
        File {
            path: path.into(),
            oid: OID.into(),
            size: 5,
        }
    }

    #[test]
    fn reads_a_pointer_and_nothing_else() {
        let good = pointer_text(OID, 5);
        assert_eq!(pointer(good.as_bytes()), Some((OID.into(), 5)));
        assert!(pointer_sized(good.len() as u64));
        let ext = good.replace("oid ", "ext-0-foo sha256:ab\noid ");
        assert_eq!(pointer(ext.as_bytes()), Some((OID.into(), 5)));
        for bad in [
            good.trim_end().to_string(),
            good.replace("sha256:2", "sha256:X"),
            good.replace("size 5", "size -5"),
            good.replace("size 5", "size 99999999999999999999999"),
            good.replace("size 5\n", ""),
            good.replace("spec/v1", "spec/v9"),
            format!("{good}{}", "z".repeat(1024)),
            "fn main() {}\n".into(),
            String::new(),
        ] {
            assert_eq!(pointer(bad.as_bytes()), None, "{bad:?}");
        }
    }

    #[test]
    fn finds_the_pointers_a_landing_adds_by_path() {
        let p1 = blob(&pointer_text(OID, 5));
        let p2 = blob(&pointer_text(&OID.replace('2', "3"), 9));
        let on_main = blob(&pointer_text(&OID.replace('2', "4"), 7));
        let code = blob("fn main() {}\n");
        let big = blob("too big to be sent");
        let old_dir = write_tree(&[entry("100644", "old.pdf", &on_main)]);
        let books = write_tree(&[
            entry("100644", "one.pdf", &p1),
            entry("100755", "two.pdf", &p2),
            // A symlink's blob is its target, never a pointer.
            entry("120000", "link", &p1),
            entry("100644", "big.csv", &big),
        ]);
        let root = write_tree(&[
            entry(DIR, "books", &books),
            entry(DIR, "old", &old_dir),
            entry("100644", "kept.pdf", &on_main),
            entry("100644", "main.rs", &code),
        ]);
        // What main has (`old/`, `kept.pdf`) and the big file aren't sent;
        // a file only an earlier commit of the branch had is in no tree.
        let gone = blob(&pointer_text(&OID.replace('2', "5"), 1));
        let new = [&root, &books, &p1, &p2, &code, &gone];
        let got = files(root.id(), &new);
        let paths: Vec<&str> = got.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["books/one.pdf", "books/two.pdf"]);
        assert_eq!((got[0].oid.as_str(), got[0].size), (OID, 5));
        assert_eq!(files(old_dir.id(), &new), []);
    }

    #[test]
    fn holds_only_what_the_store_lacks() {
        let fs = [file("a.pdf"), file("b.pdf")];
        assert_eq!(decide(&[], Err("no binding".into())), None);
        assert_eq!(decide(&fs, Ok(vec![true, true])), None);
        let h = decide(&fs, Ok(vec![true, false])).unwrap();
        assert_eq!((h.files.as_slice(), h.total), (&fs[1..], 1));
        assert_eq!(h.unasked, None);
        // A short answer is a no, never a yes.
        assert_eq!(decide(&fs, Ok(vec![true])).unwrap().files, fs[1..]);
        let h = decide(&fs, Err("no binding".into())).unwrap();
        assert_eq!((h.total, h.unasked.as_deref()), (2, Some("no binding")));
        assert!(h.why().contains("couldn't be asked"));
    }

    #[test]
    fn asking_again_narrows_the_hold_until_nothing_is_missing() {
        let many: Vec<File> = (0..KEPT + 3).map(|i| file(&format!("{i}.png"))).collect();
        let h = decide(&many, Ok(vec![])).unwrap();
        assert_eq!((h.files.len(), h.total), (KEPT, KEPT + 3));
        // One of the first two arrived.
        let h = h.asked_again(2, Ok(vec![true, false])).unwrap();
        assert_eq!((h.files.len(), h.total), (KEPT - 1, KEPT + 2));
        assert_eq!(h.files[0].path, "1.png");
        // The store went away, then came back with everything.
        let away = h.asked_again(2, Err("down".into())).unwrap();
        assert_eq!(away.files, h.files);
        assert_eq!(away.unasked.as_deref(), Some("down"));
        let n = away.files.len();
        assert_eq!(away.asked_again(n, Ok(vec![true; n])), None);
    }

    #[test]
    fn the_note_names_the_files_and_what_to_do() {
        let h = decide(&[file("psy_ents/book `one`\n@x.pdf")], Ok(vec![false])).unwrap();
        let n = missing_note(&h);
        assert!(n.contains("1 Git LFS file(s) isn't"));
        assert!(n.contains(&format!(
            "- `psy_ents/book ?one??@x.pdf` (5 bytes, `sha256:{OID}`)\n"
        )));
        assert!(n.contains("Author: push the missing objects"));
        assert!(n.contains("No new commit is needed"));
        assert!(!n.contains("more\n"));
        let many: Vec<File> = (0..KEPT + 3).map(|i| file(&format!("{i}.png"))).collect();
        let n = missing_note(&decide(&many, Ok(vec![])).unwrap());
        assert_eq!(n.matches("sha256:").count(), NAMED);
        assert!(n.contains(&format!("- and {} more\n", KEPT + 3 - NAMED)));
    }
}

/// The read a landing makes, against real git: the fetch request the gate
/// sends GitLab, answered by `git upload-pack`, finds the pointers a branch
/// adds. Skipped where git isn't installed.
#[cfg(test)]
mod against_git {
    use super::*;
    use crate::fetch::{Ask, fetch_request, parse_fetch, unpack};
    use crate::wire::{hex, parse_id};
    use std::io::Write;
    use std::path::Path;
    use std::process::{Command, Stdio};

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(["-c", "user.name=Claude", "-c", "user.email=a@b"])
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn commit(dir: &Path) -> Id {
        git(dir, &["add", "-A"]);
        git(dir, &["commit", "-q", "--allow-empty", "-m", "x"]);
        parse_id(&git(dir, &["rev-parse", "HEAD"])).unwrap()
    }

    fn read(dir: &Path, head: Id, main: Id) -> Vec<Object> {
        let ask = Ask {
            wants: &[head],
            haves: &[main],
            filter: Some(SMALL_FILES),
            ..Ask::default()
        };
        let mut child = Command::new("git")
            .args(["-c", "uploadpack.allowFilter=true"])
            .args(["upload-pack", "--stateless-rpc", "."])
            .current_dir(dir)
            .env("GIT_PROTOCOL", "version=2")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let body = fetch_request(&ask, "test").unwrap();
        child.stdin.take().unwrap().write_all(&body).unwrap();
        let out = child.wait_with_output().unwrap();
        unpack(&parse_fetch(&out.stdout).unwrap()).unwrap()
    }

    #[test]
    fn a_fetch_of_small_files_finds_the_pointers_a_branch_adds() {
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let pointer = |n: u32| {
            format!("version https://git-lfs.github.com/spec/v1\noid sha256:{n:064x}\nsize {n}\n")
        };
        let tmp = std::env::temp_dir().join(format!("jimhillr-lfs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("books/art")).unwrap();
        git(&tmp, &["init", "-q", "-b", "main"]);
        let put = |path: &str, text: &str| std::fs::write(tmp.join(path), text).unwrap();
        put("books/old.bin", &pointer(1));
        put("books/changed.bin", &pointer(2));
        let main = commit(&tmp);
        // An earlier commit's pointer that the head no longer has.
        put("books/dropped.bin", &pointer(3));
        commit(&tmp);
        std::fs::remove_file(tmp.join("books/dropped.bin")).unwrap();
        put("books/changed.bin", &pointer(4));
        put("books/art/new.bin", &pointer(5));
        put("big.txt", &"big\n".repeat(5000));
        put("small.txt", "small\n");
        let head = commit(&tmp);
        let objects = read(&tmp, head, main);
        assert!(objects.iter().all(|o| o.data.len() < 5000), "no big file");
        let refs: Vec<&Object> = objects.iter().collect();
        let root = parse_id(&git(&tmp, &["rev-parse", "HEAD^{tree}"])).unwrap();
        let got: Vec<(String, u64)> = files(root, &refs)
            .into_iter()
            .map(|f| (f.path, f.size))
            .collect();
        assert_eq!(
            got,
            [
                ("books/art/new.bin".to_string(), 5),
                ("books/changed.bin".to_string(), 4)
            ]
        );
        // A change with nothing new to send (an empty commit).
        git(&tmp, &["checkout", "-q", &hex(&main)]);
        let same = commit(&tmp);
        assert_eq!(read(&tmp, same, main).len(), 1, "the commit alone");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
