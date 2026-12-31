use std::path::{Path, PathBuf};

use super::*;
use crate::zizmor::tests::clean;

/// A made-up `PostHog` key, put together here so the repo holds none.
pub(crate) fn key(seed: char) -> String {
    format!("phx_{}", format!("{seed}4Kd9QzX7bTn2Wm").repeat(3))
}

/// Runs git in `dir`.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the test makes a throwaway repository under the temp folder"
)]
pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let mut git = std::process::Command::new("git");
    // A commit hook's own repository and author would win over these.
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            git.env_remove(name);
        }
    }
    let out = git
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

#[expect(
    clippy::disallowed_methods,
    reason = "writes a throwaway repository's files under the temp folder"
)]
pub(crate) fn commit(dir: &Path, file: &str, text: impl AsRef<[u8]>, message: &str) -> String {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", message]);
    git(dir, &["rev-parse", "HEAD"]).trim().to_string()
}

#[expect(clippy::disallowed_methods, reason = "makes the test's folder")]
pub(crate) fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("job-runner-hist-{name}-{}", std::process::id()));
    let _ = clean(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    dir
}

fn patch(dir: &Path) -> (usize, String) {
    let mut out = Vec::new();
    let commits = write(&gix::open(dir).unwrap(), &mut out).unwrap();
    (commits, String::from_utf8_lossy(&out).into_owned())
}

/// Every added line as (commit, file, line number, text).
fn added(patch: &str) -> BTreeSet<(String, String, usize, String)> {
    let (mut commit, mut file, mut line) = (String::new(), String::new(), 0);
    let mut in_hunk = false;
    let mut all = BTreeSet::new();
    for text in patch.lines() {
        if let Some(id) = text.strip_prefix("commit ") {
            commit = id.to_string();
        } else if text.starts_with("diff --git ") {
            in_hunk = false;
        } else if let (false, Some(name)) = (in_hunk, text.strip_prefix("+++ ")) {
            file = name.to_string();
        } else if let Some(hunk) = text.strip_prefix("@@ ") {
            in_hunk = true;
            let at = hunk.split(['+', ',', ' ']).filter(|p| !p.is_empty());
            let new = hunk.split_once('+').unwrap().1;
            line = new.split([',', ' ']).next().unwrap().parse().unwrap();
            assert!(at.count() > 2);
        } else if let (true, Some(said)) = (in_hunk, text.strip_prefix('+')) {
            all.insert((commit.clone(), file.clone(), line, said.to_string()));
            line += 1;
        }
    }
    all
}

/// The same lines as the real `git log`, for everything git treats specially.
#[test]
fn it_adds_the_lines_git_log_does() {
    let dir = folder("same");
    let long: String = (0..40).fold(String::new(), |all, n| all + &format!("line {n}\n"));
    commit(
        &dir,
        "long.txt",
        &long,
        "one\n\ndiff --git a/x b/x\n+++ b/x",
    );
    commit(
        &dir,
        "long.txt",
        long.replace("line 7\n", "7\nseven\n"),
        "two",
    );
    commit(&dir, "with space \u{e9}\".txt", "a\n+b\n++ c", "names");
    commit(&dir, "nothing.txt", "", "an empty file");
    commit(&dir, "image.bin", b"\0\x01phx", "binary");
    git(&dir, &["mv", "long.txt", "moved.txt"]);
    let renamed = long.replace("line 30\n", "thirty\n");
    commit(&dir, "moved.txt", renamed, "renamed and changed");
    git(&dir, &["rm", "-q", "moved.txt"]);
    git(&dir, &["commit", "-qm", "gone"]);
    // One line on a branch, one that only a tag reaches, and a merge.
    git(&dir, &["checkout", "-qb", "side"]);
    commit(&dir, "side.txt", "side\n", "side");
    git(&dir, &["checkout", "-q", "--detach", "main"]);
    commit(&dir, "tagged.txt", "tagged\n", "tagged");
    git(&dir, &["tag", "-am", "a tag", "v1"]);
    git(&dir, &["checkout", "-q", "main"]);
    commit(&dir, "main.txt", "main\n", "main");
    git(&dir, &["merge", "-q", "--no-ff", "-m", "merge", "side"]);

    let real = git(&dir, &["log", "-p", "-U0", "--all", "--diff-filter=tuxdb"]);
    let (commits, ours) = patch(&dir);
    assert_eq!(added(&ours), added(&real), "{ours}\n---\n{real}");
    assert!(
        ours.contains("+++ \"b/with space \\303\\251\\\".txt\""),
        "{ours}"
    );
    for text in ["side", "tagged", "seven", "thirty"] {
        assert!(ours.contains(&format!("\n+{text}\n")), "{text}");
    }
    assert!(!ours.contains("image.bin"));
    // one, two, names, renamed, side, tagged and main.
    assert_eq!(commits, 7);
    assert_eq!(ours.matches("\ncommit ").count() + 1, 7);
    clean(&dir).unwrap();
}

#[test]
fn a_binary_file_that_becomes_text_shows_all_of_it() {
    let dir = folder("binary");
    commit(&dir, "a", b"\0one\n", "binary");
    commit(&dir, "a", "one\n", "text");
    let (commits, ours) = patch(&dir);
    assert_eq!(commits, 1);
    assert!(
        ours.ends_with("--- a/a\n+++ b/a\n@@ -0,0 +1,1 @@\n+one\n"),
        "{ours}"
    );
    clean(&dir).unwrap();
}
