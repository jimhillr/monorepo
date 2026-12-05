//! `chores land`: the gate job of the two-forge plan
//! (forge/docs/plans/2026-11-two-forges-no-primary.md, phase 3).
//!
//! The coordinator hands the job a lease: the change's head commit, the
//! canonical main it lands on, and every field of the commit to make. The
//! job squashes the head onto main with exactly those fields, so any runner
//! on any forge makes the same commit with the same SHA, and pushes it to
//! each forge's main without force. A forge whose main is behind gets
//! caught up by that same fast-forward. A forge whose main isn't an ancestor
//! of the new commit has been written by something other than the gate, so
//! nothing is pushed there and the report says `diverged`.
//!
//! The command makes no HTTP calls: the runner's workflow takes the lease
//! from the coordinator and posts the report back, so this part is
//! testable offline. Credentials are whatever git's helpers give the
//! runner, which in the gate environment is the gate identity's.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// What the coordinator hands the job.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Lease {
    pub lease_id: u64,
    /// `Land` squashes `head_sha` onto `main_sha`; `CatchUp` only pushes
    /// `main_sha` to the forges that are behind.
    pub kind: Kind,
    /// The forges (git remote names) to push to, in order.
    pub forges: Vec<String>,
    /// The change's head commit, the same on every forge. Empty for
    /// `CatchUp`.
    #[serde(default)]
    pub head_sha: String,
    /// The canonical main the change lands on, from the coordinator's ledger.
    pub main_sha: String,
    pub author_name: String,
    pub author_email: String,
    /// When the change became ready, RFC 3339 in whole seconds (the same
    /// for both dates), which git reads as is.
    pub author_date: String,
    pub committer_name: String,
    pub committer_email: String,
    pub committer_date: String,
    /// The full message, trailers included.
    pub message: String,
}

/// What one forge did with the new commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// It already had the new commit as main.
    HadIt,
    /// Its main was the new commit's parent or older, and the push took.
    Pushed,
    /// Its main isn't an ancestor of the new commit, so nothing was pushed.
    Diverged,
    /// It couldn't be read or the push failed; the coordinator catches it
    /// up later.
    Down,
}

/// What the coordinator asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Kind {
    Land,
    CatchUp,
}

/// What the job reports to the coordinator (forge/merger/README.md, "The
/// gate job's lease and report"): `forges` lists those whose main is now
/// `new_sha`, and `outcomes` says what happened on each.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub lease_id: u64,
    pub new_sha: Option<String>,
    pub forges: Vec<String>,
    /// `conflict`, or `diverged: <forges>`; none when nothing went wrong.
    pub error: Option<String>,
    pub outcomes: Vec<(String, Outcome)>,
}

/// What to do with one forge, given where its main is.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    FastForward,
    Refuse,
}

/// Decide a forge's step: `theirs` is its main, `is_ancestor` says whether
/// `theirs` is an ancestor of `new`.
pub fn step(theirs: &str, new: &str, is_ancestor: bool) -> Step {
    if theirs == new {
        Step::Nothing
    } else if is_ancestor {
        Step::FastForward
    } else {
        Step::Refuse
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<std::process::Output> {
    Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .with_context(|| format!("git {}", args.join(" ")))
}

fn git_ok(dir: &Path, args: &[&str]) -> Result<String> {
    let out = git(dir, args)?;
    if !out.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn is_sha(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Make the squash commit for `lease` in `repo`, which must already have
/// both commits. Returns `None` when the head doesn't merge cleanly.
/// Deterministic: the same lease gives the same SHA in any clone.
pub fn squash(repo: &Path, lease: &Lease) -> Result<Option<String>> {
    if !is_sha(&lease.head_sha) || !is_sha(&lease.main_sha) {
        bail!("head_sha and main_sha must be full 40-character SHAs");
    }
    let out = git(
        repo,
        &[
            "merge-tree",
            "--write-tree",
            "--no-messages",
            &lease.main_sha,
            &lease.head_sha,
        ],
    )?;
    match out.status.code() {
        Some(0) => {}
        Some(1) => return Ok(None),
        _ => bail!(
            "git merge-tree failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ),
    }
    let tree = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
    // Only the lease's fields go into the commit: no config, no clock, no
    // signing, so every runner makes the same object.
    let out = Command::new("git")
        .current_dir(repo)
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "i18n.commitEncoding=UTF-8",
        ])
        .args(["commit-tree", &tree, "-p", &lease.main_sha, "-F", "-"])
        .env("GIT_AUTHOR_NAME", &lease.author_name)
        .env("GIT_AUTHOR_EMAIL", &lease.author_email)
        .env("GIT_AUTHOR_DATE", &lease.author_date)
        .env("GIT_COMMITTER_NAME", &lease.committer_name)
        .env("GIT_COMMITTER_EMAIL", &lease.committer_email)
        .env("GIT_COMMITTER_DATE", &lease.committer_date)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(lease.message.as_bytes())?;
            }
            child.wait_with_output()
        })
        .context("git commit-tree")?;
    if !out.status.success() {
        bail!(
            "git commit-tree failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(Some(
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
    ))
}

/// Fetch what the lease needs from whichever remote has it.
fn fetch(repo: &Path, remotes: &[String], lease: &Lease) -> Result<()> {
    for sha in [&lease.main_sha, &lease.head_sha] {
        if sha.is_empty() {
            continue;
        }
        let have = git(repo, &["cat-file", "-e", &format!("{sha}^{{commit}}")])?;
        if have.status.success() {
            continue;
        }
        let got = remotes.iter().any(|r| {
            git(repo, &["fetch", "--quiet", r, sha])
                .map(|o| o.status.success())
                .unwrap_or(false)
        });
        if !got {
            bail!("no forge has {sha}");
        }
    }
    Ok(())
}

/// Bring one forge's main to `new`, fast-forward only.
fn land_on(repo: &Path, remote: &str, new: &str) -> Outcome {
    let Ok(out) = git(repo, &["fetch", "--quiet", remote, "main"]) else {
        return Outcome::Down;
    };
    if !out.status.success() {
        return Outcome::Down;
    }
    let Ok(theirs) = git_ok(repo, &["rev-parse", "FETCH_HEAD"]) else {
        return Outcome::Down;
    };
    let ancestor =
        git(repo, &["merge-base", "--is-ancestor", &theirs, new]).is_ok_and(|o| o.status.success());
    match step(&theirs, new, ancestor) {
        Step::Nothing => Outcome::HadIt,
        Step::Refuse => Outcome::Diverged,
        Step::FastForward => {
            // No force: the forge itself refuses anything but a fast-forward.
            let refspec = format!("{new}:refs/heads/main");
            match git(repo, &["push", "--quiet", remote, &refspec]) {
                Ok(o) if o.status.success() => Outcome::Pushed,
                _ => Outcome::Down,
            }
        }
    }
}

/// Run the gate job: make the commit (or take main, to catch up) and push
/// it to the lease's forges.
pub fn land(repo: &Path, lease: &Lease, dry_run: bool) -> Result<Report> {
    fetch(repo, &lease.forges, lease)?;
    let new = match lease.kind {
        Kind::CatchUp => lease.main_sha.clone(),
        Kind::Land => match squash(repo, lease)? {
            Some(sha) => sha,
            None => {
                return Ok(Report {
                    lease_id: lease.lease_id,
                    new_sha: None,
                    forges: Vec::new(),
                    error: Some("conflict".into()),
                    outcomes: Vec::new(),
                });
            }
        },
    };
    let outcomes: Vec<(String, Outcome)> = lease
        .forges
        .iter()
        .map(|r| {
            let outcome = if dry_run {
                Outcome::Down
            } else {
                land_on(repo, r, &new)
            };
            (r.clone(), outcome)
        })
        .collect();
    let has = |o: &Outcome| matches!(o, Outcome::Pushed | Outcome::HadIt);
    let diverged: Vec<&str> = outcomes
        .iter()
        .filter(|(_, o)| *o == Outcome::Diverged)
        .map(|(r, _)| r.as_str())
        .collect();
    Ok(Report {
        lease_id: lease.lease_id,
        new_sha: Some(new),
        forges: outcomes
            .iter()
            .filter(|(_, o)| has(o))
            .map(|(r, _)| r.clone())
            .collect(),
        error: (!diverged.is_empty()).then(|| format!("diverged: {}", diverged.join(", "))),
        outcomes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(dir)
            .args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.com")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.com")
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A repo with main (one file) and a branch that edits it.
    fn repo(dir: &Path, change: &str) -> (String, String) {
        run(dir, &["init", "--quiet", "-b", "main"]);
        std::fs::write(dir.join("a.txt"), "one\n").unwrap_or_default();
        run(dir, &["add", "a.txt"]);
        run(dir, &["commit", "--quiet", "-m", "base"]);
        let main = run(dir, &["rev-parse", "HEAD"]);
        run(dir, &["checkout", "--quiet", "-b", "work"]);
        std::fs::write(dir.join("b.txt"), change).unwrap_or_default();
        run(dir, &["add", "b.txt"]);
        run(dir, &["commit", "--quiet", "-m", "work"]);
        let head = run(dir, &["rev-parse", "HEAD"]);
        (main, head)
    }

    fn lease(main: &str, head: &str) -> Lease {
        Lease {
            lease_id: 1,
            kind: Kind::Land,
            forges: vec!["up".into(), "div".into()],
            head_sha: head.into(),
            main_sha: main.into(),
            author_name: "jimhillr-agt".into(),
            author_email: "agt@example.com".into(),
            author_date: "2026-11-29T19:14:00Z".into(),
            committer_name: "jimhillr-gate".into(),
            committer_email: "gate@example.com".into(),
            committer_date: "2026-11-29T19:15:00Z".into(),
            message: "work (!1)\n\nApproved-by: Jim\n".into(),
        }
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!(
            "chores-land-{name}-{}-{}",
            std::process::id(),
            SystemTimeNanos::now()
        ));
        std::fs::create_dir_all(&d).unwrap_or_default();
        d
    }

    struct SystemTimeNanos;
    impl SystemTimeNanos {
        fn now() -> u128 {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        }
    }

    #[test]
    fn two_clones_make_the_same_commit() {
        let a = tmp("a");
        let (main, head) = repo(&a, "two\n");
        let b = tmp("b");
        run(
            &b,
            &[
                "clone",
                "--quiet",
                "--no-local",
                a.to_str().unwrap_or_default(),
                ".",
            ],
        );
        run(&b, &["fetch", "--quiet", "origin", "work"]);
        let l = lease(&main, &head);
        let sa = squash(&a, &l).ok().flatten().unwrap_or_default();
        let sb = squash(&b, &l).ok().flatten().unwrap_or_default();
        assert_eq!(sa.len(), 40);
        assert_eq!(
            sa, sb,
            "the same lease must give the same SHA in every clone"
        );
        // One parent, the lease's main; the lease's committer.
        assert_eq!(run(&a, &["rev-parse", &format!("{sa}^")]), main);
        assert_eq!(
            run(&a, &["log", "-1", "--format=%cn %ct", &sa]),
            "jimhillr-gate 1795979700"
        );
        let _ = std::fs::remove_dir_all(a);
        let _ = std::fs::remove_dir_all(b);
    }

    #[test]
    fn a_conflict_makes_no_commit() {
        let a = tmp("c");
        let (_, head) = repo(&a, "two\n");
        run(&a, &["checkout", "--quiet", "main"]);
        std::fs::write(a.join("b.txt"), "other\n").unwrap_or_default();
        run(&a, &["add", "b.txt"]);
        run(&a, &["commit", "--quiet", "-m", "clash"]);
        let main = run(&a, &["rev-parse", "HEAD"]);
        assert_eq!(squash(&a, &lease(&main, &head)).ok().flatten(), None);
        let _ = std::fs::remove_dir_all(a);
    }

    #[test]
    fn lands_on_both_remotes_and_catches_up_and_refuses_divergence() {
        let src = tmp("src");
        let (main, head) = repo(&src, "two\n");
        let mk = |name: &str| {
            let d = tmp(name);
            run(&d, &["init", "--quiet", "--bare", "-b", "main"]);
            run(
                &src,
                &[
                    "push",
                    "--quiet",
                    d.to_str().unwrap_or_default(),
                    "main:main",
                ],
            );
            d
        };
        let up = mk("up");
        let diverged = mk("div");
        // Someone wrote the diverged forge's main by hand.
        let w = tmp("w");
        run(
            &w,
            &[
                "clone",
                "--quiet",
                diverged.to_str().unwrap_or_default(),
                ".",
            ],
        );
        std::fs::write(w.join("c.txt"), "x\n").unwrap_or_default();
        run(&w, &["add", "c.txt"]);
        run(&w, &["commit", "--quiet", "-m", "hand push"]);
        run(&w, &["push", "--quiet", "origin", "main"]);
        run(
            &src,
            &["remote", "add", "up", up.to_str().unwrap_or_default()],
        );
        run(
            &src,
            &[
                "remote",
                "add",
                "div",
                diverged.to_str().unwrap_or_default(),
            ],
        );
        let l = lease(&main, &head);
        let r = land(&src, &l, false).unwrap_or_else(|e| panic!("{e:#}"));
        assert_eq!(r.forges, vec!["up".to_string()]);
        assert_eq!(r.error.as_deref(), Some("diverged: div"));
        assert_eq!(
            r.outcomes,
            vec![
                ("up".into(), Outcome::Pushed),
                ("div".into(), Outcome::Diverged)
            ]
        );
        let new = r.new_sha.clone().unwrap_or_default();
        assert_eq!(run(&up, &["rev-parse", "main"]), new);
        // A second run of the same lease is a no-op.
        let again = land(&src, &l, false).unwrap_or_else(|e| panic!("{e:#}"));
        assert_eq!(again.new_sha, r.new_sha);
        assert_eq!(again.outcomes[0].1, Outcome::HadIt);
        // A forge that was down catches up with a CatchUp lease.
        let late = mk("late");
        run(
            &src,
            &["remote", "add", "late", late.to_str().unwrap_or_default()],
        );
        let mut c = lease(&new, "");
        c.kind = Kind::CatchUp;
        c.forges = vec!["late".into()];
        let caught = land(&src, &c, false).unwrap_or_else(|e| panic!("{e:#}"));
        assert_eq!(caught.forges, vec!["late".to_string()]);
        assert_eq!(run(&late, &["rev-parse", "main"]), new);
        let _ = std::fs::remove_dir_all(late);
        for d in [src, up, diverged, w] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn reads_the_coordinators_lease() {
        let json = r#"{"lease_id": 1, "kind": "Land", "runner": "github",
 "head_sha": "0123456789012345678901234567890123456789", "main_sha": "0123456789012345678901234567890123456789",
 "author_name": "a", "author_email": "a@b", "author_date": "2026-11-29T19:14:38Z",
 "committer_name": "jimhillr-gate", "committer_email": "jimhillr-gate@users.noreply.jimhillr.com",
 "committer_date": "2026-11-29T19:14:38Z", "message": "T (!7)\n\nApproved-by: x\n",
 "forges": ["github", "gitlab"], "taken_at": 0, "expires_at": 0}"#;
        let l: Lease = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(l.kind, Kind::Land);
        assert_eq!(l.forges, ["github", "gitlab"]);
        let c: Lease = serde_json::from_str(&json.replace("\"Land\"", "\"CatchUp\""))
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.kind, Kind::CatchUp);
    }
    #[test]
    fn steps() {
        assert_eq!(step("a", "a", true), Step::Nothing);
        assert_eq!(step("a", "b", true), Step::FastForward);
        assert_eq!(step("a", "b", false), Step::Refuse);
    }

    #[test]
    fn rejects_short_shas() {
        let d = std::env::temp_dir();
        assert!(squash(&d, &lease("abc", "def")).is_err());
    }
}
