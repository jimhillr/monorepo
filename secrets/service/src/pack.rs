//! Reads the pack a `git push` sends, so the relay can hand its objects to
//! GitHub's REST Git Data API instead of git smart HTTP
//! (secrets/issues/relay-github-push-off-shared-ips.md). Pure, so `cargo
//! test` checks it natively against packs real git writes.
//!
//! A push's pack is usually thin: a delta may name a base the forge already
//! has but the pack doesn't carry. [`unpack`] then answers
//! [`Unpacked::NeedBases`] with those IDs, the glue reads them from the
//! forge, and calls it again with them.

use std::collections::HashMap;

use miniz_oxide::inflate::stream::{InflateState, inflate};
use miniz_oxide::{DataFormat, MZFlush, MZStatus};
use sha1::{Digest, Sha1};

/// A SHA-1 object ID.
pub type Id = [u8; 20];

/// Most objects one pack may hold before it is refused outright. The REST
/// path's own, smaller cap is [`crate::github_push::MAX_PACK_OBJECTS_API`].
pub const MAX_PACK_OBJECTS: usize = 100_000;

/// Most bytes all of a pack's objects may inflate to.
pub const MAX_INFLATED_BYTES: usize = 64 * 1024 * 1024;

/// A git object's type, numbered as in a pack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Commit = 1,
    Tree = 2,
    Blob = 3,
    Tag = 4,
}

impl Kind {
    /// The name git hashes into the object's header.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Commit => "commit",
            Kind::Tree => "tree",
            Kind::Blob => "blob",
            Kind::Tag => "tag",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "commit" => Some(Kind::Commit),
            "tree" => Some(Kind::Tree),
            "blob" => Some(Kind::Blob),
            "tag" => Some(Kind::Tag),
            _ => None,
        }
    }

    fn from_pack(n: u8) -> Option<Self> {
        match n {
            1 => Some(Kind::Commit),
            2 => Some(Kind::Tree),
            3 => Some(Kind::Blob),
            4 => Some(Kind::Tag),
            _ => None,
        }
    }
}

/// One object: its type and bytes, without git's header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub kind: Kind,
    pub data: Vec<u8>,
}

impl Object {
    /// The object's ID, as `git hash-object` gives it.
    pub fn id(&self) -> Id {
        object_id(self.kind, &self.data)
    }
}

/// The ID git gives `data` stored as a `kind` object.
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
pub fn hex(id: &Id) -> String {
    id.iter().map(|b| format!("{b:02x}")).collect()
}

/// Reads 40 hex digits as an ID.
pub fn parse_id(s: &str) -> Option<Id> {
    let bytes = s.as_bytes();
    if bytes.len() != 40 {
        return None;
    }
    let mut id = [0u8; 20];
    for (i, pair) in bytes.chunks(2).enumerate() {
        let digits = std::str::from_utf8(pair).ok()?;
        id[i] = u8::from_str_radix(digits, 16).ok()?;
    }
    Some(id)
}

/// What reading a pack gave.
#[derive(Debug, PartialEq, Eq)]
pub enum Unpacked {
    /// Every object in the pack, deltas applied, in pack order.
    Objects(Vec<Object>),
    /// Deltas name these bases, which are neither in the pack nor given:
    /// read them from the forge and call [`unpack`] again.
    NeedBases(Vec<Id>),
}

/// One pack entry before its delta is applied.
enum Entry {
    Whole(Object),
    /// A delta on the entry at this index.
    Indexed(usize, Vec<u8>),
    /// A delta on an object named by ID (in the pack or not).
    Named(Id, Vec<u8>),
}

/// Reads a pack. `bases` holds objects the forge already has, read after
/// an earlier call answered [`Unpacked::NeedBases`].
///
/// # Errors
///
/// A short reason when the pack is truncated, its checksum is wrong, a zlib
/// stream or delta is bad, or it is bigger than the caps.
pub fn unpack(pack: &[u8], bases: &HashMap<Id, Object>) -> Result<Unpacked, String> {
    let bad = |why: &str| format!("pack: {why}");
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
    if count > MAX_PACK_OBJECTS {
        return Err(bad("too many objects"));
    }
    let mut entries: Vec<Entry> = Vec::with_capacity(count);
    let mut by_offset: HashMap<usize, usize> = HashMap::new();
    let mut inflated = 0usize;
    let mut at = 12;
    for _ in 0..count {
        let start = at;
        let (kind, size, used) = entry_header(body.get(at..).unwrap_or_default())
            .ok_or_else(|| bad("bad entry header"))?;
        at += used;
        inflated = inflated.saturating_add(size);
        if inflated > MAX_INFLATED_BYTES {
            return Err(bad("too big"));
        }
        let base = match kind {
            6 => {
                let (back, used) = ofs_offset(body.get(at..).unwrap_or_default())
                    .ok_or_else(|| bad("bad delta offset"))?;
                at += used;
                let base_at = start
                    .checked_sub(back)
                    .ok_or_else(|| bad("delta offset before the pack"))?;
                let i = *by_offset
                    .get(&base_at)
                    .ok_or_else(|| bad("delta base not found"))?;
                Some(Ok(i))
            }
            7 => {
                let id: Id = body
                    .get(at..at + 20)
                    .and_then(|s| s.try_into().ok())
                    .ok_or_else(|| bad("truncated delta base"))?;
                at += 20;
                Some(Err(id))
            }
            _ => None,
        };
        let (data, used) = inflate_exact(body.get(at..).unwrap_or_default(), size)
            .ok_or_else(|| bad("bad zlib stream"))?;
        at += used;
        let entry = match base {
            Some(Ok(i)) => Entry::Indexed(i, data),
            Some(Err(id)) => Entry::Named(id, data),
            None => Entry::Whole(Object {
                kind: Kind::from_pack(kind).ok_or_else(|| bad("unknown object type"))?,
                data,
            }),
        };
        by_offset.insert(start, entries.len());
        entries.push(entry);
    }
    if at != body.len() {
        return Err(bad("data after the last object"));
    }
    resolve(entries, bases)
}

/// Applies every delta. A delta's base may come later in the pack (by ID),
/// so this loops until nothing more resolves.
fn resolve(entries: Vec<Entry>, bases: &HashMap<Id, Object>) -> Result<Unpacked, String> {
    let n = entries.len();
    let mut done: Vec<Option<Object>> = vec![None; n];
    let mut by_id: HashMap<Id, usize> = HashMap::new();
    let mut left: Vec<usize> = Vec::new();
    let mut deltas: Vec<Option<Entry>> = Vec::with_capacity(n);
    for (i, e) in entries.into_iter().enumerate() {
        match e {
            Entry::Whole(o) => {
                by_id.insert(o.id(), i);
                done[i] = Some(o);
                deltas.push(None);
            }
            other => {
                left.push(i);
                deltas.push(Some(other));
            }
        }
    }
    loop {
        let mut progressed = false;
        let mut still = Vec::new();
        for &i in &left {
            let base = match &deltas[i] {
                Some(Entry::Indexed(b, _)) => done[*b].clone(),
                Some(Entry::Named(id, _)) => by_id
                    .get(id)
                    .and_then(|b| done[*b].clone())
                    .or_else(|| bases.get(id).cloned()),
                _ => None,
            };
            let Some(base) = base else {
                still.push(i);
                continue;
            };
            let delta = match &deltas[i] {
                Some(Entry::Indexed(_, d) | Entry::Named(_, d)) => d,
                _ => return Err("pack: lost a delta".to_string()),
            };
            let data = apply_delta(&base.data, delta).ok_or("pack: bad delta")?;
            let o = Object {
                kind: base.kind,
                data,
            };
            by_id.insert(o.id(), i);
            done[i] = Some(o);
            progressed = true;
        }
        left = still;
        if left.is_empty() {
            break;
        }
        if !progressed {
            // Only deltas on IDs outside the pack can still be missing.
            let mut need: Vec<Id> = Vec::new();
            for &i in &left {
                if let Some(Entry::Named(id, _)) = &deltas[i]
                    && !by_id.contains_key(id)
                    && !bases.contains_key(id)
                    && !need.contains(id)
                {
                    need.push(*id);
                }
            }
            if need.is_empty() {
                return Err("pack: a delta's base never resolves".to_string());
            }
            return Ok(Unpacked::NeedBases(need));
        }
    }
    Ok(Unpacked::Objects(done.into_iter().flatten().collect()))
}

/// A pack entry's type, size and header length.
fn entry_header(data: &[u8]) -> Option<(u8, usize, usize)> {
    let first = *data.first()?;
    let kind = (first >> 4) & 0x07;
    let mut size = usize::from(first & 0x0f);
    let mut shift = 4u32;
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
    let (out_size, used) = delta_size(delta.get(at..)?)?;
    at += used;
    if out_size > MAX_INFLATED_BYTES {
        return None;
    }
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
