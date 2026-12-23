//! GitLab holds every head: the rules for copying a push the relay sent to
//! GitHub onto the same branch at GitLab.
//!
//! The merge gate reads a change from GitLab's git in one fetch when GitLab
//! holds its head. When it doesn't, the gate reads every changed folder and
//! new file through GitHub's API, one call each, and a big change never fits
//! its budget (Dec 22 and 23, 2026: #1881 and #1963 were approved and green
//! and could not land).
//!
//! Two ways in, both to a branch with the same name, never a merge request
//! (one change, one forge):
//!
//! - every push that GitHub took is sent on to GitLab with the same pack;
//! - `/git/copy/<branch>.git` is GitLab's own copy of the branch, for a head
//!   GitLab missed (it was stopped, or the branch is older than the copy).
//!   Git then works out what GitLab lacks. Only GitHub's current head of the
//!   branch may be pushed there.
//!
//! Pure, so `cargo test` checks it; `glue_gitlab_copy` makes the calls.

use crate::git_relay::{GitRoute, RefUpdate, ref_updates};
use crate::github_push::{ZERO, pkt};

/// Longest a push waits for GitLab before it answers without the copy. The
/// push itself is already on GitHub by then.
pub const COPY_WAIT_SECS: u64 = 25;

/// The push option that keeps GitLab from running a pipeline: it records a
/// skipped one with no jobs. Its workflow rules run none for a branch with
/// no merge request either; this holds even while `.gitlab-ci.yml` can't be
/// read.
const CI_SKIP: &str = "ci.skip";

/// GitLab's ref advertisement, as far as a copy needs it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Advertised {
    /// Where GitLab's branch is now, if it has one.
    pub at: Option<String>,
    /// GitLab takes push options.
    pub push_options: bool,
}

/// Splits pkt-lines; a flush is an empty line.
fn pkt_lines(body: &[u8]) -> Result<Vec<&[u8]>, String> {
    let mut at = 0;
    let mut out = Vec::new();
    while at < body.len() {
        let len = body
            .get(at..at + 4)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| usize::from_str_radix(h, 16).ok())
            .ok_or("GitLab's answer isn't pkt-lines")?;
        if len == 0 {
            out.push(&body[at..at]);
            at += 4;
            continue;
        }
        let line = (len >= 4)
            .then(|| body.get(at + 4..at + len))
            .flatten()
            .ok_or("GitLab's answer is cut short")?;
        out.push(line);
        at += len;
    }
    Ok(out)
}

/// Reads `GET info/refs?service=git-receive-pack` for one branch.
pub fn read_advertisement(body: &[u8], branch: &str) -> Result<Advertised, String> {
    let want = format!("refs/heads/{branch}");
    let mut out = Advertised::default();
    let mut refs = 0;
    for line in pkt_lines(body)? {
        if line.is_empty() || line.starts_with(b"#") {
            continue;
        }
        let mut halves = line.splitn(2, |b| *b == 0);
        let name = String::from_utf8_lossy(halves.next().unwrap_or_default());
        if let Some(caps) = halves.next() {
            out.push_options = String::from_utf8_lossy(caps)
                .split_whitespace()
                .any(|c| c == "push-options");
        }
        let Some((sha, name)) = name.trim_end().split_once(' ') else {
            return Err("a line of GitLab's refs can't be read".to_string());
        };
        refs += 1;
        if name == want {
            out.at = Some(sha.to_string());
        }
    }
    if refs == 0 {
        return Err("GitLab listed no refs".to_string());
    }
    Ok(out)
}

/// The receive-pack body that moves GitLab's branch to `u.new` with the
/// pack GitHub's push carried, or `None` when GitLab is already there. The
/// old value is GitLab's own, so the branch moves only from where it was
/// read.
pub fn copy_body(u: &RefUpdate, gitlab: &Advertised, pack: &[u8]) -> Option<Vec<u8>> {
    let old = gitlab.at.as_deref();
    let there = if u.is_delete() {
        old.is_none()
    } else {
        old == Some(u.new.as_str())
    };
    if there {
        return None;
    }
    let mut caps = "report-status delete-refs agent=jimhillr-secrets".to_string();
    if gitlab.push_options {
        caps.push_str(" push-options");
    }
    let old = old.unwrap_or(ZERO);
    let mut out = pkt(format!("{old} {} {}\0{caps}", u.new, u.name).as_bytes());
    out.extend_from_slice(b"0000");
    if gitlab.push_options {
        out.extend(pkt(CI_SKIP.as_bytes()));
        out.extend_from_slice(b"0000");
    }
    if !u.is_delete() {
        out.extend_from_slice(pack);
    }
    Some(out)
}

/// Reads GitLab's report (no side band was asked for): `Err` says why it
/// didn't take the push.
pub fn read_report(body: &[u8]) -> Result<(), String> {
    let mut moved = false;
    for line in pkt_lines(body)? {
        let line = String::from_utf8_lossy(line);
        let line = line.trim_end();
        if let Some(why) = line.strip_prefix("unpack ") {
            if why != "ok" {
                // GitLab checks a pack's links as it unpacks, so a commit it
                // never got ends here, not at "missing necessary objects"
                // (PR 2026, 2026-12-23: "index-pack abnormal exit").
                return Err(format!(
                    "GitLab couldn't unpack it, most likely because it never got a commit this push builds on: {why}"
                ));
            }
        } else if let Some(why) = line.strip_prefix("ng ") {
            return Err(format!("GitLab refused {why}"));
        } else if line.starts_with("ok ") {
            moved = true;
        }
    }
    if moved {
        Ok(())
    } else {
        Err("GitLab didn't say it took the push".to_string())
    }
}

/// What the session reads after a push GitLab didn't get: why, and the one
/// command that sends it. The push itself worked.
pub fn missed(branch: &str, head: &str, why: &str) -> Vec<String> {
    vec![
        format!("GitLab has no copy of this push yet ({why}); a big change can't land without it"),
        format!(
            "to copy it: git push --no-verify -o ci.skip <this relay>/git/copy/{branch}.git +{head}:refs/heads/{branch}"
        ),
    ]
}

/// Reads a `/git/copy/<branch>.git/...` request: the same git requests as
/// `/git/push/<branch>.git/...`, on GitLab's copy.
pub fn route(method: &str, path: &str, query: Option<&str>) -> Option<GitRoute> {
    let rest = path.strip_prefix("/git/copy/")?;
    crate::git_relay::route(method, &format!("/git/push/{rest}"), query)
}

/// Checks a push to `/git/copy/<branch>.git`: it moves the branch to the
/// head GitHub has now, so the copy can never hold anything else.
pub fn check_copy(branch: &str, body: &[u8], github_head: Option<&str>) -> Result<(), String> {
    crate::git_relay::check_push(branch, body)?;
    let Some(head) = github_head else {
        return Err(format!(
            "{branch} isn't on GitHub; push it to /git/push/{branch}.git"
        ));
    };
    if ref_updates(body)?.iter().any(|u| u.new != head) {
        return Err(format!(
            "only GitHub's head of {branch} ({head}) can be copied to GitLab; push to /git/push/{branch}.git first"
        ));
    }
    Ok(())
}

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests push to a real git repo in a temp folder"
)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    const BRANCH: &str = "claude/x";
    const NAME: &str = "refs/heads/claude/x";

    fn up(old: &str, new: &str) -> RefUpdate {
        RefUpdate {
            old: old.into(),
            new: new.into(),
            name: NAME.into(),
        }
    }

    fn git(dir: &Path, args: &[&str], stdin: &[u8]) -> Vec<u8> {
        let mut child = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_AUTHOR_NAME", "Relay Test")
            .env("GIT_AUTHOR_EMAIL", "relay@example.com")
            .env("GIT_COMMITTER_NAME", "Relay Test")
            .env("GIT_COMMITTER_EMAIL", "relay@example.com")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        if let Some(mut s) = child.stdin.take() {
            let _ = s.write_all(stdin);
        }
        child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"))
            .stdout
    }

    fn text(dir: &Path, args: &[&str]) -> String {
        String::from_utf8_lossy(&git(dir, args, b""))
            .trim()
            .to_string()
    }

    /// A session's clone and a bare repo standing in for GitLab, both with
    /// the same main.
    struct Repos {
        root: PathBuf,
        work: PathBuf,
        gitlab: PathBuf,
    }

    impl Drop for Repos {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    impl Repos {
        fn new(test: &str) -> Self {
            let root = std::env::temp_dir().join(format!("copy-{test}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let work = root.join("work");
            let gitlab = root.join("gitlab.git");
            std::fs::create_dir_all(&work).unwrap_or_else(|e| panic!("{e}"));
            git(&work, &["init", "-q", "-b", "main"], b"");
            let r = Self { root, work, gitlab };
            r.commit("main");
            let to = r.gitlab.to_string_lossy().to_string();
            git(&r.work, &["clone", "-q", "--bare", ".", &to], b"");
            git(
                &r.gitlab,
                &["config", "receive.advertisePushOptions", "true"],
                b"",
            );
            r
        }

        fn commit(&self, name: &str) -> String {
            let _ = std::fs::write(self.work.join(name), format!("{name}\n").repeat(50));
            git(&self.work, &["add", "."], b"");
            git(&self.work, &["commit", "-q", "-m", name], b"");
            text(&self.work, &["rev-parse", "HEAD"])
        }

        /// What git sends for `new` to a forge that has `have`.
        fn pack(&self, new: &str, have: &str) -> Vec<u8> {
            git(
                &self.work,
                &["pack-objects", "--stdout", "--revs", "--delta-base-offset"],
                format!("{new}\n^{have}\n").as_bytes(),
            )
        }

        fn advertised(&self) -> Advertised {
            let refs = git(
                &self.gitlab,
                &[
                    "receive-pack",
                    "--stateless-rpc",
                    "--http-backend-info-refs",
                    ".",
                ],
                b"",
            );
            let mut body = pkt(b"# service=git-receive-pack\n");
            body.extend_from_slice(b"0000");
            body.extend(refs);
            read_advertisement(&body, BRANCH).unwrap_or_else(|e| panic!("{e}"))
        }

        fn send(&self, u: &RefUpdate, pack: &[u8]) -> Result<(), String> {
            let body = copy_body(u, &self.advertised(), pack).ok_or("already there")?;
            read_report(&git(
                &self.gitlab,
                &["receive-pack", "--stateless-rpc", "."],
                &body,
            ))
        }
    }

    #[test]
    fn a_push_reaches_gitlab_with_the_same_pack() {
        let r = Repos::new("same");
        let main = text(&r.work, &["rev-parse", "HEAD"]);
        assert_eq!(
            r.advertised(),
            Advertised {
                at: None,
                push_options: true
            }
        );
        let one = r.commit("one");
        assert_eq!(r.send(&up(ZERO, &one), &r.pack(&one, &main)), Ok(()));
        assert_eq!(r.advertised().at.as_deref(), Some(one.as_str()));
        let two = r.commit("two");
        assert_eq!(r.send(&up(&one, &two), &r.pack(&two, &one)), Ok(()));
        assert_eq!(text(&r.gitlab, &["rev-parse", NAME]), two);
        // Already there: nothing to send.
        assert_eq!(copy_body(&up(&one, &two), &r.advertised(), b""), None);
        // A delete goes too, and only while there is a branch.
        assert_eq!(r.send(&up(&two, ZERO), b""), Ok(()));
        assert_eq!(r.advertised().at, None);
        assert_eq!(copy_body(&up(&two, ZERO), &r.advertised(), b""), None);
    }

    #[test]
    fn a_rewritten_branch_moves_from_where_gitlab_has_it() {
        let r = Repos::new("force");
        let main = text(&r.work, &["rev-parse", "HEAD"]);
        let one = r.commit("one");
        assert_eq!(r.send(&up(ZERO, &one), &r.pack(&one, &main)), Ok(()));
        git(&r.work, &["reset", "-q", "--hard", &main], b"");
        let other = r.commit("other");
        // GitHub had a head GitLab never got: the old value is GitLab's.
        let u = up(&"9".repeat(40), &other);
        assert_eq!(r.send(&u, &r.pack(&other, &main)), Ok(()));
        assert_eq!(text(&r.gitlab, &["rev-parse", NAME]), other);
    }

    #[test]
    fn a_push_on_a_head_gitlab_missed_is_refused_not_half_taken() {
        let r = Repos::new("missed");
        let one = r.commit("one");
        let two = r.commit("two");
        // The pack holds only what GitHub lacked: `two`, on top of `one`.
        assert!(r.send(&up(&one, &two), &r.pack(&two, &one)).is_err());
        assert_eq!(r.advertised().at, None);
        let said = missed(BRANCH, &two, "why");
        assert!(said[1].contains(&format!("/git/copy/claude/x.git +{two}:{NAME}")));
        // The report keeps 300 characters a line: the command must fit.
        let long = missed(&format!("claude/{}", "b".repeat(60)), &two, "why");
        assert!(long[1].len() <= 300, "{}", long[1].len());
    }

    #[test]
    fn a_merge_of_main_needs_the_head_before_it() {
        // GitLab checks objects on the way in, and unpacks with index-pack.
        let r = Repos::new("merge");
        for (k, v) in [
            ("receive.fsckObjects", "true"),
            ("receive.unpackLimit", "1"),
        ] {
            git(&r.gitlab, &["config", k, v], b"");
        }
        let main = text(&r.work, &["rev-parse", "HEAD"]);
        git(&r.work, &["checkout", "-q", "-b", "x"], b"");
        let one = r.commit("one");
        git(&r.work, &["checkout", "-q", "main"], b"");
        let main2 = r.commit("main2");
        let to = r.gitlab.to_string_lossy().to_string();
        git(&r.work, &["push", "-q", &to, "main"], b"");
        git(&r.work, &["checkout", "-q", "x"], b"");
        git(&r.work, &["merge", "-q", "-m", "merge main", "main"], b"");
        let merge = text(&r.work, &["rev-parse", "HEAD"]);
        let pack = r.pack(&merge, &format!("{one}\n^{main2}"));
        let why = r.send(&up(&one, &merge), &pack).err().unwrap_or_default();
        assert!(why.contains("never got a commit"), "{why}");
        // With the head before it there, the same pack is taken.
        assert_eq!(r.send(&up(ZERO, &one), &r.pack(&one, &main)), Ok(()));
        assert_eq!(r.send(&up(&one, &merge), &pack), Ok(()));
        assert_eq!(r.advertised().at.as_deref(), Some(merge.as_str()));
    }

    #[test]
    fn unreadable_answers_are_errors() {
        assert!(read_advertisement(b"", BRANCH).is_err());
        assert!(read_advertisement(b"<html>", BRANCH).is_err());
        assert!(read_advertisement(b"00ffshort", BRANCH).is_err());
        assert!(read_advertisement(b"0002", BRANCH).is_err());
        assert!(read_report(b"").is_err());
        assert!(read_report(b"0000").is_err());
        let mut ng = pkt(b"unpack ok\n");
        ng.extend(pkt(b"ng refs/heads/claude/x hook declined\n"));
        assert_eq!(
            read_report(&ng),
            Err("GitLab refused refs/heads/claude/x hook declined".to_string())
        );
    }

    #[test]
    fn the_copy_url_takes_claude_branches_only() {
        assert_eq!(
            route("POST", "/git/copy/claude/x.git/git-receive-pack", None),
            crate::git_relay::route("POST", "/git/push/claude/x.git/git-receive-pack", None)
        );
        assert!(route("POST", "/git/copy/claude/x.git/git-receive-pack", None).is_some());
        for bad in [
            "/git/copy/main.git/git-receive-pack",
            "/git/copy/monorepo.git/git-receive-pack",
            "/git/push/claude/x.git/git-receive-pack",
        ] {
            assert_eq!(route("POST", bad, None), None, "{bad}");
        }
    }

    #[test]
    fn only_githubs_head_can_be_copied() {
        let (a, b) = ("1".repeat(40), "2".repeat(40));
        let body = |new: &str, name: &str| {
            let mut v = pkt(format!("{ZERO} {new} {name}\0report-status").as_bytes());
            v.extend_from_slice(b"0000");
            v
        };
        assert_eq!(check_copy(BRANCH, &body(&a, NAME), Some(&a)), Ok(()));
        assert!(check_copy(BRANCH, &body(&b, NAME), Some(&a)).is_err());
        assert!(check_copy(BRANCH, &body(&a, NAME), None).is_err());
        assert!(check_copy(BRANCH, &body(ZERO, NAME), Some(&a)).is_err());
        assert!(check_copy(BRANCH, &body(&a, "refs/heads/main"), Some(&a)).is_err());
    }
}
