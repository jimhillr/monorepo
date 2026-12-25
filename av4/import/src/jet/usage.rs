//! Which pages belong to a table.
//!
//! A table's definition points at a small record that maps its pages:
//! either a bitmap in the record itself, or a list of pages that each
//! hold a bitmap.

use super::Error;
use super::page::{PAGE, Pages, u32_at};

/// The page type of a page that holds only a bitmap.
const MAP_PAGE: u8 = 0x05;
/// Where the bitmap starts on such a page.
const MAP_PAGE_HEADER: usize = 4;

/// The numbers of the pages a usage map names, lowest first.
pub fn pages_of(pages: &Pages, pointer: u32) -> Result<Vec<u32>, Error> {
    let map = pages.row_at(pointer)?;
    let mut found = Vec::new();
    match map.first() {
        Some(0) => {
            let first = u32_at(map, 1)?;
            collect(map.get(5..).ok_or(Error::Damaged)?, first, &mut found)?;
        }
        Some(1) => {
            let per_page =
                u32::try_from((PAGE - MAP_PAGE_HEADER) * 8).map_err(|_| Error::Damaged)?;
            let mut first = 0_u32;
            for entry in map.get(1..).ok_or(Error::Damaged)?.as_chunks::<4>().0 {
                let number = u32_at(entry, 0)?;
                if number != 0 {
                    let page = pages.page(number)?;
                    if page.first() != Some(&MAP_PAGE) {
                        return Err(Error::Damaged);
                    }
                    let bits = page.get(MAP_PAGE_HEADER..).ok_or(Error::Damaged)?;
                    collect(bits, first, &mut found)?;
                }
                first = first.checked_add(per_page).ok_or(Error::Damaged)?;
            }
        }
        _ => return Err(Error::Damaged),
    }
    Ok(found)
}

/// Adds the page number of every set bit, the lowest bit of the first
/// byte being page `first`.
fn collect(bits: &[u8], first: u32, found: &mut Vec<u32>) -> Result<(), Error> {
    let mut number = first;
    for byte in bits {
        for bit in 0..8 {
            if byte >> bit & 1 == 1 {
                found.push(number);
            }
            number = number.checked_add(1).ok_or(Error::Damaged)?;
        }
    }
    Ok(())
}
