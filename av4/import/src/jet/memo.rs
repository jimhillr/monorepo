//! Long text (a Memo). A short one sits in its row; a longer one is on
//! a page of its own, or spread over a chain of pages.

use super::Error;
use super::page::{Pages, slice, u32_at};

/// The size of the header a Memo keeps in its row.
const HEADER: usize = 12;
/// The value is in the row, after the header.
const IN_ROW: u32 = 0x8000_0000;
/// The value is one record on another page.
const ONE_RECORD: u32 = 0x4000_0000;
/// The part of the first field that is the length.
const LENGTH: u32 = 0x3FFF_FFFF;

/// The stored bytes of a Memo, given what its row holds.
pub fn read(pages: &Pages, field: &[u8]) -> Result<Vec<u8>, Error> {
    let head = u32_at(field, 0)?;
    let length = usize::try_from(head & LENGTH).map_err(|_| Error::Damaged)?;
    if head & IN_ROW != 0 {
        return Ok(slice(field, HEADER, HEADER.saturating_add(length))?.to_vec());
    }
    let pointer = u32_at(field, 4)?;
    if head & ONE_RECORD != 0 {
        let record = pages.row_at(pointer)?;
        return Ok(slice(record, 0, length)?.to_vec());
    }
    chain(pages, pointer, length)
}

/// A value spread over records that each start with a pointer to the
/// next.
fn chain(pages: &Pages, first: u32, length: usize) -> Result<Vec<u8>, Error> {
    let mut value = Vec::new();
    let mut pointer = first;
    // Each record is on its own page, so a chain longer than the file
    // has pages is a loop.
    for _ in 0..=pages.count() {
        if pointer == 0 || value.len() >= length {
            break;
        }
        let record = pages.row_at(pointer)?;
        pointer = u32_at(record, 0)?;
        value.extend_from_slice(record.get(4..).ok_or(Error::Damaged)?);
    }
    if value.len() < length {
        return Err(Error::Damaged);
    }
    value.truncate(length);
    Ok(value)
}
