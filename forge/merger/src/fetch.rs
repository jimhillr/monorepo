//! Reading objects from a forge with git's fetch (protocol v2), by hand.
//!
//! The coordinator needs a few objects to build a landing commit: the
//! approved head's commit (for its tree), and, when main has moved, the
//! trees along the changed paths (forge decision 0007). It asks either forge
//! for them by ID with `POST <repo>.git/git-upload-pack` and the header
//! `Git-Protocol: version=2`, so one client works for GitHub, GitLab and
//! later Forgejo. Both forges answered a want of a bare tree ID in the
//! 2026-11-30 test. Pure: the Worker glue sends the request.
//!
//! The request leaves out `thin-pack`, so every delta's base is in the same
//! pack.

use crate::wire::{FLUSH, Id, Kind, Object, WireError, hex, pkt_line};
use miniz_oxide::inflate::stream::{InflateState, inflate};
use miniz_oxide::{DataFormat, MZFlush, MZStatus};
use sha1::{Digest, Sha1};
use std::collections::HashMap;

/// The delimiter packet between a v2 command's capabilities and arguments.
pub const DELIM: &[u8] = b"0001";

/// The most objects one pack may hold before we stop reading: far above a
/// landing's few trees, and well under what a Worker can hold.
const MAX_OBJECTS: usize = 100_000;

/// What one fetch asks for.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Ask<'a> {
    /// Objects to send, by ID: commits, trees or blobs.
    pub wants: &'a [Id],
    /// Commits we have: the forge leaves out everything they reach.
    pub haves: &'a [Id],
    /// A partial-clone filter, such as `tree:0` (only the named objects) or
    /// `blob:none` (trees without file contents).
    pub filter: Option<&'a str>,
    /// How many commits of history to send (`deepen`).
    pub depth: Option<u32>,
}

/// The body of a protocol v2 fetch for `ask`.
///
/// # Errors
///
/// `WireError::TooLong` if the agent or filter is too long for a pkt-line.
pub fn fetch_request(ask: &Ask<'_>, agent: &str) -> Result<Vec<u8>, WireError> {
    let mut out = Vec::new();
    for line in [
        "command=fetch\n".to_string(),
        format!("agent={agent}\n"),
        "object-format=sha1\n".to_string(),
    ] {
        out.extend(pkt_line(line.as_bytes())?);
    }
    out.extend_from_slice(DELIM);
    let mut args = vec!["no-progress\n".to_string(), "ofs-delta\n".to_string()];
    if let Some(d) = ask.depth {
        args.push(format!("deepen {d}\n"));
    }
    if let Some(f) = ask.filter {
        args.push(format!("filter {f}\n"));
    }
    args.extend(ask.wants.iter().map(|w| format!("want {}\n", hex(w))));
    args.extend(ask.haves.iter().map(|h| format!("have {}\n", hex(h))));
    args.push("done\n".to_string());
    for line in args {
        out.extend(pkt_line(line.as_bytes())?);
    }
    out.extend_from_slice(FLUSH);
    Ok(out)
}

/// The pack inside a v2 fetch answer: optional sections (such as
/// `shallow-info`) ended by delimiters, then `packfile` and side-band
/// packets: band 1 is pack data, band 2 progress, band 3 a fatal error.
///
/// # Errors
///
/// `WireError::BadFetch` when the answer isn't pkt-lines, has no pack, or the
/// forge sent `ERR` or a band-3 error.
pub fn parse_fetch(body: &[u8]) -> Result<Vec<u8>, WireError> {
    let mut rest = body;
    let mut in_pack = false;
    let mut pack = Vec::new();
    loop {
        let (len, line) = next_pkt(body, rest)?;
        rest = &rest[len.max(4)..];
        let Some(line) = line else {
            if in_pack {
                return Ok(pack);
            }
            // A delimiter between sections; a flush before any pack.
            if len == 0 {
                return Err(bad_fetch(body, "no packfile section"));
            }
            continue;
        };
        if in_pack {
            match line.split_first() {
                Some((1, data)) => pack.extend_from_slice(data),
                Some((2, _)) => {}
                Some((3, why)) => {
                    return Err(WireError::BadFetch(
                        String::from_utf8_lossy(why).trim_end().to_string(),
                    ));
                }
                _ => return Err(bad_fetch(body, "bad side-band packet")),
            }
        } else if line == b"packfile\n" || line == b"packfile" {
            in_pack = true;
        } else if let Some(why) = line.strip_prefix(b"ERR ") {
            return Err(WireError::BadFetch(
                String::from_utf8_lossy(why).trim_end().to_string(),
            ));
        }
        // Other section lines (shallow-info, acknowledgments) are skipped.
    }
}

/// The next pkt-line: its length field and payload, or `None` for a flush
/// (length 0) or delimiter (length 1).
fn next_pkt<'a>(body: &[u8], rest: &'a [u8]) -> Result<(usize, Option<&'a [u8]>), WireError> {
    let len = rest
        .get(..4)
        .and_then(|l| std::str::from_utf8(l).ok())
        .and_then(|s| usize::from_str_radix(s, 16).ok())
        .ok_or_else(|| bad_fetch(body, "bad pkt-line length"))?;
    match len {
        0..=2 => Ok((len, None)),
        3 => Err(bad_fetch(body, "pkt-line length 3")),
        _ => {
            let line = rest
                .get(4..len)
                .ok_or_else(|| bad_fetch(body, "short pkt-line"))?;
            Ok((len, Some(line)))
        }
    }
}

fn bad_fetch(body: &[u8], why: &str) -> WireError {
    let start = String::from_utf8_lossy(&body[..body.len().min(80)]).into_owned();
    WireError::BadFetch(format!("{why}: {start:?}"))
}

/// Every object in a pack, with deltas applied, in pack order.
///
/// # Errors
///
/// `WireError::BadFetch` when the pack is truncated, its checksum is wrong,
/// a zlib stream is bad, or a delta's base isn't in the pack.
pub fn unpack(pack: &[u8]) -> Result<Vec<Object>, WireError> {
    let bad = |why: &str| WireError::BadFetch(format!("pack: {why}"));
    if pack.len() < 32 || &pack[..4] != b"PACK" {
        return Err(bad("no PACK header"));
    }
    let (body, trailer) = pack.split_at(pack.len() - 20);
    if Sha1::digest(body).as_slice() != trailer {
        return Err(bad("checksum mismatch"));
    }
    let version = u32::from_be_bytes([pack[4], pack[5], pack[6], pack[7]]);
    if version != 2 && version != 3 {
        return Err(bad("unknown version"));
    }
    let count = u32::from_be_bytes([pack[8], pack[9], pack[10], pack[11]]) as usize;
    if count > MAX_OBJECTS {
        return Err(bad("too many objects"));
    }
    let mut objects: Vec<Object> = Vec::with_capacity(count);
    let mut by_offset: HashMap<usize, usize> = HashMap::new();
    let mut by_id: HashMap<Id, usize> = HashMap::new();
    let mut at = 12;
    for _ in 0..count {
        let start = at;
        let (kind, size, used) =
            entry_header(&body[at..]).ok_or_else(|| bad("bad entry header"))?;
        at += used;
        let base = match kind {
            6 => {
                let (back, used) =
                    ofs_offset(&body[at..]).ok_or_else(|| bad("bad delta offset"))?;
                at += used;
                let base_at = start
                    .checked_sub(back)
                    .ok_or_else(|| bad("delta offset before the pack"))?;
                Some(
                    *by_offset
                        .get(&base_at)
                        .ok_or_else(|| bad("delta base not found"))?,
                )
            }
            7 => {
                let id: Id = body
                    .get(at..at + 20)
                    .and_then(|s| s.try_into().ok())
                    .ok_or_else(|| bad("truncated delta base"))?;
                at += 20;
                Some(
                    *by_id
                        .get(&id)
                        .ok_or_else(|| bad("delta base not in the pack"))?,
                )
            }
            _ => None,
        };
        let (data, used) =
            inflate_exact(&body[at..], size).ok_or_else(|| bad("bad zlib stream"))?;
        at += used;
        let object = match base {
            Some(i) => {
                let base = &objects[i];
                Object {
                    kind: base.kind,
                    data: apply_delta(&base.data, &data).ok_or_else(|| bad("bad delta"))?,
                }
            }
            None => Object {
                kind: kind_of(kind).ok_or_else(|| bad("unknown object type"))?,
                data,
            },
        };
        by_offset.insert(start, objects.len());
        by_id.insert(object.id(), objects.len());
        objects.push(object);
    }
    if at != body.len() {
        return Err(bad("data after the last object"));
    }
    Ok(objects)
}

fn kind_of(n: u8) -> Option<Kind> {
    match n {
        1 => Some(Kind::Commit),
        2 => Some(Kind::Tree),
        3 => Some(Kind::Blob),
        4 => Some(Kind::Tag),
        _ => None,
    }
}

/// A pack entry's type, size and header length.
fn entry_header(data: &[u8]) -> Option<(u8, usize, usize)> {
    let first = *data.first()?;
    let kind = (first >> 4) & 0x07;
    let mut size = usize::from(first & 0x0f);
    let mut shift = 4;
    let mut used = 1;
    let mut byte = first;
    while byte & 0x80 != 0 {
        byte = *data.get(used)?;
        used += 1;
        size |= usize::from(byte & 0x7f).checked_shl(shift)?;
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
    Some((kind, size, used))
}

/// An `OFS_DELTA` base's distance back: big-endian 7-bit groups, each
/// continuation adding one (git's offset encoding).
fn ofs_offset(data: &[u8]) -> Option<(usize, usize)> {
    let mut byte = *data.first()?;
    let mut offset = usize::from(byte & 0x7f);
    let mut used = 1;
    while byte & 0x80 != 0 {
        byte = *data.get(used)?;
        used += 1;
        offset = offset.checked_add(1)?.checked_mul(128)? | usize::from(byte & 0x7f);
    }
    Some((offset, used))
}

/// Inflates one zlib stream that should give exactly `size` bytes, and says
/// how much input it used.
fn inflate_exact(input: &[u8], size: usize) -> Option<(Vec<u8>, usize)> {
    let mut state = InflateState::new_boxed(DataFormat::Zlib);
    // One spare byte, so output longer than the header says is caught.
    let mut out = vec![0; size + 1];
    let r = inflate(&mut state, input, &mut out, MZFlush::Finish);
    if r.status != Ok(MZStatus::StreamEnd) || r.bytes_written != size {
        return None;
    }
    out.truncate(size);
    Some((out, r.bytes_consumed))
}

/// Applies a git delta to its base: the two sizes, then copy (high bit set)
/// and insert instructions.
fn apply_delta(base: &[u8], delta: &[u8]) -> Option<Vec<u8>> {
    let (base_size, mut at) = delta_size(delta)?;
    if base_size != base.len() {
        return None;
    }
    let (out_size, used) = delta_size(&delta[at..])?;
    at += used;
    let mut out = Vec::with_capacity(out_size);
    while at < delta.len() {
        let op = delta[at];
        at += 1;
        if op & 0x80 != 0 {
            let mut offset = 0usize;
            let mut len = 0usize;
            for i in 0..4 {
                if op & (1 << i) != 0 {
                    offset |= usize::from(*delta.get(at)?) << (8 * i);
                    at += 1;
                }
            }
            for i in 0..3 {
                if op & (0x10 << i) != 0 {
                    len |= usize::from(*delta.get(at)?) << (8 * i);
                    at += 1;
                }
            }
            if len == 0 {
                len = 0x10000;
            }
            out.extend_from_slice(base.get(offset..offset.checked_add(len)?)?);
        } else if op != 0 {
            let len = usize::from(op);
            out.extend_from_slice(delta.get(at..at + len)?);
            at += len;
        } else {
            return None;
        }
    }
    (out.len() == out_size).then_some(out)
}

/// A delta's size field: little-endian 7-bit groups.
fn delta_size(data: &[u8]) -> Option<(usize, usize)> {
    let mut size = 0usize;
    let mut shift = 0u32;
    for (i, &byte) in data.iter().enumerate() {
        size |= usize::from(byte & 0x7f).checked_shl(shift)?;
        if byte & 0x80 == 0 {
            return Some((size, i + 1));
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{pack, parse_id};
    use std::process::{Command, Stdio};

    #[test]
    fn request_matches_git() {
        // What git 2.x sent for `fetch --depth=1 --filter=tree:0 <tree>` in
        // the 2026-11-30 test, less thin-pack and with our agent.
        let id = parse_id("c0e8ae1d1050e68080871ee2f38582e9f6bd9957").unwrap();
        let ask = Ask {
            wants: &[id],
            filter: Some("tree:0"),
            depth: Some(1),
            ..Ask::default()
        };
        let body = fetch_request(&ask, "jimhillr-gate").unwrap();
        let want = "0012command=fetch\n0018agent=jimhillr-gate\n0017object-format=sha1\n0001\
            0010no-progress\n000eofs-delta\n000ddeepen 1\n0012filter tree:0\n\
            0032want c0e8ae1d1050e68080871ee2f38582e9f6bd9957\n0009done\n0000";
        assert_eq!(String::from_utf8(body).unwrap(), want);
    }

    #[test]
    fn haves_follow_wants() {
        let id = parse_id("c0e8ae1d1050e68080871ee2f38582e9f6bd9957").unwrap();
        let main = parse_id("08cff7a870997b9741f9e536e050ad6a26a7977f").unwrap();
        let ask = Ask {
            wants: &[id],
            haves: &[main],
            ..Ask::default()
        };
        let body = String::from_utf8(fetch_request(&ask, "a").unwrap()).unwrap();
        assert!(
            body.contains("0010no-progress\n000eofs-delta\n0032want c0e8"),
            "{body}"
        );
        assert!(
            body.ends_with("0032have 08cff7a870997b9741f9e536e050ad6a26a7977f\n0009done\n0000"),
            "{body}"
        );
        assert!(!body.contains("deepen") && !body.contains("filter"));
    }

    fn answer(pack: &[u8], extra: &[&[u8]]) -> Vec<u8> {
        let mut out = pkt_line(b"shallow-info\n").unwrap();
        out.extend(pkt_line(b"shallow 08cff7a870997b9741f9e536e050ad6a26a7977f\n").unwrap());
        out.extend_from_slice(DELIM);
        out.extend(pkt_line(b"packfile\n").unwrap());
        for line in extra {
            out.extend(pkt_line(line).unwrap());
        }
        for chunk in pack.chunks(1000) {
            let mut line = vec![1];
            line.extend_from_slice(chunk);
            out.extend(pkt_line(&line).unwrap());
        }
        out.extend_from_slice(FLUSH);
        out
    }

    fn blob(data: &[u8]) -> Object {
        Object {
            kind: Kind::Blob,
            data: data.to_vec(),
        }
    }

    #[test]
    fn reads_a_side_band_pack() {
        let objects = vec![
            blob(b"one"),
            blob(&[9; 3000]),
            Object {
                kind: Kind::Tree,
                data: Vec::new(),
            },
        ];
        let p = pack(&objects);
        let body = answer(&p, &[b"\x02Counting objects\n"]);
        assert_eq!(parse_fetch(&body).unwrap(), p);
        assert_eq!(unpack(&p).unwrap(), objects);
    }

    #[test]
    fn forge_errors_come_through() {
        let mut body = pkt_line(b"ERR upload-pack: not our ref c0e8ae1d\n").unwrap();
        body.extend_from_slice(FLUSH);
        assert_eq!(
            parse_fetch(&body),
            Err(WireError::BadFetch(
                "upload-pack: not our ref c0e8ae1d".into()
            ))
        );
        let body = answer(b"", &[b"\x03filter not allowed\n"]);
        assert_eq!(
            parse_fetch(&body),
            Err(WireError::BadFetch("filter not allowed".into()))
        );
        assert!(parse_fetch(b"0000").is_err());
        assert!(parse_fetch(b"<html>").is_err());
        assert!(parse_fetch(b"").is_err());
    }

    #[test]
    fn bad_packs_are_refused() {
        let mut p = pack(&[blob(b"one")]);
        let last = p.len() - 1;
        p[last] ^= 1;
        assert!(unpack(&p).is_err(), "checksum");
        assert!(unpack(b"PACK").is_err(), "short");
        let mut p = pack(&[blob(b"one")]);
        p[20] ^= 0xff;
        assert!(unpack(&p).is_err(), "body changed");
    }

    #[test]
    fn deltas_apply() {
        let base = b"hello world, hello git".to_vec();
        // Sizes 22 and 16; copy 6 bytes from offset 0 ("hello "); insert "there!!!!!".
        let mut delta = vec![22, 16, 0x80 | 0x01 | 0x10, 0, 6, 10];
        delta.extend_from_slice(b"there!!!!!");
        assert_eq!(apply_delta(&base, &delta).unwrap(), b"hello there!!!!!");
        // Wrong base size, op 0, copy past the end.
        assert!(apply_delta(b"x", &delta).is_none());
        assert!(apply_delta(&base, &[22, 1, 0]).is_none());
        assert!(apply_delta(&base, &[22, 5, 0x91, 20, 5]).is_none());
    }

    fn git(dir: &std::path::Path, args: &[&str], input: Option<&[u8]>) -> Vec<u8> {
        use std::io::Write;
        let mut child = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_AUTHOR_DATE", "1764464400 +0000")
            .env("GIT_COMMITTER_DATE", "1764464400 +0000")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        if let Some(input) = input {
            child.stdin.take().unwrap().write_all(input).unwrap();
        }
        drop(child.stdin.take());
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "git {args:?}");
        out.stdout
    }

    /// Packs real git makes, with offset and ref deltas, read back to the
    /// same objects. Skipped where git isn't installed.
    #[test]
    fn reads_gits_delta_packs() {
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("jimhillr-fetch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q"], None);
        git(&dir, &["config", "user.name", "Claude"], None);
        git(
            &dir,
            &["config", "user.email", "noreply@anthropic.com"],
            None,
        );
        let text = (0..2000).fold(String::new(), |mut s, i| {
            use std::fmt::Write;
            let _ = writeln!(s, "line {i}");
            s
        });
        for round in 0..3 {
            std::fs::write(dir.join("a.txt"), format!("{text}round {round}\n")).unwrap();
            std::fs::create_dir_all(dir.join("sub")).unwrap();
            std::fs::write(dir.join("sub/b.txt"), format!("{round}{text}")).unwrap();
            git(&dir, &["add", "."], None);
            git(
                &dir,
                &["commit", "-q", "-m", &format!("round {round}")],
                None,
            );
        }
        let list = git(&dir, &["rev-list", "--objects", "--all"], None);
        let ids: Vec<String> = String::from_utf8(list)
            .unwrap()
            .lines()
            .map(|l| l.split(' ').next().unwrap().to_string())
            .collect();
        let input = ids.join("\n") + "\n";
        for flags in [
            &["pack-objects", "--stdout", "--delta-base-offset"][..],
            &["pack-objects", "--stdout"],
        ] {
            let p = git(&dir, flags, Some(input.as_bytes()));
            let objects = unpack(&p).unwrap();
            let mut got: Vec<String> = objects.iter().map(|o| hex(&o.id())).collect();
            let mut want = ids.clone();
            got.sort();
            want.sort();
            assert_eq!(got, want, "{flags:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
