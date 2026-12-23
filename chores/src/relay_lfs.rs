//! Sends the Git LFS objects a branch adds to our LFS store, through the
//! relay (forge decision 0021 point 4), before `chores creds push` pushes
//! the branch itself.
//!
//! Git LFS's own pre-push hook can't do this here: the relay's push URL is
//! not a named remote, so the hook takes every object in main's history as
//! new and refuses the push for each one this clone never downloaded
//! (`.lfsconfig` downloads none). So the branch's own objects are listed
//! from git and handed to `git lfs push --object-id`, and the hook is
//! skipped. A push that adds no LFS file makes no LFS call.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};

use crate::big_files::is_pointer;

/// A remote name that exists only for the one `git lfs push` call, which
/// insists on a named remote even with `lfs.url` set.
const REMOTE: &str = "jimhillr-lfs-relay";

/// Every forge's main as this clone last saw it.
const MAINS: &str = "--glob=refs/remotes/*/main";

/// The `lfs.url` for the LFS store, through secret management.
pub fn lfs_url(base: &str) -> String {
    format!("{}/lfs", base.trim_end_matches('/'))
}

/// An LFS object a pointer names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Object {
    pub oid: String,
    pub path: String,
}

/// Runs git with `input` on stdin and returns its stdout.
fn git(root: &Path, args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new("git")
        .current_dir(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("running git")?;
    let stdin = child.stdin.take();
    let out = std::thread::scope(|s| {
        // Written beside the read, so a long list can't fill both pipes.
        s.spawn(move || stdin.map(|mut pipe| pipe.write_all(input)));
        child.wait_with_output()
    })?;
    ensure!(out.status.success(), "git {} failed", args.join(" "));
    Ok(out.stdout)
}

/// The LFS objects named by pointers in `rev`'s commits that no forge's
/// main has.
pub fn added(root: &Path, rev: &str) -> Result<Vec<Object>> {
    let list = git(root, &["rev-list", "--objects", rev, "--not", MAINS], b"")?;
    let sized = git(
        root,
        &[
            "cat-file",
            "--batch-check=%(objecttype) %(objectsize) %(objectname) %(rest)",
        ],
        &list,
    )?;
    let mut found = BTreeSet::new();
    for line in String::from_utf8_lossy(&sized).lines() {
        let mut parts = line.splitn(4, ' ');
        let (Some("blob"), Some(size), Some(name), Some(path)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if size.parse::<u64>().map_or(true, |s| s >= 1024) {
            continue;
        }
        let blob = git(root, &["cat-file", "blob", name], b"")?;
        if let Some(oid) = pointer_oid(&blob) {
            found.insert(Object {
                oid,
                path: path.to_string(),
            });
        }
    }
    Ok(found.into_iter().collect())
}

/// The object a pointer file names, or `None` for any other file.
fn pointer_oid(blob: &[u8]) -> Option<String> {
    if !is_pointer(blob) {
        return None;
    }
    std::str::from_utf8(blob)
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("oid sha256:"))
        .map(str::to_string)
}

/// Whether this clone has the object's bytes.
fn is_local(store: &Path, oid: &str) -> bool {
    store.join(&oid[..2]).join(&oid[2..4]).join(oid).is_file()
}

/// Send the LFS objects `rev` adds to the store at `url`. `key` is the
/// agent key, if the session holds one. `false` when the upload failed, so
/// the caller doesn't push pointers to objects nobody has.
pub fn push(root: &Path, rev: &str, url: &str, key: Option<&str>) -> Result<bool> {
    let objects = added(root, rev)?;
    if objects.is_empty() {
        return Ok(true);
    }
    let dir = git(root, &["rev-parse", "--git-common-dir"], b"")?;
    let dir = root.join(String::from_utf8_lossy(&dir).trim());
    let (here, missing): (Vec<_>, Vec<_>) = objects
        .into_iter()
        .partition(|o| is_local(&dir.join("lfs/objects"), &o.oid));
    for o in &missing {
        // Often fine: another clone pushed it, or it came with a merge.
        eprintln!(
            "relay: {} is an LFS file whose bytes aren't in this clone; the push goes on, but it lands only if the LFS store has them",
            o.path
        );
    }
    let oids: BTreeSet<&str> = here.iter().map(|o| o.oid.as_str()).collect();
    if oids.is_empty() {
        return Ok(true);
    }
    println!("relay: sending {} LFS object(s)", oids.len());
    let mut cmd = Command::new("git");
    cmd.current_dir(root)
        .args(["lfs", "push", "--object-id", "--stdin", REMOTE])
        .envs(config_env(&config(url, key)))
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::piped());
    let mut child = cmd.spawn().context("running git lfs push")?;
    if let Some(mut stdin) = child.stdin.take() {
        for oid in oids {
            writeln!(stdin, "{oid}")?;
        }
    }
    Ok(child.wait()?.success())
}

/// The git settings for the one call: where the store is, and the key.
fn config(url: &str, key: Option<&str>) -> Vec<(String, String)> {
    let mut c = vec![
        (format!("remote.{REMOTE}.url"), url.to_string()),
        ("lfs.url".into(), url.to_string()),
        ("lfs.pushurl".into(), url.to_string()),
    ];
    if let Some(key) = key {
        c.push((
            "http.extraHeader".into(),
            format!("Authorization: Bearer {key}"),
        ));
    }
    c
}

/// Git settings as `GIT_CONFIG_*` variables, which keep the key off argv,
/// where `ps` could see it.
pub fn config_env(settings: &[(String, String)]) -> Vec<(String, String)> {
    let mut env = vec![("GIT_CONFIG_COUNT".to_string(), settings.len().to_string())];
    for (i, (k, v)) in settings.iter().enumerate() {
        env.push((format!("GIT_CONFIG_KEY_{i}"), k.clone()));
        env.push((format!("GIT_CONFIG_VALUE_{i}"), v.clone()));
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pointer(c: char) -> String {
        format!(
            "version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize 5\n",
            c.to_string().repeat(64)
        )
    }

    fn run(root: &Path, args: &[&str]) {
        git(root, args, b"").expect("git works");
    }

    fn commit(root: &Path, file: &str, text: &str) {
        std::fs::write(root.join(file), text).expect("write a file");
        run(root, &["add", "."]);
        run(
            root,
            &[
                "-c",
                "user.name=Claude",
                "-c",
                "user.email=noreply@anthropic.com",
                "commit",
                "-q",
                "--no-verify",
                "-m",
                file,
            ],
        );
    }

    #[test]
    fn lists_only_the_objects_the_branch_adds() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let root = dir.path();
        run(root, &["init", "-q", "-b", "main"]);
        commit(root, "old.pdf", &pointer('a'));
        run(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        assert_eq!(added(root, "HEAD").expect("lists"), vec![]);

        commit(root, "two words.png", &pointer('b'));
        commit(root, "notes.md", "not a pointer\n");
        // Replaced in a later commit: both versions stay fetchable.
        commit(root, "two words.png", &pointer('c'));
        let got = added(root, "HEAD").expect("lists");
        let oids: Vec<_> = got.iter().map(|o| &o.oid[..1]).collect();
        assert_eq!(oids, ["b", "c"]);
        assert!(got.iter().all(|o| o.path == "two words.png"));
    }

    #[test]
    fn an_object_missing_here_does_not_stop_the_push() {
        let dir = tempfile::tempdir().expect("a temp dir");
        let root = dir.path();
        run(root, &["init", "-q", "-b", "main"]);
        commit(root, "book.pdf", &pointer('d'));
        // Nothing to send, so the store (which doesn't exist) isn't called.
        assert!(push(root, "HEAD", "http://127.0.0.1:1/lfs", None).expect("runs"));
    }

    #[test]
    fn the_key_goes_in_the_environment() {
        assert_eq!(lfs_url("https://b.example/"), "https://b.example/lfs");
        let env = config_env(&config("https://b.example/lfs", Some("k1")));
        let get = |k: &str| {
            env.iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.as_str())
                .unwrap_or_default()
        };
        assert_eq!(get("GIT_CONFIG_COUNT"), "4");
        assert_eq!(get("GIT_CONFIG_KEY_3"), "http.extraHeader");
        assert_eq!(get("GIT_CONFIG_VALUE_3"), "Authorization: Bearer k1");
        assert_eq!(config("u", None).len(), 3);
    }
}
