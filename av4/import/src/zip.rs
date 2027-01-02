//! Takes the one file out of a ZIP.
//!
//! Product files arrived zipped. This reads just enough of the format
//! for them: the list of members at the end of the file, and one member
//! that is stored as it is or deflated. Nothing is written to disk.

use std::io::Read;

/// The end-of-list record that closes every ZIP, and its length
/// without the comment that may follow.
const END: &[u8] = b"PK\x05\x06";
const END_LENGTH: usize = 22;
/// One entry of the list of members.
const ENTRY: &[u8] = b"PK\x01\x02";
/// The header in front of a member's bytes.
const MEMBER: &[u8] = b"PK\x03\x04";
/// The most a member may unpack to. A campaign's product file is a few
/// megabytes; this stops a small ZIP from filling the memory.
const MOST: u64 = 256 * 1024 * 1024;

/// Why there is no file to hand back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// It holds more than one file.
    MoreThanOne,
    /// It is not a ZIP, is damaged, or is packed in a way this cannot
    /// read (with a password, for one).
    Unreadable,
}

/// The bytes of the only file in a ZIP.
pub fn only_member(zip: &[u8]) -> Result<Vec<u8>, Error> {
    let end = end_record(zip).ok_or(Error::Unreadable)?;
    if short(zip, end + 10).ok_or(Error::Unreadable)? > 1 {
        return Err(Error::MoreThanOne);
    }
    unpack(zip, end).ok_or(Error::Unreadable)
}

/// Where the end-of-list record starts: the last one whose comment
/// reaches exactly to the end of the file.
fn end_record(zip: &[u8]) -> Option<usize> {
    let last = zip.len().checked_sub(END_LENGTH)?;
    let first = last.saturating_sub(usize::from(u16::MAX));
    (first..=last).rev().find(|at| {
        has(zip, *at, END)
            && short(zip, at + 20).is_some_and(|comment| at + END_LENGTH + comment == zip.len())
    })
}

/// Unpacks the first member of the list and checks it.
fn unpack(zip: &[u8], end: usize) -> Option<Vec<u8>> {
    let entry = long(zip, end + 16)?;
    if !has(zip, entry, ENTRY) {
        return None;
    }
    let encrypted = short(zip, entry + 8)? & 1 == 1;
    let method = short(zip, entry + 10)?;
    let check = long(zip, entry + 16)?;
    let packed_length = long(zip, entry + 20)?;
    let length = long(zip, entry + 24)?;
    let member = long(zip, entry + 42)?;
    if encrypted || !has(zip, member, MEMBER) || u64::try_from(length).ok()? > MOST {
        return None;
    }
    let start = member
        .checked_add(30)?
        .checked_add(short(zip, member + 26)?)?
        .checked_add(short(zip, member + 28)?)?;
    let packed = zip.get(start..start.checked_add(packed_length)?)?;
    let bytes = match method {
        0 => packed.to_vec(),
        8 => {
            let mut bytes = Vec::new();
            // One more than the list says, so a longer one is noticed.
            flate2::read::DeflateDecoder::new(packed)
                .take(u64::try_from(length).ok()? + 1)
                .read_to_end(&mut bytes)
                .ok()?;
            bytes
        }
        _ => return None,
    };
    let mut sum = flate2::Crc::new();
    sum.update(&bytes);
    (bytes.len() == length && usize::try_from(sum.sum()).ok()? == check).then_some(bytes)
}

fn has(zip: &[u8], at: usize, mark: &[u8]) -> bool {
    zip.get(at..).is_some_and(|rest| rest.starts_with(mark))
}

/// A two-byte number.
fn short(zip: &[u8], at: usize) -> Option<usize> {
    let bytes = zip.get(at..)?.first_chunk::<2>()?;
    Some(usize::from(u16::from_le_bytes(*bytes)))
}

/// A four-byte number.
fn long(zip: &[u8], at: usize) -> Option<usize> {
    let bytes = zip.get(at..)?.first_chunk::<4>()?;
    usize::try_from(u32::from_le_bytes(*bytes)).ok()
}
