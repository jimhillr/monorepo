use super::*;
use crate::trees::{DIR, parse_tree, write_tree};
use crate::wire::{Kind, object_id, parse_id};

type Trees = HashMap<Id, Vec<Entry>>;

/// Writes the tree of these files (path, contents) into `all`.
fn tree(all: &mut Trees, files: &[(&str, &str)]) -> Id {
    let mut entries: Vec<Entry> = vec![];
    let mut folders: Vec<&str> = vec![];
    for (path, text) in files {
        if let Some((folder, _)) = path.split_once('/') {
            if folders.contains(&folder) {
                continue;
            }
            folders.push(folder);
            let inside: Vec<(&str, &str)> = files
                .iter()
                .filter_map(|(p, t)| Some((p.strip_prefix(folder)?.strip_prefix('/')?, *t)))
                .collect();
            let id = tree(all, &inside);
            let (mode, name) = (DIR.into(), folder.into());
            entries.push(Entry { mode, name, id });
        } else {
            entries.push(Entry {
                mode: "100644".into(),
                name: (*path).into(),
                id: object_id(Kind::Blob, text.as_bytes()),
            });
        }
    }
    let object = write_tree(&entries);
    all.insert(object.id(), entries);
    object.id()
}

const OLD: &[(&str, &str)] = &[
    ("README.md", "1"),
    ("app/src/a.rs", "1"),
    ("app/src/b.rs", "1"),
    ("app/docs/x.md", "1"),
    ("gone/deep/y.rs", "1"),
    ("still/z.rs", "1"),
    ("swap", "a file"),
];
const NEW: &[(&str, &str)] = &[
    ("README.md", "1"),
    ("app/src/a.rs", "2"),
    ("app/src/b.rs", "1"),
    ("app/src/c.rs", "new"),
    ("app/docs/x.md", "1"),
    ("still/z.rs", "1"),
    ("swap/now-a-folder.md", "1"),
];
const CHANGED: [&str; 5] = [
    "app/src/a.rs",
    "app/src/c.rs",
    "gone/deep/y.rs",
    "swap",
    "swap/now-a-folder.md",
];

#[test]
fn names_what_was_added_changed_and_removed() {
    let mut all = Trees::new();
    let (old, new) = (tree(&mut all, OLD), tree(&mut all, NEW));
    let got = diff(old, new, &all);
    assert_eq!(got.need, Vec::<Id>::new());
    assert_eq!(got.paths, CHANGED);
    assert_eq!(diff(old, old, &Trees::new()), Diff::default());
    assert_eq!(diff(old, old, &all).told().unwrap(), Vec::<String>::new());
}

#[test]
fn reads_only_changed_folders_and_never_says_too_little() {
    let mut all = Trees::new();
    let (old, new) = (tree(&mut all, OLD), tree(&mut all, NEW));
    let mut have = Trees::new();
    let mut rounds = 0;
    loop {
        let got = diff(old, new, &have);
        for file in CHANGED {
            let named = |p: &String| {
                p == file || (p.is_empty() || p.ends_with('/')) && file.starts_with(p.as_str())
            };
            assert!(got.paths.iter().any(named), "{file} in {:?}", got.paths);
        }
        if got.need.is_empty() {
            break;
        }
        if rounds == 0 {
            assert_eq!(got.clone().told(), None, "the whole repository");
        }
        rounds += 1;
        have.extend(got.need.iter().map(|id| (*id, all[id].clone())));
    }
    assert_eq!(rounds, 3);
    // still/ and app/docs/ are the same on both sides.
    assert!(have.len() < all.len());
}

#[test]
fn a_mode_change_counts_and_an_odd_name_is_told_as_its_folder() {
    let blob = object_id(Kind::Blob, b"1");
    let file = |mode: &str, name: &[u8]| Entry {
        mode: mode.into(),
        name: name.into(),
        id: blob,
    };
    let mut all = Trees::new();
    let mut root = |entries: Vec<Entry>| {
        let inner = write_tree(&entries);
        let dir = Entry {
            mode: DIR.into(),
            name: b"bin".to_vec(),
            id: inner.id(),
        };
        let outer = write_tree(std::slice::from_ref(&dir));
        all.insert(inner.id(), entries);
        all.insert(outer.id(), vec![dir]);
        outer.id()
    };
    let old = root(vec![file("100644", b"run")]);
    let new = root(vec![file("100755", b"run")]);
    let odd = root(vec![file("100644", b"run"), file("100644", b"\xff me")]);
    assert_eq!(diff(old, new, &all).told().unwrap(), ["bin/run"]);
    assert_eq!(diff(old, odd, &all).told().unwrap(), ["bin/"]);
}

/// Against git itself, on this repository's newest commits. Skipped where
/// their history isn't there, as in CI's shallow checkout.
#[test]
fn agrees_with_git_on_real_landings() {
    use std::process::Command;
    let git = |args: &[&str]| -> Option<Vec<u8>> {
        let out = Command::new("git").args(args).output().ok()?;
        out.status.success().then_some(out.stdout)
    };
    let text = |args: &[&str]| git(args).and_then(|b| String::from_utf8(b).ok());
    for n in 0..5 {
        let (new, old) = (
            format!("HEAD~{n}^{{tree}}"),
            format!("HEAD~{}^{{tree}}", n + 1),
        );
        let (Some(new), Some(old)) = (text(&["rev-parse", &new]), text(&["rev-parse", &old]))
        else {
            return;
        };
        let (new, old) = (new.trim(), old.trim());
        let (a, b) = (parse_id(old).unwrap(), parse_id(new).unwrap());
        let mut have = Trees::new();
        let got = loop {
            let got = diff(a, b, &have);
            if got.need.is_empty() {
                break got;
            }
            for id in &got.need {
                let Some(raw) = git(&["cat-file", "tree", &crate::wire::hex(id)]) else {
                    return;
                };
                have.insert(*id, parse_tree(&raw).unwrap());
            }
        };
        let theirs = text(&[
            "diff-tree",
            "-r",
            "--no-renames",
            "--name-only",
            "-z",
            old,
            new,
        ]);
        let mut theirs: Vec<String> = theirs
            .unwrap()
            .split_terminator('\0')
            .map(str::to_string)
            .collect();
        theirs.sort_unstable();
        assert_eq!(got.paths, theirs);
    }
}
