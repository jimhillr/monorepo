//! Git's smart-HTTP push, by hand: object IDs, a pack and the
//! `git-receive-pack` request and report.
//!
//! The coordinator lands one commit on GitHub and GitLab by sending the same
//! bytes to each forge's `git-receive-pack`, with no git binary and no CI
//! runner (forge decision 0007). This module is pure: it builds the request
//! body and reads the answer, and the Worker glue sends it. A commit whose
//! tree the forge already has needs a pack of one object, which both forges
//! accepted in the 2026-11-30 test push (SHA `27e77f5` on both).
//!
//! The pack's zlib streams use stored (uncompressed) deflate blocks: they
//! cost almost no CPU, which matters on Workers Free, and the packs are a few
//! kilobytes.

use sha1::{Digest, Sha1};
use std::fmt;

/// A git object ID (SHA-1).
pub type Id = [u8; 20];

/// The all-zero ID, which a ref update uses for "no ref".
pub const ZERO: Id = [0; 20];

/// The largest payload one pkt-line can carry (65520 minus the 4-byte length).
const MAX_PKT: usize = 65516;

/// The largest stored deflate block.
const MAX_STORED: usize = 65535;

/// A git object's type, numbered as in a pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Commit = 1,
    Tree = 2,
    Blob = 3,
    Tag = 4,
}

impl Kind {
    /// The name git hashes into the object's header.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Kind::Commit => "commit",
            Kind::Tree => "tree",
            Kind::Blob => "blob",
            Kind::Tag => "tag",
        }
    }
}

/// One loose object: its type and its bytes, without git's header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub kind: Kind,
    pub data: Vec<u8>,
}

impl Object {
    /// The object's ID, as `git hash-object` gives it.
    #[must_use]
    pub fn id(&self) -> Id {
        object_id(self.kind, &self.data)
    }
}

/// The ID git gives `data` stored as a `kind` object.
#[must_use]
pub fn object_id(kind: Kind, data: &[u8]) -> Id {
    let mut h = Sha1::new();
    h.update(kind.name().as_bytes());
    h.update(b" ");
    h.update(data.len().to_string().as_bytes());
    h.update([0]);
    h.update(data);
    h.finalize().into()
}

/// An ID as 40 lowercase hex digits.
#[must_use]
pub fn hex(id: &Id) -> String {
    use fmt::Write;
    id.iter().fold(String::with_capacity(40), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Reads 40 hex digits as an ID.
///
/// # Errors
///
/// `WireError::BadId` when `s` isn't 40 hex digits.
pub fn parse_id(s: &str) -> Result<Id, WireError> {
    let bytes = s.as_bytes();
    if bytes.len() != 40 {
        return Err(WireError::BadId(s.to_string()));
    }
    let mut id = ZERO;
    for (i, pair) in bytes.chunks(2).enumerate() {
        let digits = std::str::from_utf8(pair).map_err(|_| WireError::BadId(s.to_string()))?;
        id[i] = u8::from_str_radix(digits, 16).map_err(|_| WireError::BadId(s.to_string()))?;
    }
    Ok(id)
}

/// What can go wrong building a request or reading a report.
#[derive(Debug, PartialEq, Eq)]
pub enum WireError {
    /// A line is longer than one pkt-line can carry.
    TooLong(usize),
    /// Not a 40-digit hex object ID.
    BadId(String),
    /// A ref name that git would refuse, or that would break the line.
    BadRef(String),
    /// A push with no ref updates.
    NoUpdates,
    /// The forge's answer isn't a receive-pack report.
    BadReport(String),
    /// The forge's fetch answer isn't a pack we can read, or the forge said why
    /// not.
    BadFetch(String),
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WireError::TooLong(n) => write!(f, "pkt-line payload of {n} bytes is over {MAX_PKT}"),
            WireError::BadId(s) => write!(f, "not an object ID: {s:?}"),
            WireError::BadRef(s) => write!(f, "bad ref name: {s:?}"),
            WireError::NoUpdates => write!(f, "a push needs at least one ref update"),
            WireError::BadReport(s) => write!(f, "not a receive-pack report: {s}"),
            WireError::BadFetch(s) => write!(f, "fetch failed: {s}"),
        }
    }
}

impl std::error::Error for WireError {}

/// One pkt-line: four hex digits of length (counting themselves), then the
/// payload.
///
/// # Errors
///
/// `WireError::TooLong` when the payload is over 65516 bytes.
pub fn pkt_line(payload: &[u8]) -> Result<Vec<u8>, WireError> {
    if payload.len() > MAX_PKT {
        return Err(WireError::TooLong(payload.len()));
    }
    let mut out = format!("{:04x}", payload.len() + 4).into_bytes();
    out.extend_from_slice(payload);
    Ok(out)
}

/// The flush packet that ends a list of pkt-lines.
pub const FLUSH: &[u8] = b"0000";

/// The pack git sends after the ref updates: version 2, each object as a
/// type-and-size header and a zlib stream, then the SHA-1 of all of it.
#[must_use]
pub fn pack(objects: &[Object]) -> Vec<u8> {
    let mut out = Vec::with_capacity(32 + objects.iter().map(|o| o.data.len() + 32).sum::<usize>());
    out.extend_from_slice(b"PACK");
    out.extend_from_slice(&2u32.to_be_bytes());
    // A pack of more than u32::MAX objects can't be pushed anyway.
    out.extend_from_slice(
        &u32::try_from(objects.len())
            .unwrap_or(u32::MAX)
            .to_be_bytes(),
    );
    for object in objects {
        object_header(&mut out, object.kind, object.data.len());
        zlib_stored(&mut out, &object.data);
    }
    let trailer: Id = Sha1::digest(&out).into();
    out.extend_from_slice(&trailer);
    out
}

/// A pack entry's header: 3 bits of type and the size, 7 bits at a time,
/// low bits first, the high bit set while more follow (4 bits in the first
/// byte).
fn object_header(out: &mut Vec<u8>, kind: Kind, size: usize) {
    // Only the low 4 bits are kept, so the truncation is the point.
    #[allow(clippy::cast_possible_truncation)]
    let mut byte = ((kind as u8) << 4) | (size & 0x0f) as u8;
    let mut rest = size >> 4;
    while rest > 0 {
        out.push(byte | 0x80);
        #[allow(clippy::cast_possible_truncation)]
        {
            byte = (rest & 0x7f) as u8;
        }
        rest >>= 7;
    }
    out.push(byte);
}

/// A zlib stream of stored deflate blocks, with its Adler-32 check.
fn zlib_stored(out: &mut Vec<u8>, data: &[u8]) {
    // CMF 0x78 (deflate, 32K window), FLG 0x01 (fastest, header check ok).
    out.extend_from_slice(&[0x78, 0x01]);
    let mut blocks = data.chunks(MAX_STORED).peekable();
    if blocks.peek().is_none() {
        // An empty object is one empty final block.
        out.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
    }
    while let Some(block) = blocks.next() {
        let last = blocks.peek().is_none();
        out.push(u8::from(last));
        // Each block is at most 65535 bytes.
        let len = u16::try_from(block.len()).unwrap_or(u16::MAX);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(block);
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let (mut a, mut b) = (1u32, 0u32);
    // 5552 is the most bytes that can be summed before b can overflow.
    for chunk in data.chunks(5552) {
        for &byte in chunk {
            a += u32::from(byte);
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    (b << 16) | a
}

/// One ref change in a push: move `name` from `old` to `new`. `old` is a
/// compare-and-swap: the forge refuses the update if the ref isn't there.
/// `ZERO` as `old` creates the ref, and as `new` deletes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    pub old: Id,
    pub new: Id,
    pub name: String,
}

/// The body of a POST to `<repo>.git/git-receive-pack`.
///
/// The first line carries the capabilities: `report-status`, so the forge
/// says what happened to each ref, `delete-refs` when a ref is deleted, and
/// `atomic` when there is more than one update, so the forge takes all of
/// them or none, and the agent. `side-band-64k`, so the forge's own messages come back
/// beside the report: GitHub names the rule behind "push declined due to
/// repository rule violations" only there (2026-12-08, #1193).
/// The pack is left out when every update is a delete, as git does.
///
/// # Errors
///
/// `WireError::NoUpdates` with no updates, `WireError::BadRef` for a ref
/// name that isn't under `refs/` or holds a space, control character or
/// `..`, and `WireError::TooLong` for a line too long for a pkt-line.
pub fn push_request(
    updates: &[Update],
    objects: &[Object],
    agent: &str,
) -> Result<Vec<u8>, WireError> {
    if updates.is_empty() {
        return Err(WireError::NoUpdates);
    }
    let deletes = updates.iter().any(|u| u.new == ZERO);
    let mut out = Vec::new();
    for (i, u) in updates.iter().enumerate() {
        check_ref(&u.name)?;
        let mut line = format!("{} {} {}", hex(&u.old), hex(&u.new), u.name).into_bytes();
        if i == 0 {
            line.push(0);
            line.extend_from_slice(b"report-status side-band-64k");
            if deletes {
                line.extend_from_slice(b" delete-refs");
            }
            if updates.len() > 1 {
                line.extend_from_slice(b" atomic");
            }
            line.extend_from_slice(b" agent=");
            line.extend_from_slice(agent.as_bytes());
        }
        line.push(b'\n');
        out.extend(pkt_line(&line)?);
    }
    out.extend_from_slice(FLUSH);
    if updates.iter().any(|u| u.new != ZERO) {
        out.extend(pack(objects));
    }
    Ok(out)
}

fn check_ref(name: &str) -> Result<(), WireError> {
    let bad = !name.starts_with("refs/")
        || name.ends_with('/')
        || name.to_ascii_lowercase().ends_with(".lock")
        || name.contains("..")
        || name.contains("//")
        || name
            .bytes()
            .any(|b| b <= b' ' || b == 0x7f || b"~^:?*[\\".contains(&b));
    if bad {
        Err(WireError::BadRef(name.to_string()))
    } else {
        Ok(())
    }
}

/// What the forge did with the pack and each ref.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    /// `Ok` when the pack unpacked, otherwise the forge's reason.
    pub unpack: Result<(), String>,
    /// Each ref the forge named, with `Ok` or its reason for refusing.
    pub refs: Vec<(String, Result<(), String>)>,
    /// What the forge said on the side band (`remote:` lines), for logs.
    pub messages: Vec<String>,
}

impl Report {
    /// Whether the pack unpacked and every one of `updates` was taken.
    #[must_use]
    pub fn all_ok(&self, updates: &[Update]) -> bool {
        self.unpack.is_ok()
            && updates.iter().all(|u| {
                self.refs
                    .iter()
                    .any(|(name, r)| *name == u.name && r.is_ok())
            })
    }

    /// The first refusal, for logs: the unpack error or a ref's reason.
    #[must_use]
    pub fn refusal(&self) -> Option<String> {
        if let Err(e) = &self.unpack {
            return Some(format!("unpack {e}"));
        }
        self.refs
            .iter()
            .find_map(|(name, r)| r.as_ref().err().map(|e| format!("{name}: {e}")))
    }

    /// The forge's side-band messages on one line, for logs: GitHub puts
    /// the rule behind a declined push here (`GH013: ... - Changes must be
    /// made through a pull request`). Empty when it said nothing.
    #[must_use]
    pub fn said(&self) -> String {
        let text = self
            .messages
            .iter()
            .flat_map(|m| m.lines())
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join(" | ");
        text.chars().take(600).collect()
    }
}

/// Splits a side-band answer: band 1 carries the report as pkt-lines of
/// its own, band 2 the forge's messages, band 3 a fatal error. `None` when
/// the answer isn't side-band framed (a forge that ignored the capability
/// or refused outright), so it is read as a plain report.
fn demux(body: &[u8]) -> Result<(Option<Vec<u8>>, Vec<String>), WireError> {
    let framed = body.len() > 4 && matches!(body[4], 1..=3);
    if !framed {
        return Ok((None, vec![]));
    }
    let mut report = Vec::new();
    let mut messages = Vec::new();
    let mut rest = body;
    while let Some(len) = rest.get(..4) {
        let len = std::str::from_utf8(len)
            .ok()
            .and_then(|s| usize::from_str_radix(s, 16).ok())
            .ok_or_else(|| bad_report(body, "bad side-band length"))?;
        if len == 0 {
            break;
        }
        let line = rest
            .get(4..len)
            .filter(|_| len > 4)
            .ok_or_else(|| bad_report(body, "short side-band line"))?;
        rest = &rest[len..];
        match line[0] {
            1 => report.extend_from_slice(&line[1..]),
            2 => messages.push(String::from_utf8_lossy(&line[1..]).into_owned()),
            3 => {
                return Err(bad_report(
                    &line[1..],
                    "the forge sent a fatal error on the side band",
                ));
            }
            _ => return Err(bad_report(body, "unknown side band")),
        }
    }
    Ok((Some(report), messages))
}

/// Reads a `report-status` answer: `unpack ok`, then `ok <ref>` or
/// `ng <ref> <reason>` per ref, then a flush. Anything after the first flush
/// is ignored (GitHub sends a second one).
///
/// # Errors
///
/// `WireError::BadReport` when the body isn't pkt-lines or has no unpack
/// line. A forge that refuses a push outright (403 and plain text, such as
/// GitHub's "branch deletion is not allowed") lands here too.
pub fn parse_report(body: &[u8]) -> Result<Report, WireError> {
    let (inner, messages) = demux(body)?;
    let body = inner.as_deref().unwrap_or(body);
    let mut unpack = None;
    let mut refs = Vec::new();
    let mut rest = body;
    loop {
        let Some(len) = rest.get(..4) else {
            return Err(bad_report(body, "ended before the flush"));
        };
        let len = std::str::from_utf8(len)
            .ok()
            .and_then(|s| usize::from_str_radix(s, 16).ok())
            .ok_or_else(|| bad_report(body, "bad pkt-line length"))?;
        if len == 0 {
            break;
        }
        let line = rest
            .get(4..len)
            .filter(|_| len >= 4)
            .ok_or_else(|| bad_report(body, "short pkt-line"))?;
        rest = &rest[len..];
        let line = String::from_utf8_lossy(line);
        let line = line.trim_end_matches('\n');
        if let Some(status) = line.strip_prefix("unpack ") {
            unpack = Some(if status == "ok" {
                Ok(())
            } else {
                Err(status.to_string())
            });
        } else if let Some(name) = line.strip_prefix("ok ") {
            refs.push((name.to_string(), Ok(())));
        } else if let Some(ng) = line.strip_prefix("ng ") {
            let (name, why) = ng.split_once(' ').unwrap_or((ng, "refused"));
            refs.push((name.to_string(), Err(why.to_string())));
        } else {
            return Err(bad_report(body, "unknown status line"));
        }
    }
    let unpack = unpack.ok_or_else(|| bad_report(body, "no unpack line"))?;
    Ok(Report {
        unpack,
        refs,
        messages,
    })
}

/// Reads a ref advertisement (`GET <repo>.git/info/refs?service=git-receive-pack`):
/// a `# service=` line and a flush, then `<id> <ref>` lines (the first with
/// capabilities after a NUL) and a flush. Gives each ref's ID.
///
/// # Errors
///
/// `WireError::BadReport` when the body isn't such an advertisement.
pub fn parse_advertisement(body: &[u8]) -> Result<Vec<(String, Id)>, WireError> {
    let bad = |why: &str| bad_report(body, why);
    let mut rest = body;
    let mut refs = vec![];
    let mut flushes = 0;
    while flushes < 2 {
        let len = rest
            .get(..4)
            .and_then(|l| std::str::from_utf8(l).ok())
            .and_then(|s| usize::from_str_radix(s, 16).ok())
            .ok_or_else(|| bad("bad pkt-line length"))?;
        if len == 0 {
            flushes += 1;
            rest = &rest[4..];
            continue;
        }
        let line = rest
            .get(4..len)
            .filter(|_| len >= 4)
            .ok_or_else(|| bad("short pkt-line"))?;
        rest = &rest[len..];
        let line = line.split(|b| *b == 0).next().unwrap_or_default();
        let line = String::from_utf8_lossy(line);
        let line = line.trim_end_matches('\n');
        if line.starts_with("# service=") {
            continue;
        }
        let (id, name) = line.split_once(' ').ok_or_else(|| bad("bad ref line"))?;
        if name != "capabilities^{}" {
            refs.push((name.to_string(), parse_id(id)?));
        }
    }
    Ok(refs)
}

fn bad_report(body: &[u8], why: &str) -> WireError {
    let start: String = String::from_utf8_lossy(&body[..body.len().min(80)]).into_owned();
    WireError::BadReport(format!("{why}: {start:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The commit both forges accepted in the 2026-11-30 test push.
    const TEST_COMMIT: &str = "tree d2af11f7adf3b490a0b55100b9d931094e57ad55\n\
        parent d6df0a28abea92f8469aa84f43f649386d678d67\n\
        author Claude <noreply@anthropic.com> 1764464400 +0000\n\
        committer Claude <noreply@anthropic.com> 1764464400 +0000\n\
        \n\
        forge: gate push test (decision 0007), safe to delete\n";

    fn commit() -> Object {
        Object {
            kind: Kind::Commit,
            data: TEST_COMMIT.as_bytes().to_vec(),
        }
    }

    #[test]
    fn ids_match_git() {
        assert_eq!(
            hex(&object_id(Kind::Blob, b"")),
            "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
        );
        assert_eq!(
            hex(&object_id(Kind::Tree, b"")),
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
        );
        assert_eq!(
            hex(&commit().id()),
            "27e77f5f4566e2d8c90669e4f5f355f754d7212b"
        );
    }

    #[test]
    fn ids_round_trip() {
        let id = commit().id();
        assert_eq!(parse_id(&hex(&id)), Ok(id));
        assert!(parse_id("27e77f5").is_err());
        assert!(parse_id(&"g".repeat(40)).is_err());
    }

    #[test]
    fn pkt_lines() {
        assert_eq!(pkt_line(b"a\n").unwrap(), b"0006a\n");
        assert_eq!(pkt_line(&vec![0; MAX_PKT]).unwrap().len(), 65520);
        assert_eq!(
            pkt_line(&vec![0; MAX_PKT + 1]),
            Err(WireError::TooLong(MAX_PKT + 1))
        );
    }

    #[test]
    fn adler32_known_values() {
        assert_eq!(adler32(b""), 1);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        // Long input exercises the modulo.
        let long = vec![0xff; 100_000];
        let (mut a, mut b) = (1u64, 0u64);
        for &x in &long {
            a = (a + u64::from(x)) % 65521;
            b = (b + a) % 65521;
        }
        assert_eq!(u64::from(adler32(&long)), (b << 16) | a);
    }

    #[test]
    fn headers_encode_type_and_size() {
        let mut out = Vec::new();
        object_header(&mut out, Kind::Commit, 15);
        assert_eq!(out, [0x1f]);
        out.clear();
        object_header(&mut out, Kind::Commit, 16);
        assert_eq!(out, [0x90, 0x01]);
        out.clear();
        object_header(&mut out, Kind::Blob, 100_000);
        // 100000 = 0x186a0: low 4 bits 0, then 0x186a0 >> 4 = 0x186a.
        assert_eq!(out, [0xb0, 0xea, 0x30]);
    }

    #[test]
    fn stored_blocks_split_at_64k() {
        let mut out = Vec::new();
        zlib_stored(&mut out, &vec![7; MAX_STORED + 1]);
        // Header, two blocks with 5-byte headers, the data, the check.
        assert_eq!(out.len(), 2 + 5 + MAX_STORED + 5 + 1 + 4);
        assert_eq!(out[2], 0x00, "first block isn't final");
        assert_eq!(out[2 + 5 + MAX_STORED], 0x01, "second block is final");
        let mut empty = Vec::new();
        zlib_stored(&mut empty, b"");
        assert_eq!(
            empty,
            [0x78, 0x01, 0x01, 0x00, 0x00, 0xff, 0xff, 0, 0, 0, 1]
        );
    }

    #[test]
    fn pack_has_header_and_trailer() {
        let p = pack(&[commit()]);
        assert_eq!(&p[..12], b"PACK\0\0\0\x02\0\0\0\x01");
        let (body, trailer) = p.split_at(p.len() - 20);
        assert_eq!(trailer, Sha1::digest(body).as_slice());
    }

    /// Real git reads the pack and finds the same objects. Skipped where
    /// git isn't installed.
    #[test]
    fn git_indexes_the_pack() {
        use std::process::{Command, Stdio};
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("jimhillr-wire-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let big = Object {
            kind: Kind::Blob,
            data: (0..200_000u32).map(|i| (i % 251) as u8).collect(),
        };
        let empty = Object {
            kind: Kind::Blob,
            data: Vec::new(),
        };
        let objects = [commit(), big.clone(), empty.clone()];
        let path = dir.join("test.pack");
        std::fs::write(&path, pack(&objects)).unwrap();
        let out = Command::new("git")
            .args(["index-pack", "-v"])
            .arg(&path)
            .current_dir(&dir)
            .stderr(Stdio::null())
            .output()
            .unwrap();
        assert!(out.status.success(), "git index-pack refused the pack");
        let listed = Command::new("git")
            .args(["verify-pack", "-v"])
            .arg(dir.join("test.idx"))
            .output()
            .unwrap();
        let listed = String::from_utf8_lossy(&listed.stdout);
        for object in &objects {
            assert!(
                listed.contains(&hex(&object.id())),
                "{} missing",
                hex(&object.id())
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn create(name: &str) -> Update {
        Update {
            old: ZERO,
            new: commit().id(),
            name: name.to_string(),
        }
    }

    #[test]
    fn push_request_matches_the_test_push() {
        let name = "refs/heads/claude/project-thread-mhi3td-gate-push-test";
        let body = push_request(&[create(name)], &[commit()], "jimhillr-gate-test").unwrap();
        let first = format!(
            "0000000000000000000000000000000000000000 27e77f5f4566e2d8c90669e4f5f355f754d7212b {name}\0report-status side-band-64k agent=jimhillr-gate-test\n"
        );
        let mut want = pkt_line(first.as_bytes()).unwrap();
        want.extend_from_slice(FLUSH);
        want.extend(pack(&[commit()]));
        assert_eq!(body, want);
    }

    #[test]
    fn deletes_send_no_pack() {
        let del = Update {
            old: commit().id(),
            new: ZERO,
            name: "refs/heads/x".into(),
        };
        let body = push_request(&[del], &[], "a").unwrap();
        assert!(body.ends_with(b"delete-refs agent=a\n0000"));
        assert!(!String::from_utf8_lossy(&body).contains("atomic"));
    }

    #[test]
    fn later_lines_carry_no_capabilities() {
        let body = push_request(
            &[create("refs/heads/a"), create("refs/heads/b")],
            &[commit()],
            "a",
        )
        .unwrap();
        let text = String::from_utf8_lossy(&body);
        assert_eq!(text.matches("report-status").count(), 1);
        assert_eq!(text.matches(" atomic").count(), 1, "two refs: all or none");
        assert!(text.contains(" refs/heads/b\n0000PACK"));
    }

    #[test]
    fn bad_requests_are_refused() {
        assert_eq!(push_request(&[], &[], "a"), Err(WireError::NoUpdates));
        for name in [
            "main",
            "refs/heads/a b",
            "refs/heads/a..b",
            "refs/heads/a.lock",
            "refs/heads/",
            "refs/heads/a\nb",
        ] {
            assert_eq!(
                push_request(&[create(name)], &[], "a"),
                Err(WireError::BadRef(name.into())),
                "{name:?}"
            );
        }
    }

    #[test]
    fn reads_both_forges_reports() {
        let name = "refs/heads/claude/project-thread-mhi3td-gate-push-test";
        let gitlab = format!("000eunpack ok\n003eok {name}\n0000");
        let github = format!("{gitlab}0000");
        for body in [gitlab, github] {
            let r = parse_report(body.as_bytes()).unwrap();
            assert_eq!(r.unpack, Ok(()));
            assert!(r.all_ok(&[create(name)]));
            assert_eq!(r.refusal(), None);
        }
    }

    fn report(lines: &[&str]) -> Vec<u8> {
        let mut out: Vec<u8> = lines
            .iter()
            .flat_map(|l| pkt_line(l.as_bytes()).unwrap())
            .collect();
        out.extend_from_slice(FLUSH);
        out
    }

    #[test]
    fn reads_refusals() {
        let body = report(&["unpack ok\n", "ng refs/heads/main fetch first\n"]);
        let r = parse_report(&body).unwrap();
        assert!(!r.all_ok(&[create("refs/heads/main")]));
        assert_eq!(r.refusal().as_deref(), Some("refs/heads/main: fetch first"));
        let r = parse_report(&report(&["unpack index-pack failed\n"])).unwrap();
        assert_eq!(r.refusal().as_deref(), Some("unpack index-pack failed"));
        // A ref the forge didn't mention isn't taken.
        let r = parse_report(b"000eunpack ok\n0000").unwrap();
        assert!(!r.all_ok(&[create("refs/heads/main")]));
    }

    #[test]
    fn reads_a_side_band_report_and_the_forges_reason() {
        // GitHub's answer to a push a ruleset declines (2026-12-08, #1193):
        // the report on band 1, the rule on band 2.
        let inner = report(&[
            "unpack ok\n",
            "ng refs/heads/main push declined due to repository rule violations\n",
        ]);
        let mut body = Vec::new();
        let mut band = |n: u8, data: &[u8]| {
            let mut line = vec![n];
            line.extend_from_slice(data);
            body.extend(pkt_line(&line).unwrap());
        };
        band(
            2,
            b"error: GH013: Repository rule violations found for refs/heads/main.\n",
        );
        band(2, b"- Changes must be made through a pull request.\n");
        band(1, &inner);
        body.extend_from_slice(FLUSH);
        let r = parse_report(&body).unwrap();
        assert!(!r.all_ok(&[create("refs/heads/main")]));
        assert_eq!(
            r.refusal().as_deref(),
            Some("refs/heads/main: push declined due to repository rule violations")
        );
        assert_eq!(
            r.said(),
            "error: GH013: Repository rule violations found for refs/heads/main. | - Changes must be made through a pull request."
        );
        // A fatal error on band 3 is no report.
        let mut fatal = pkt_line(b"\x03fatal: out of memory\n").unwrap();
        fatal.extend_from_slice(FLUSH);
        assert!(parse_report(&fatal).is_err());
    }

    #[test]
    fn rejects_what_isnt_a_report() {
        for body in [
            &b"ERR branch deletion is not allowed\n"[..],
            b"",
            b"000eunpack ok\n",
            b"0010hello world\n0000",
            b"0000",
        ] {
            assert!(
                matches!(parse_report(body), Err(WireError::BadReport(_))),
                "{:?}",
                String::from_utf8_lossy(body)
            );
        }
    }
}

#[cfg(test)]
mod advertisement_tests {
    use super::*;

    #[test]
    fn reads_refs_from_an_advertisement() {
        let mut body = pkt_line(b"# service=git-receive-pack\n").unwrap();
        body.extend_from_slice(FLUSH);
        body.extend(
            pkt_line(b"d6df0a28abea92f8469aa84f43f649386d678d67 refs/heads/main\0report-status delete-refs agent=git/github\n")
                .unwrap(),
        );
        body.extend(pkt_line(b"27e77f5f4566e2d8c90669e4f5f355f754d7212b refs/heads/x\n").unwrap());
        body.extend_from_slice(FLUSH);
        let refs = parse_advertisement(&body).unwrap();
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0].0, "refs/heads/main");
        assert_eq!(hex(&refs[0].1), "d6df0a28abea92f8469aa84f43f649386d678d67");
        // An empty repository advertises only capabilities.
        let mut empty = pkt_line(b"# service=git-receive-pack\n").unwrap();
        empty.extend_from_slice(FLUSH);
        empty.extend(
            pkt_line(b"0000000000000000000000000000000000000000 capabilities^{}\0report-status\n")
                .unwrap(),
        );
        empty.extend_from_slice(FLUSH);
        assert!(parse_advertisement(&empty).unwrap().is_empty());
        assert!(parse_advertisement(b"<html>").is_err());
        assert!(parse_advertisement(b"0000").is_err());
    }
}
