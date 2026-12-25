//! The file as fixed-size pages, and bounds-checked reads from them.
//!
//! Every read here is checked, so a damaged file gives an error and
//! never a panic.

use super::Error;

/// The size of one page of a Jet 4 file.
pub const PAGE: usize = 4096;

/// The page type of a data page.
pub const DATA_PAGE: u8 = 0x01;

/// A row is deleted.
const DELETED: u16 = 0x8000;
/// A row is a pointer to where the row moved.
const MOVED: u16 = 0x4000;
/// The part of a row's offset entry that is the offset.
const OFFSET: u16 = 0x1FFF;
/// Where a data page's row count is.
const ROW_COUNT_AT: usize = 12;
/// Where a data page's row offsets start.
const ROW_OFFSETS_AT: usize = 14;

/// The whole file, read as pages.
pub struct Pages {
    bytes: Vec<u8>,
}

impl Pages {
    /// Takes the file's bytes. Bytes after the last whole page are
    /// ignored.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    /// How many whole pages the file has.
    pub fn count(&self) -> usize {
        self.bytes.len() / PAGE
    }

    /// One page.
    pub fn page(&self, number: u32) -> Result<&[u8], Error> {
        let start = usize::try_from(number)
            .ok()
            .and_then(|number| number.checked_mul(PAGE))
            .ok_or(Error::Damaged)?;
        self.bytes
            .get(start..start.saturating_add(PAGE))
            .ok_or(Error::Damaged)
    }

    /// The bytes of one row, following a pointer to where it lives:
    /// the row number in the low byte, the page in the rest.
    pub fn row_at(&self, pointer: u32) -> Result<&[u8], Error> {
        let page = self.page(pointer >> 8)?;
        let slot = row_slot(page, (pointer & 0xFF) as usize)?;
        slice(page, slot.start, slot.end)
    }
}

/// Where one row of a data page is, and its marks.
pub struct RowSlot {
    /// The first byte of the row.
    pub start: usize,
    /// One past the last byte of the row.
    pub end: usize,
    /// The row was deleted.
    pub deleted: bool,
    /// The row holds a pointer to where it moved.
    pub moved: bool,
}

/// How many rows a data page has room marked for.
pub fn row_count(page: &[u8]) -> Result<usize, Error> {
    Ok(usize::from(u16_at(page, ROW_COUNT_AT)?))
}

/// Where row `row` of a data page is. Rows are stored from the end of
/// the page towards its start, so a row ends where the one before it
/// begins.
pub fn row_slot(page: &[u8], row: usize) -> Result<RowSlot, Error> {
    if row >= row_count(page)? {
        return Err(Error::Damaged);
    }
    let entry = u16_at(page, ROW_OFFSETS_AT + 2 * row)?;
    let start = usize::from(entry & OFFSET);
    let end = if row == 0 {
        PAGE
    } else {
        usize::from(u16_at(page, ROW_OFFSETS_AT + 2 * (row - 1))? & OFFSET)
    };
    if start > end {
        return Err(Error::Damaged);
    }
    Ok(RowSlot {
        start,
        end,
        deleted: entry & DELETED != 0,
        moved: entry & MOVED != 0,
    })
}

/// Part of a buffer, or an error when it runs past the end.
pub fn slice(bytes: &[u8], start: usize, end: usize) -> Result<&[u8], Error> {
    bytes.get(start..end).ok_or(Error::Damaged)
}

/// `N` bytes at a place in a buffer.
fn array_at<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], Error> {
    bytes
        .get(at..at.saturating_add(N))
        .and_then(|part| part.try_into().ok())
        .ok_or(Error::Damaged)
}

/// A little-endian 16-bit number.
pub fn u16_at(bytes: &[u8], at: usize) -> Result<u16, Error> {
    array_at(bytes, at).map(u16::from_le_bytes)
}

/// A little-endian 32-bit number.
pub fn u32_at(bytes: &[u8], at: usize) -> Result<u32, Error> {
    array_at(bytes, at).map(u32::from_le_bytes)
}

/// Eight bytes, for a 64-bit value.
pub fn eight_at(bytes: &[u8], at: usize) -> Result<[u8; 8], Error> {
    array_at(bytes, at)
}

/// Four bytes, for a 32-bit value.
pub fn four_at(bytes: &[u8], at: usize) -> Result<[u8; 4], Error> {
    array_at(bytes, at)
}
