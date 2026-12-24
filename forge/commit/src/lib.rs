//! The gate's deterministic commit (forge decision 0007).
//!
//! A git commit's SHA is the SHA-1 of its object bytes, and those bytes are
//! fixed by the tree, the parents, the author and committer lines and the
//! message. Whoever builds them from the same lease, `chores land` on a
//! runner or the merger Worker pushing over smart-HTTP, gets the same
//! commit and the same SHA. This crate is the one place those bytes are
//! written, so the two can't drift.
//!
//! It has no process, git or network calls and builds for `wasm32`.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write as _};

use sha1::{Digest, Sha1};

pub mod sign;

/// A person line's time: seconds since the epoch and the zone offset in
/// minutes east of UTC, as git stores them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    pub seconds: i64,
    pub offset_minutes: i32,
}

/// An author or committer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub email: String,
    pub when: When,
}

/// Every field of a commit object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    /// The tree's SHA, 40 lowercase hex characters.
    pub tree: String,
    /// The parents' SHAs, in order.
    pub parents: Vec<String>,
    pub author: Person,
    pub committer: Person,
    /// The full message, written exactly as given (git commit-tree -F does
    /// the same). It should end in a newline.
    pub message: String,
}

/// Why a commit can't be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A tree or parent isn't 40 lowercase hex characters.
    BadSha(String),
    /// A name or email holds `<`, `>` or a newline, which git can't store.
    BadPerson(String),
    /// A date isn't RFC 3339 in whole seconds.
    BadDate(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadSha(s) => write!(f, "not a full lowercase SHA: {s:?}"),
            Error::BadPerson(s) => write!(f, "a name or email git can't store: {s:?}"),
            Error::BadDate(s) => write!(f, "not an RFC 3339 date in whole seconds: {s:?}"),
        }
    }
}

impl core::error::Error for Error {}

fn check_sha(s: &str) -> Result<(), Error> {
    if s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        Ok(())
    } else {
        Err(Error::BadSha(s.into()))
    }
}

fn person_line(role: &str, p: &Person) -> Result<String, Error> {
    for part in [&p.name, &p.email] {
        if part.contains(['<', '>', '\n']) {
            return Err(Error::BadPerson(part.clone()));
        }
    }
    let sign = if p.when.offset_minutes < 0 { '-' } else { '+' };
    let off = p.when.offset_minutes.unsigned_abs();
    Ok(format!(
        "{role} {} <{}> {} {sign}{:02}{:02}\n",
        p.name,
        p.email,
        p.when.seconds,
        off / 60,
        off % 60
    ))
}

/// The commit object's body (without git's `commit <len>\0` header), as
/// git writes it.
///
/// # Errors
///
/// A tree or parent that isn't a full lowercase SHA, or a name or email
/// with `<`, `>` or a newline.
pub fn commit_bytes(c: &Commit) -> Result<Vec<u8>, Error> {
    check_sha(&c.tree)?;
    let mut out = format!("tree {}\n", c.tree);
    for p in &c.parents {
        check_sha(p)?;
        let _ = writeln!(out, "parent {p}");
    }
    out.push_str(&person_line("author", &c.author)?);
    out.push_str(&person_line("committer", &c.committer)?);
    out.push('\n');
    out.push_str(&c.message);
    Ok(out.into_bytes())
}

/// The commit `body` with `signature` (its armored text) in a `gpgsig`
/// header, where `git commit -S` puts it: last, before the message. What the
/// signature covers is `body` itself.
///
/// `None` when `body` has no message part.
#[must_use]
pub fn with_signature(body: &[u8], signature: &str) -> Option<Vec<u8>> {
    let end = body.windows(2).position(|w| w == b"\n\n")? + 1;
    let mut out = Vec::with_capacity(body.len() + signature.len() + 32);
    out.extend_from_slice(&body[..end]);
    out.extend_from_slice(b"gpgsig");
    for line in signature.trim_end().split('\n') {
        out.push(b' ');
        out.extend_from_slice(line.as_bytes());
        out.push(b'\n');
    }
    out.extend_from_slice(&body[end..]);
    Some(out)
}

/// The SHA-1 of a git object of `kind` (`commit`, `tree`, `blob`) with this
/// body, as raw bytes.
#[must_use]
pub fn object_sha(kind: &str, body: &[u8]) -> [u8; 20] {
    let mut h = Sha1::new();
    h.update(format!("{kind} {}\0", body.len()).as_bytes());
    h.update(body);
    h.finalize().into()
}

/// Lowercase hex of a SHA.
#[must_use]
pub fn hex(sha: &[u8; 20]) -> String {
    let mut s = String::with_capacity(40);
    for b in sha {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// The commit's bytes and its SHA in hex.
///
/// # Errors
///
/// As [`commit_bytes`].
pub fn commit(c: &Commit) -> Result<(Vec<u8>, String), Error> {
    let body = commit_bytes(c)?;
    let sha = hex(&object_sha("commit", &body));
    Ok((body, sha))
}

fn num(s: &str, at: usize, len: usize) -> Option<i64> {
    let part = s.get(at..at + len)?;
    if !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

/// Days from 1970-01-01 to a civil date (Howard Hinnant's algorithm).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Read a lease date: RFC 3339 in whole seconds, `Z` or `+hh:mm`, such as
/// `2026-11-29T19:14:38Z`. The offset is kept, as git keeps it.
///
/// # Errors
///
/// Anything else, including fractional seconds.
pub fn parse_date(s: &str) -> Result<When, Error> {
    let bad = || Error::BadDate(s.into());
    let b = s.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || !matches!(b[10], b'T' | b't')
        || b[13] != b':'
        || b[16] != b':'
    {
        return Err(bad());
    }
    let (year, month, day) = (
        num(s, 0, 4).ok_or_else(bad)?,
        num(s, 5, 2).ok_or_else(bad)?,
        num(s, 8, 2).ok_or_else(bad)?,
    );
    let (hour, minute, second) = (
        num(s, 11, 2).ok_or_else(bad)?,
        num(s, 14, 2).ok_or_else(bad)?,
        num(s, 17, 2).ok_or_else(bad)?,
    );
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return Err(bad());
    }
    let offset_minutes = match &s[19..] {
        "Z" | "z" => 0,
        rest if rest.len() == 6
            && matches!(rest.as_bytes()[0], b'+' | b'-')
            && rest.as_bytes()[3] == b':' =>
        {
            let oh = num(rest, 1, 2).ok_or_else(bad)?;
            let om = num(rest, 4, 2).ok_or_else(bad)?;
            let total = i32::try_from(oh * 60 + om).map_err(|_| bad())?;
            if rest.starts_with('-') { -total } else { total }
        }
        _ => return Err(bad()),
    };
    let local = days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    Ok(When {
        seconds: local - i64::from(offset_minutes) * 60,
        offset_minutes,
    })
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use alloc::string::ToString;
    use alloc::vec;
    use std::io::Write;
    use std::process::{Command, Stdio};

    fn person(name: &str, date: &str) -> Person {
        Person {
            name: name.into(),
            email: format!("{name}@users.noreply.jimhillr.com"),
            when: parse_date(date).unwrap_or_else(|e| panic!("{e}")),
        }
    }

    fn sample(tree: &str, parents: Vec<String>, message: &str) -> Commit {
        Commit {
            tree: tree.into(),
            parents,
            author: person("jimhillr-agt", "2026-11-29T19:14:38Z"),
            committer: person("jimhillr-gate", "2026-11-29T14:15:00-05:00"),
            message: message.into(),
        }
    }

    fn git(dir: &std::path::Path, args: &[&str], env: &[(&str, &str)], stdin: &[u8]) -> String {
        let mut child = Command::new("git")
            .current_dir(dir)
            .args(args)
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        if let Some(mut i) = child.stdin.take() {
            i.write_all(stdin).unwrap_or_else(|e| panic!("{e}"));
        }
        let out = child.wait_with_output().unwrap_or_else(|e| panic!("{e}"));
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn dates() {
        assert_eq!(
            parse_date("1970-01-01T00:00:00Z"),
            Ok(When {
                seconds: 0,
                offset_minutes: 0
            })
        );
        assert_eq!(
            parse_date("2026-11-29T19:15:00Z").map(|w| w.seconds),
            Ok(1_795_979_700)
        );
        assert_eq!(
            parse_date("2026-11-29T14:15:00-05:00"),
            Ok(When {
                seconds: 1_795_979_700,
                offset_minutes: -300
            })
        );
        assert_eq!(
            parse_date("2000-02-29T12:00:00+05:30").map(|w| w.offset_minutes),
            Ok(330)
        );
        for bad in [
            "2026-11-29",
            "2026-11-29T19:15:00",
            "2026-11-29T19:15:00.5Z",
            "2026-13-01T00:00:00Z",
            "x026-11-29T19:15:00Z",
        ] {
            assert!(parse_date(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn refuses_what_git_cant_store() {
        let mut c = sample("4b825dc642cb6eb9a060e54bf8d69288fbee4904", vec![], "m\n");
        assert!(commit_bytes(&c).is_ok());
        c.tree = "4B825DC642CB6EB9A060E54BF8D69288FBEE4904".into();
        assert!(matches!(commit_bytes(&c), Err(Error::BadSha(_))));
        c.tree = "4b825dc642cb6eb9a060e54bf8d69288fbee4904".into();
        c.parents = vec!["abc".into()];
        assert!(matches!(commit_bytes(&c), Err(Error::BadSha(_))));
        c.parents = vec![];
        c.author.name = "a <b>".into();
        assert!(matches!(commit_bytes(&c), Err(Error::BadPerson(_))));
    }

    #[test]
    fn objects_hash_like_git() {
        // The empty tree's well-known ID.
        assert_eq!(
            hex(&object_sha("tree", b"")),
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
        );
        let dir = std::env::temp_dir();
        for body in [&b""[..], b"one\n", "caf\u{e9}".as_bytes()] {
            let theirs = git(&dir, &["hash-object", "--stdin"], &[], body);
            assert_eq!(hex(&object_sha("blob", body)), theirs);
        }
    }

    /// The same commit, built by git commit-tree, has the same bytes and SHA.
    #[test]
    fn matches_git_commit_tree() {
        let dir = std::env::temp_dir().join(format!("forge-commit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        git(&dir, &["init", "--quiet"], &[], b"");
        let tree = git(&dir, &["write-tree"], &[], b"");
        let messages = [
            "work (!1)\n\nApproved-by: Jim\nMR: !1\n",
            "no trailing newline",
            "unicode: caf\u{e9} \u{1f980}\n\n\n",
        ];
        let mut parents: Vec<String> = vec![];
        for message in messages {
            let c = sample(&tree, parents.clone(), message);
            let (body, sha) = commit(&c).unwrap_or_else(|e| panic!("{e}"));
            let mut args = vec![
                "-c",
                "commit.gpgsign=false",
                "commit-tree",
                tree.as_str(),
                "-F",
                "-",
            ];
            let ps: Vec<String> = parents.clone();
            for p in &ps {
                args.push("-p");
                args.push(p);
            }
            let env = [
                ("GIT_AUTHOR_NAME", "jimhillr-agt"),
                (
                    "GIT_AUTHOR_EMAIL",
                    "jimhillr-agt@users.noreply.jimhillr.com",
                ),
                ("GIT_AUTHOR_DATE", "2026-11-29T19:14:38Z"),
                ("GIT_COMMITTER_NAME", "jimhillr-gate"),
                (
                    "GIT_COMMITTER_EMAIL",
                    "jimhillr-gate@users.noreply.jimhillr.com",
                ),
                ("GIT_COMMITTER_DATE", "2026-11-29T14:15:00-05:00"),
            ];
            let theirs = git(&dir, &args, &env, message.as_bytes());
            let raw = git(&dir, &["cat-file", "commit", &theirs], &[], b"");
            assert_eq!(sha, theirs, "SHA differs from git's; git wrote:\n{raw}");
            assert_eq!(String::from_utf8_lossy(&body).trim_end(), raw);
            parents = vec![sha];
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
