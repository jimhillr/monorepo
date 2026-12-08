//! The claims branch: one TOML file per holder under `claims/`, on a data
//! branch that is never merged, like `evals-results` (genai decision 0003).
//!
//! A write builds a commit with git plumbing and a throwaway index, so the
//! working tree and the current branch are never touched, then pushes it
//! without force. A push is all-or-nothing on the branch tip, so when two
//! holders race, one push is refused; that one fetches again, re-checks
//! its claim against what won, and retries. Expired claims are pruned by
//! whoever writes next.
//!
//! The push skips the repo's git hooks: they run project CI for code
//! pushes, and a claims commit holds no code.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result, bail};

use super::model::Claim;

/// The data branch.
pub const BRANCH: &str = "claims";
/// Where the fetched tip is kept locally, out of the way of branches.
const LOCAL_REF: &str = "refs/jimhillr/claims";
const ATTEMPTS: u32 = 5;

/// A change to the claims branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Put(Claim),
    Remove(String),
}

fn git(repo: &Path, args: &[&str], index: Option<&Path>, input: Option<&[u8]>) -> Result<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(repo).args(args);
    if let Some(i) = index {
        cmd.env("GIT_INDEX_FILE", i);
    }
    cmd.stdin(if input.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    let mut child = cmd.spawn().context("running git")?;
    if let (Some(bytes), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin.write_all(bytes)?;
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.first().copied().unwrap_or_default(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The remote branch's tip, fetched, or `None` when it doesn't exist yet.
fn fetch(repo: &Path, remote: &str) -> Result<Option<String>> {
    let heads = git(repo, &["ls-remote", "--heads", remote, BRANCH], None, None)?;
    let Some(sha) = heads.split_whitespace().next().map(str::to_string) else {
        return Ok(None);
    };
    let spec = format!("+refs/heads/{BRANCH}:{LOCAL_REF}");
    git(
        repo,
        &["fetch", "--quiet", "--no-tags", remote, &spec],
        None,
        None,
    )?;
    Ok(Some(sha))
}

/// Every claim on the branch at `tip`, live or not. A file that doesn't
/// parse is skipped rather than blocking everyone.
fn claims_at(repo: &Path, tip: &str) -> Result<Vec<Claim>> {
    let names = git(
        repo,
        &["ls-tree", "-r", "--name-only", tip, "claims/"],
        None,
        None,
    )?;
    let mut out = Vec::new();
    let is_toml = |n: &&str| {
        Path::new(n)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
    };
    for name in names.lines().filter(is_toml) {
        let text = git(repo, &["show", &format!("{tip}:{name}")], None, None)?;
        if let Ok(c) = toml::from_str::<Claim>(&text) {
            out.push(c);
        }
    }
    Ok(out)
}

/// Read the claims on `remote`'s claims branch.
fn read(repo: &Path, remote: &str) -> Result<Vec<Claim>> {
    match fetch(repo, remote)? {
        Some(tip) => claims_at(repo, &tip),
        None => Ok(Vec::new()),
    }
}

/// A temporary index file no other write, in this process or another, uses.
/// The counter keeps two threads that read the clock in the same tick (the
/// tests run in parallel) from sharing one, and so its lock file.
fn scratch_index() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!(
        "jimhillr-claims-{}-{nanos}-{n}.index",
        std::process::id()
    ))
}

/// The branch as fetched: its tip (none before the first claim) and claims.
struct Tip {
    sha: Option<String>,
    claims: Vec<Claim>,
}

/// One write's time (for pruning) and commit message.
pub struct Stamp<'a> {
    pub now: i64,
    pub message: &'a str,
}

/// Commit `changes` on top of `tip`, pruning claims expired at `stamp.now`
/// that no change touches, and return the new commit.
fn commit(repo: &Path, tip: &Tip, changes: &[Change], stamp: &Stamp) -> Result<String> {
    let index = scratch_index();
    let ix = Some(index.as_path());
    let run = || -> Result<String> {
        match &tip.sha {
            Some(t) => git(repo, &["read-tree", t], ix, None)?,
            None => git(repo, &["read-tree", "--empty"], ix, None)?,
        };
        let touched: Vec<&str> = changes
            .iter()
            .map(|c| match c {
                Change::Put(c) => c.holder.as_str(),
                Change::Remove(h) => h.as_str(),
            })
            .collect();
        let expired = tip
            .claims
            .iter()
            .filter(|c| !c.live(stamp.now) && !touched.contains(&c.holder.as_str()));
        for c in expired {
            git(
                repo,
                &["update-index", "--force-remove", &c.path()],
                ix,
                None,
            )?;
        }
        for change in changes {
            apply(repo, ix, change)?;
        }
        let tree = git(repo, &["write-tree"], ix, None)?;
        let mut args = vec!["commit-tree", tree.as_str(), "-m", stamp.message];
        if let Some(t) = &tip.sha {
            args.extend(["-p", t.as_str()]);
        }
        git(repo, &args, None, None)
    };
    let result = run();
    let _ = std::fs::remove_file(&index);
    result
}

/// Stage one change in the scratch index.
fn apply(repo: &Path, ix: Option<&Path>, change: &Change) -> Result<()> {
    match change {
        Change::Put(c) => {
            let text = toml::to_string(c)?;
            let blob = git(
                repo,
                &["hash-object", "-w", "--stdin"],
                None,
                Some(text.as_bytes()),
            )?;
            let info = format!("100644,{blob},{}", c.path());
            git(
                repo,
                &["update-index", "--add", "--cacheinfo", &info],
                ix,
                None,
            )?;
        }
        Change::Remove(h) => {
            let path = format!("claims/{h}.toml");
            git(repo, &["update-index", "--force-remove", &path], ix, None)?;
        }
    }
    Ok(())
}

/// The claims branch on one remote of one clone.
pub struct Branch<'a> {
    pub repo: &'a Path,
    pub remote: &'a str,
}

impl Branch<'_> {
    /// Every claim on the branch, live or not.
    pub fn read(&self) -> Result<Vec<Claim>> {
        read(self.repo, self.remote)
    }

    /// Read the branch, let `decide` turn the current claims into changes
    /// (or refuse), commit and push; on a lost race, start again from the
    /// new tip. `before_push` runs before each push (tests lose a race in it).
    pub fn write<F, B>(&self, stamp: &Stamp, mut decide: F, mut before_push: B) -> Result<()>
    where
        F: FnMut(&[Claim]) -> Result<Vec<Change>>,
        B: FnMut(u32),
    {
        for attempt in 1..=ATTEMPTS {
            let sha = fetch(self.repo, self.remote)?;
            let claims = match &sha {
                Some(t) => claims_at(self.repo, t)?,
                None => Vec::new(),
            };
            let tip = Tip { sha, claims };
            let changes = decide(&tip.claims)?;
            let new = commit(self.repo, &tip, &changes, stamp)?;
            before_push(attempt);
            let refspec = format!("{new}:refs/heads/{BRANCH}");
            let push = [
                "-c",
                "core.hooksPath=/dev/null",
                "push",
                "--quiet",
                self.remote,
                &refspec,
            ];
            if git(self.repo, &push, None, None).is_ok() {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(u64::from(attempt) * 500));
        }
        bail!("could not push to the {BRANCH} branch after {ATTEMPTS} attempts")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claims::model::admit;

    fn sh(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            ok.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&ok.stderr)
        );
    }

    fn clone(root: &Path, name: &str, bare: &Path) -> PathBuf {
        let d = root.join(name);
        std::fs::create_dir_all(&d).unwrap();
        sh(&d, &["init", "--quiet"]);
        sh(&d, &["config", "user.name", "Claude"]);
        sh(&d, &["config", "user.email", "noreply@anthropic.com"]);
        sh(&d, &["remote", "add", "origin", bare.to_str().unwrap()]);
        d
    }

    /// A bare "forge" and two clones of it, each with an identity.
    fn forge() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let bare = t.path().join("forge.git");
        std::fs::create_dir_all(&bare).unwrap();
        sh(&bare, &["init", "--quiet", "--bare"]);
        let (a, b) = (clone(t.path(), "a", &bare), clone(t.path(), "b", &bare));
        (t, a, b)
    }

    fn on(repo: &Path) -> Branch<'_> {
        Branch {
            repo,
            remote: "origin",
        }
    }

    fn claim(holder: &str, project: &str, item: &str, expires_at: i64) -> Claim {
        Claim {
            holder: holder.into(),
            kind: "agent".into(),
            label: holder.into(),
            project: project.into(),
            item: item.into(),
            expires_at,
            ..Claim::default()
        }
    }

    /// What `chores claims claim` does: admit, then put.
    fn take(repo: &Path, mine: &Claim, now: i64) -> Result<()> {
        let stamp = Stamp {
            now,
            message: "claim",
        };
        on(repo).write(&stamp, |current| put(mine, current, now), |_| {})
    }

    fn put(mine: &Claim, current: &[Claim], now: i64) -> Result<Vec<Change>> {
        admit(mine, current, 2, now).map_err(anyhow::Error::msg)?;
        Ok(vec![Change::Put(mine.clone())])
    }

    #[test]
    fn an_empty_forge_has_no_claims() {
        let (_t, a, _) = forge();
        assert_eq!(on(&a).read().unwrap(), Vec::<Claim>::new());
    }

    #[test]
    fn claims_are_shared_through_the_branch() {
        let (_t, a, b) = forge();
        take(&a, &claim("h1", "pane", "pane/issues/p.md", 100), 0).unwrap();
        assert_eq!(
            on(&b).read().unwrap(),
            [claim("h1", "pane", "pane/issues/p.md", 100)]
        );
        assert!(take(&b, &claim("h2", "pane", "pane/issues/p.md", 100), 1).is_err());
        // A's working tree and branches are untouched.
        let head = Command::new("git")
            .arg("-C")
            .arg(&a)
            .args(["rev-parse", "--verify", "HEAD"])
            .output()
            .unwrap();
        assert!(!head.status.success());
    }

    #[test]
    fn a_lost_race_is_rechecked_against_the_winner() {
        let (_t, a, b) = forge();
        // a decides on an empty branch, but b claims the same item before
        // a pushes: a's push is refused, and its retry sees b's claim.
        let mine = claim("h1", "pane", "pane/issues/p.md", 100);
        let rival = || take(&b, &claim("h2", "pane", "pane/issues/p.md", 100), 0).unwrap();
        let stamp = Stamp {
            now: 0,
            message: "claim",
        };
        let r = on(&a).write(
            &stamp,
            |current| put(&mine, current, 0),
            |n| {
                if n == 1 {
                    rival();
                }
            },
        );
        assert!(r.is_err_and(|e| e.to_string().contains("claimed by h2")));
        assert_eq!(
            on(&a).read().unwrap(),
            [claim("h2", "pane", "pane/issues/p.md", 100)]
        );
    }

    #[test]
    fn writers_prune_expired_claims_and_remove_released_ones() {
        let (_t, a, b) = forge();
        take(&a, &claim("old", "pane", "", 50), 0).unwrap();
        take(&b, &claim("new", "cookbook", "", 500), 60).unwrap();
        assert_eq!(on(&a).read().unwrap(), [claim("new", "cookbook", "", 500)]);
        let stamp = Stamp {
            now: 61,
            message: "release",
        };
        on(&a)
            .write(&stamp, |_| Ok(vec![Change::Remove("new".into())]), |_| {})
            .unwrap();
        assert_eq!(on(&b).read().unwrap(), Vec::<Claim>::new());
    }
}
