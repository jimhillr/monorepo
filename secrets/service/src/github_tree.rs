//! One tree call per pushed commit (Jim, 2026-12-21: "You definitely can
//! batch things"). GitHub's "create a tree" takes `base_tree` and entries
//! with full paths (`a/b/c.rs`), builds every folder in between, takes a
//! text file's `content` inline, and deletes a path whose `sha` is null. So
//! a commit's whole change is one call on top of its parent's tree: the
//! entries are the paths that differ from the parent.
//!
//! What a commit changed is read from the pack: a folder changed when its
//! new tree is in the push (git sends only what the forge lacks). The
//! parent's folders come from the pack when they are in it, else from one
//! batched GraphQL query ([`listing_query`]). Pure, so `cargo test` checks
//! the entries against real git, applying them the way GitHub's API does.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::{Value, json};

use crate::github_push::{api_mode, inline_text, parse_tree};
use crate::pack::{Id, Kind, Object, hex, parse_id};

/// Most file bytes one tree call carries inline; past it, files get their
/// own blob call.
pub const MAX_INLINE_PER_CALL: usize = 4 * 1024 * 1024;

/// One entry of a folder: `(mode, id)` by name. Modes are git's
/// (`100644`, `40000`, ...).
pub type Listing = BTreeMap<Vec<u8>, (String, Id)>;

/// What is known of a parent folder: its listing, or that it isn't there.
pub type Known = HashMap<String, Option<Listing>>;

fn listing_of(data: &[u8]) -> Option<Listing> {
    Some(
        parse_tree(data)?
            .into_iter()
            .map(|e| (e.name, (e.mode, e.id)))
            .collect(),
    )
}

fn join(dir: &str, name: &[u8]) -> Result<String, String> {
    let name = std::str::from_utf8(name).map_err(|_| "a file name isn't UTF-8")?;
    Ok(if dir.is_empty() {
        name.to_string()
    } else {
        format!("{dir}/{name}")
    })
}

/// The folders of tree `root` that the push changed (their new tree is in
/// `by_id`), as paths, root first (`""`).
pub fn changed_dirs(root: &Id, by_id: &HashMap<Id, &Object>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut stack = vec![(String::new(), *root)];
    while let Some((path, id)) = stack.pop() {
        let Some(o) = by_id.get(&id).filter(|o| o.kind == Kind::Tree) else {
            continue;
        };
        for e in parse_tree(&o.data).ok_or("a pushed tree can't be read")? {
            if e.mode == "40000" && by_id.contains_key(&e.id) {
                stack.push((join(&path, &e.name)?, e.id));
            }
        }
        out.push(path);
    }
    Ok(out)
}

/// The listing of `path` in the tree `root`, from the pack alone:
/// `Some(Some(_))` found, `Some(None)` not there, `None` not in the pack.
pub fn local_listing(
    root: &Id,
    path: &str,
    by_id: &HashMap<Id, &Object>,
) -> Option<Option<Listing>> {
    let mut id = *root;
    let parts = path.split('/').filter(|p| !p.is_empty());
    for part in parts {
        let o = by_id.get(&id).filter(|o| o.kind == Kind::Tree)?;
        let listing = listing_of(&o.data)?;
        match listing.get(part.as_bytes()) {
            Some((mode, next)) if mode == "40000" => id = *next,
            _ => return Some(None),
        }
    }
    let o = by_id.get(&id).filter(|o| o.kind == Kind::Tree)?;
    Some(Some(listing_of(&o.data)?))
}

/// One GraphQL query that lists `paths` of commit `parent` on GitHub, each
/// under alias `d<i>`; `d0` should be the root (`""`), whose `oid` is the
/// parent's tree.
pub fn listing_query(owner: &str, repo: &str, parent: &str, paths: &[String]) -> String {
    let mut q = format!("query {{ repository(owner: {owner:?}, name: {repo:?}) {{");
    for (i, p) in paths.iter().enumerate() {
        let expr = format!("{parent}:{p}");
        q.push_str(&format!(
            " d{i}: object(expression: {expr:?}) {{ ... on Tree {{ oid entries {{ name mode oid }} }} }}"
        ));
    }
    q.push_str(" } }");
    q
}

/// Reads [`listing_query`]'s answer into `known`, and gives the root's oid
/// when `d0` was the root.
pub fn read_listings(v: &Value, paths: &[String], known: &mut Known) -> Result<Option<Id>, String> {
    let repo = &v["data"]["repository"];
    if repo.is_null() {
        return Err(format!(
            "GitHub's GraphQL answer has no repository: {}",
            v["errors"]
        ));
    }
    let mut root = None;
    for (i, p) in paths.iter().enumerate() {
        let t = &repo[format!("d{i}")];
        if t.is_null() || t["entries"].is_null() {
            known.insert(p.clone(), None);
            continue;
        }
        let mut l = Listing::new();
        for e in t["entries"].as_array().ok_or("a listing has no entries")? {
            let name = e["name"].as_str().ok_or("an entry has no name")?;
            let mode = e["mode"].as_u64().ok_or("an entry has no mode")?;
            let id = e["oid"]
                .as_str()
                .and_then(parse_id)
                .ok_or("an entry has a bad oid")?;
            l.insert(name.as_bytes().to_vec(), (format!("{mode:o}"), id));
        }
        if p.is_empty() {
            root = t["oid"].as_str().and_then(parse_id);
        }
        known.insert(p.clone(), Some(l));
    }
    Ok(root)
}

/// One GraphQL query for several refs, each under alias `r<i>`.
pub fn refs_query(owner: &str, repo: &str, names: &[String]) -> String {
    let mut q = format!("query {{ repository(owner: {owner:?}, name: {repo:?}) {{");
    for (i, n) in names.iter().enumerate() {
        q.push_str(&format!(
            " r{i}: ref(qualifiedName: {n:?}) {{ target {{ oid }} }}"
        ));
    }
    q.push_str(" } }");
    q
}

/// [`refs_query`]'s answer as `(name, sha)` for the refs that exist.
pub fn read_refs(v: &Value, names: &[String]) -> Result<Vec<(String, String)>, String> {
    let repo = &v["data"]["repository"];
    if repo.is_null() {
        return Err(format!(
            "GitHub's GraphQL answer has no repository: {}",
            v["errors"]
        ));
    }
    Ok(names
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            repo[format!("r{i}")]["target"]["oid"]
                .as_str()
                .map(|sha| (n.clone(), sha.to_string()))
        })
        .collect())
}

/// One commit's tree call.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeCall {
    /// The tree it must make.
    pub sha: String,
    /// The body: `base_tree` and the changed paths.
    pub body: Value,
    /// Files that can't ride inline (binary or too big), to make first.
    pub blobs: Vec<Id>,
}

/// The tree call that turns the parent's tree `base` into the commit's
/// tree `root`, given every changed folder's parent listing in `known`
/// (paths [`changed_dirs`] names; a folder missing from `known` counts as
/// new). Files in `made` already exist on GitHub, so they go by `sha`.
pub fn tree_call(
    root: &Id,
    base: &Id,
    by_id: &HashMap<Id, &Object>,
    known: &Known,
    made: &HashSet<Id>,
) -> Result<TreeCall, String> {
    let mut entries = Vec::new();
    let mut blobs = Vec::new();
    let mut inline_bytes = 0usize;
    let mut stack = vec![(String::new(), *root)];
    while let Some((dir, id)) = stack.pop() {
        let o = by_id
            .get(&id)
            .filter(|o| o.kind == Kind::Tree)
            .ok_or("a changed folder isn't in the push")?;
        let new = listing_of(&o.data).ok_or("a pushed tree can't be read")?;
        let old = known.get(&dir).cloned().flatten().unwrap_or_default();
        for (name, (mode, id)) in &new {
            let path = join(&dir, name)?;
            if old.get(name) == Some(&(mode.clone(), *id)) {
                continue;
            }
            let pushed_dir = mode == "40000" && by_id.contains_key(id);
            if pushed_dir && old.get(name).is_none_or(|(m, _)| m == "40000") {
                stack.push((path, *id));
                continue;
            }
            if pushed_dir {
                return Err(format!(
                    "{path} turned from a file into a folder, which one tree call can't write"
                ));
            }
            let (api, kind) = api_mode(mode)?;
            let text = by_id
                .get(id)
                .filter(|_| kind == "blob" && !made.contains(id))
                .and_then(|o| inline_text(o))
                .filter(|t| inline_bytes + t.len() <= MAX_INLINE_PER_CALL);
            match text {
                Some(t) => {
                    inline_bytes += t.len();
                    entries.push(json!({ "path": path, "mode": api, "type": kind, "content": t }));
                }
                None => {
                    if kind == "blob" && by_id.contains_key(id) && !made.contains(id) {
                        blobs.push(*id);
                    }
                    entries
                        .push(json!({ "path": path, "mode": api, "type": kind, "sha": hex(id) }));
                }
            }
        }
        for (name, (mode, _)) in &old {
            if !new.contains_key(name) {
                let (api, kind) = api_mode(mode)?;
                entries.push(
                    json!({ "path": join(&dir, name)?, "mode": api, "type": kind, "sha": null }),
                );
            }
        }
    }
    blobs.sort_unstable();
    blobs.dedup();
    Ok(TreeCall {
        sha: hex(root),
        body: json!({ "base_tree": hex(base), "tree": entries }),
        blobs,
    })
}

/// Files of the call made inline: they exist once the call succeeds.
pub fn inlined(call: &TreeCall) -> Vec<Id> {
    call.body["tree"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["content"].as_str())
        .map(|t| crate::pack::object_id(Kind::Blob, t.as_bytes()))
        .collect()
}

/// A pushed commit, with what its calls need.
#[derive(Debug, Clone, PartialEq)]
pub struct PushCommit {
    pub id: Id,
    pub tree: Id,
    /// The first parent, whose tree the tree call builds on.
    pub parent: Option<Id>,
    /// The "create a commit" body.
    pub body: Value,
}

/// The pushed commits, parents first.
pub fn commits_in_order(objects: &[Object]) -> Result<Vec<PushCommit>, String> {
    let mut all: HashMap<Id, PushCommit> = HashMap::new();
    let mut parents_of: HashMap<Id, Vec<Id>> = HashMap::new();
    for o in objects.iter().filter(|o| o.kind == Kind::Commit) {
        let (tree, parents, body) = crate::github_push::commit_body(&o.data)?;
        let ps: Vec<Id> = parents.iter().filter_map(|p| parse_id(p)).collect();
        let c = PushCommit {
            id: o.id(),
            tree: parse_id(&tree).ok_or("a commit's tree can't be read")?,
            parent: ps.first().copied(),
            body,
        };
        parents_of.insert(c.id, ps);
        all.insert(c.id, c);
    }
    let mut out = Vec::new();
    let mut done: HashSet<Id> = HashSet::new();
    for o in objects.iter().filter(|o| o.kind == Kind::Commit) {
        let mut stack = vec![(o.id(), false)];
        while let Some((id, expanded)) = stack.pop() {
            if done.contains(&id) || !all.contains_key(&id) {
                continue;
            }
            if expanded {
                done.insert(id);
                if let Some(c) = all.get(&id) {
                    out.push(c.clone());
                }
                continue;
            }
            stack.push((id, true));
            for p in parents_of.get(&id).into_iter().flatten() {
                stack.push((*p, false));
            }
        }
    }
    Ok(out)
}

/// The most content calls a push makes: per commit one commit and, when
/// its tree is new, one tree call, plus every pushed file that can't ride
/// inline. (Files that can ride inline but don't fit one call's cap are
/// rare; the glue spends again for them.)
pub fn estimate(commits: &[PushCommit], objects: &[Object], by_id: &HashMap<Id, &Object>) -> usize {
    let trees = commits
        .iter()
        .filter(|c| by_id.contains_key(&c.tree))
        .count();
    let binary = objects
        .iter()
        .filter(|o| o.kind == Kind::Blob && inline_text(o).is_none())
        .count();
    commits.len() + trees + binary
}

/// The pushed trees under `root` and the pushed files they name: what the
/// one-object-a-call plan ([`crate::github_push::plan`]) needs when one tree
/// call can't make the commit's tree.
pub fn tree_objects(root: &Id, by_id: &HashMap<Id, &Object>) -> Vec<Object> {
    let mut out = Vec::new();
    let mut seen: HashSet<Id> = HashSet::new();
    let mut stack = vec![*root];
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        let Some(o) = by_id.get(&id) else {
            continue;
        };
        out.push((*o).clone());
        if o.kind == Kind::Tree {
            for e in parse_tree(&o.data).unwrap_or_default() {
                if e.mode != "160000" {
                    stack.push(e.id);
                }
            }
        }
    }
    out
}

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests check entries against real git, in a temp repo"
)]
mod tests {
    use super::*;
    use crate::pack::{Unpacked, unpack};
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn tmp() -> Dir {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let p = std::env::temp_dir().join(format!(
            "relay-tree-test-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap_or_default();
        Dir(p)
    }

    fn git_in(dir: &Path, args: &[&str], input: Option<&[u8]>) -> String {
        let mut child = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_AUTHOR_NAME", "T")
            .env("GIT_AUTHOR_EMAIL", "t@example.com")
            .env("GIT_COMMITTER_NAME", "T")
            .env("GIT_COMMITTER_EMAIL", "t@example.com")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input.unwrap_or_default());
        }
        let out = child.wait_with_output().unwrap_or_else(|e| panic!("{e}"));
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn write(dir: &Path, path: &str, data: &[u8]) {
        let p = dir.join(path);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).unwrap_or_default();
        }
        std::fs::write(p, data).unwrap_or_default();
    }

    fn commit(dir: &Path, msg: &str) -> String {
        git_in(dir, &["add", "-A"], None);
        git_in(dir, &["commit", "-q", "--allow-empty", "-m", msg], None);
        git_in(dir, &["rev-parse", "HEAD"], None)
    }

    /// What GitHub's "create a tree" does with `base_tree` and `entries`,
    /// done with git: start from the base, apply each path, write trees.
    fn apply(dir: &Path, base: &str, entries: &Value) -> String {
        #[derive(Default)]
        struct Node {
            files: BTreeMap<String, (String, String)>,
            dirs: BTreeMap<String, Node>,
        }
        fn load(dir: &Path, tree: &str) -> Node {
            let mut n = Node::default();
            let out = git_in(dir, &["ls-tree", tree], None);
            for line in out.lines() {
                let (meta, name) = line.split_once('\t').unwrap_or_default();
                let f: Vec<&str> = meta.split(' ').collect();
                if f[1] == "tree" {
                    n.dirs.insert(name.to_string(), load(dir, f[2]));
                } else {
                    n.files
                        .insert(name.to_string(), (f[0].to_string(), f[2].to_string()));
                }
            }
            n
        }
        fn store(dir: &Path, n: &Node) -> String {
            let mut lines = String::new();
            for (name, (mode, sha)) in &n.files {
                let kind = if mode == "160000" { "commit" } else { "blob" };
                lines.push_str(&format!("{mode} {kind} {sha}\t{name}\n"));
            }
            for (name, d) in &n.dirs {
                let sha = store(dir, d);
                lines.push_str(&format!("040000 tree {sha}\t{name}\n"));
            }
            git_in(dir, &["mktree"], Some(lines.as_bytes()))
        }
        let mut root = load(dir, base);
        for e in entries.as_array().into_iter().flatten() {
            let path = e["path"].as_str().unwrap_or_default();
            let parts: Vec<&str> = path.split('/').collect();
            let (last, dirs) = parts.split_last().unwrap_or((&"", &[]));
            let mut n = &mut root;
            for d in dirs {
                n = n.dirs.entry((*d).to_string()).or_default();
            }
            let mode = e["mode"].as_str().unwrap_or_default().to_string();
            if e.get("sha").is_some_and(Value::is_null) {
                n.files.remove(*last);
                n.dirs.remove(*last);
                continue;
            }
            let sha = match e["content"].as_str() {
                Some(t) => git_in(dir, &["hash-object", "-w", "--stdin"], Some(t.as_bytes())),
                None => e["sha"].as_str().unwrap_or_default().to_string(),
            };
            if mode == "040000" {
                n.dirs.insert((*last).to_string(), load(dir, &sha));
            } else {
                n.dirs.remove(*last);
                n.files.insert((*last).to_string(), (mode, sha));
            }
        }
        store(dir, &root)
    }

    /// Pushes `head` over `main` as git would to a `no-thin` server, plans
    /// a tree call per commit, applies each the way GitHub does, and checks
    /// every commit's tree comes out the same. Gives the calls made.
    fn check_push(dir: &Path, main: &str, head: &str) -> usize {
        let mut child = Command::new("git")
            .args(["pack-objects", "--stdout", "--revs", "--delta-base-offset"])
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("{e}"));
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(format!("{head}\n^{main}\n").as_bytes());
        }
        let pack = child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("{e}"))
            .stdout;
        let Ok(Unpacked::Objects(objects)) = unpack(&pack, &HashMap::new()) else {
            panic!("a no-thin pack needs no bases");
        };
        let by_id: HashMap<Id, &Object> = objects.iter().map(|o| (o.id(), o)).collect();
        let revs = git_in(
            dir,
            &["rev-list", "--reverse", &format!("{main}..{head}")],
            None,
        );
        let mut made = HashSet::new();
        let mut calls = 0;
        for c in revs.lines() {
            let tree = git_in(dir, &["rev-parse", &format!("{c}^{{tree}}")], None);
            let parent = git_in(dir, &["rev-parse", &format!("{c}^1")], None);
            let base = git_in(dir, &["rev-parse", &format!("{parent}^{{tree}}")], None);
            let root = parse_id(&tree).unwrap_or_default();
            let base_id = parse_id(&base).unwrap_or_default();
            calls += 1; // the commit
            if !by_id.contains_key(&root) {
                continue;
            }
            // The parent's listings: from the pack, else as GitHub would
            // answer the GraphQL query (here, from git).
            let mut known = Known::new();
            for d in changed_dirs(&root, &by_id).unwrap_or_default() {
                let l = match local_listing(&base_id, &d, &by_id) {
                    Some(l) => l,
                    None => {
                        let spec = format!("{parent}:{d}");
                        let ok = Command::new("git")
                            .args(["cat-file", "-e", &spec])
                            .current_dir(dir)
                            .stderr(Stdio::null())
                            .status()
                            .is_ok_and(|s| s.success());
                        ok.then(|| {
                            let sha = git_in(dir, &["rev-parse", &spec], None);
                            let raw = Command::new("git")
                                .args(["cat-file", "tree", &sha])
                                .current_dir(dir)
                                .output()
                                .map(|o| o.stdout)
                                .unwrap_or_default();
                            listing_of(&raw)
                        })
                        .flatten()
                    }
                };
                known.insert(d, l);
            }
            let call =
                tree_call(&root, &base_id, &by_id, &known, &made).unwrap_or_else(|e| panic!("{e}"));
            calls += 1 + call.blobs.len();
            let got = apply(dir, &base, &call.body["tree"]);
            assert_eq!(got, tree, "commit {c}: {}", call.body);
            made.extend(inlined(&call));
            made.extend(call.blobs.iter().copied());
        }
        calls + 1 // the ref
    }

    fn base_repo() -> (Dir, String) {
        let d = tmp();
        git_in(&d.0, &["init", "-q", "-b", "main"], None);
        for i in 0..5 {
            write(
                &d.0,
                &format!("a/b/c/file{i}.rs"),
                format!("fn f{i}() {{}}\n").as_bytes(),
            );
            write(&d.0, &format!("docs/page{i}.md"), b"# page\n");
        }
        write(&d.0, "a/old/gone.txt", b"bye\n");
        write(&d.0, "top.txt", b"top\n");
        write(&d.0, "bin/logo.png", &[0x89, b'P', b'N', b'G', 0, 1, 2]);
        let main = commit(&d.0, "base");
        (d, main)
    }

    #[test]
    fn one_commit_edit_add_delete_in_one_call() {
        let (d, main) = base_repo();
        write(&d.0, "a/b/c/file1.rs", b"fn changed() {}\n");
        write(&d.0, "a/b/new/mod.rs", b"pub mod x;\n");
        write(&d.0, "docs/page9.md", b"# new\n");
        std::fs::remove_file(d.0.join("docs/page0.md")).unwrap_or_default();
        std::fs::remove_dir_all(d.0.join("a/old")).unwrap_or_default();
        let head = commit(&d.0, "change");
        // One tree call, one commit, one ref.
        assert_eq!(check_push(&d.0, &main, &head), 3);
    }

    #[test]
    fn several_commits_modes_binaries_and_renames() {
        let (d, main) = base_repo();
        write(&d.0, "a/b/c/file2.rs", b"fn two() {}\n");
        commit(&d.0, "one");
        std::fs::rename(d.0.join("docs/page1.md"), d.0.join("docs/moved.md")).unwrap_or_default();
        write(&d.0, "bin/new.png", &[0, 9, 9, 9]);
        commit(&d.0, "two");
        git_in(&d.0, &["update-index", "--chmod=+x", "top.txt"], None);
        git_in(&d.0, &["commit", "-q", "-m", "three"], None);
        write(&d.0, "a/b/c/file2.rs", b"fn f2() {}\n");
        let head = commit(&d.0, "four: back to main's file");
        // Four commits, four tree calls, one binary file, one ref.
        assert_eq!(check_push(&d.0, &main, &head), 10);
    }

    #[test]
    fn an_empty_commit_makes_no_tree() {
        let (d, main) = base_repo();
        let head = commit(&d.0, "empty");
        assert_eq!(check_push(&d.0, &main, &head), 2);
    }

    #[test]
    fn refs_come_back_in_one_query() {
        let names = vec![
            "refs/heads/claude/x".to_string(),
            "refs/heads/main".to_string(),
        ];
        let q = refs_query("o", "r", &names);
        assert!(
            q.contains(r#"r1: ref(qualifiedName: "refs/heads/main")"#),
            "{q}"
        );
        let v = json!({ "data": { "repository": {
            "r0": null, "r1": { "target": { "oid": "a".repeat(40) } } } } });
        assert_eq!(
            read_refs(&v, &names),
            Ok(vec![("refs/heads/main".to_string(), "a".repeat(40))])
        );
        assert!(read_refs(&json!({ "errors": [] }), &names).is_err());
    }

    #[test]
    fn the_query_names_each_folder() {
        let q = listing_query("o", "r", "abc", &[String::new(), "a/b".into()]);
        assert!(q.contains(r#"d0: object(expression: "abc:")"#), "{q}");
        assert!(q.contains(r#"d1: object(expression: "abc:a/b")"#), "{q}");
        let v = json!({ "data": { "repository": {
            "d0": { "oid": "1".repeat(40), "entries": [
                { "name": "a", "mode": 16384, "oid": "2".repeat(40) },
                { "name": "x.rs", "mode": 33188, "oid": "3".repeat(40) } ] },
            "d1": null } } });
        let mut known = Known::new();
        let root = read_listings(&v, &[String::new(), "a/b".into()], &mut known);
        assert_eq!(root, Ok(parse_id(&"1".repeat(40))));
        let l = known.get("").cloned().flatten().unwrap_or_default();
        assert_eq!(l.get(b"a".as_slice()).map(|e| e.0.as_str()), Some("40000"));
        assert_eq!(
            l.get(b"x.rs".as_slice()).map(|e| e.0.as_str()),
            Some("100644")
        );
        assert_eq!(known.get("a/b"), Some(&None));
    }
}
