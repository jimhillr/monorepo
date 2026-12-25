//! A table's definition: its columns and where its pages are listed.

use super::Error;
use super::page::{Pages, slice, u16_at, u32_at};
use super::text;

/// The page type of a table definition page.
const TDEF_PAGE: u8 = 0x02;
/// The bytes of a definition page before its content.
const PAGE_HEADER: usize = 8;
/// Offsets into the definition, counted from after the page header.
const VAR_COLUMNS_AT: usize = 35;
const COLUMNS_AT: usize = 37;
const REAL_INDEXES_AT: usize = 43;
const USED_PAGES_AT: usize = 47;
const BLOCK_END: usize = 55;
/// The size of one index's row counts.
const INDEX_COUNTS: usize = 12;
/// The size of one column's description.
const COLUMN: usize = 25;
/// A column's mark for "fixed length".
const FIXED: u8 = 0x01;

/// One column of a table.
pub struct Column {
    /// The column's name.
    pub name: String,
    /// The Jet type code.
    pub kind: u8,
    /// The column's number, which is its bit in a row's null mask.
    pub number: usize,
    /// For a variable-length column, its place in a row's offset table.
    pub var_index: usize,
    /// For a fixed-length column, where it starts in a row.
    pub fixed_offset: usize,
    /// For a fixed-length column, how long it is.
    pub length: usize,
    /// Whether the column is fixed length.
    pub fixed: bool,
}

/// A table's definition.
pub struct TableDef {
    /// The columns, in the order of their numbers.
    pub columns: Vec<Column>,
    /// Whether rows carry a table of variable-length offsets.
    pub has_var_columns: bool,
    /// A pointer to the record that lists the table's pages.
    pub used_pages: u32,
}

/// Reads the definition that starts on a page. A long definition runs
/// over several pages.
pub fn read(pages: &Pages, first_page: u32) -> Result<TableDef, Error> {
    let def = gather(pages, first_page)?;
    let var_columns = u16_at(&def, VAR_COLUMNS_AT)?;
    let count = usize::from(u16_at(&def, COLUMNS_AT)?);
    let real_indexes =
        usize::try_from(u32_at(&def, REAL_INDEXES_AT)?).map_err(|_| Error::Damaged)?;
    let used_pages = u32_at(&def, USED_PAGES_AT)?;

    let mut at = real_indexes
        .checked_mul(INDEX_COUNTS)
        .and_then(|size| size.checked_add(BLOCK_END))
        .ok_or(Error::Damaged)?;
    let mut columns = Vec::with_capacity(count);
    for _ in 0..count {
        let block = slice(&def, at, at + COLUMN)?;
        columns.push(Column {
            name: String::new(),
            kind: block[0],
            number: usize::from(u16_at(block, 5)?),
            var_index: usize::from(u16_at(block, 7)?),
            fixed: block[15] & FIXED != 0,
            fixed_offset: usize::from(u16_at(block, 21)?),
            length: usize::from(u16_at(block, 23)?),
        });
        at += COLUMN;
    }
    for column in &mut columns {
        let length = usize::from(u16_at(&def, at)?);
        column.name = text::utf16(slice(&def, at + 2, at + 2 + length)?);
        at += 2 + length;
    }
    // Rows count columns by number, which is not always the order the
    // definition lists them in.
    columns.sort_by_key(|column| column.number);
    Ok(TableDef {
        columns,
        has_var_columns: var_columns > 0,
        used_pages,
    })
}

/// The content of every page of a definition, joined.
fn gather(pages: &Pages, first_page: u32) -> Result<Vec<u8>, Error> {
    let mut def = Vec::new();
    let mut number = first_page;
    // A definition cannot have more pages than the file does, so a
    // chain that loops is caught.
    for _ in 0..=pages.count() {
        let page = pages.page(number)?;
        if page.first() != Some(&TDEF_PAGE) {
            return Err(Error::Damaged);
        }
        def.extend_from_slice(page.get(PAGE_HEADER..).ok_or(Error::Damaged)?);
        number = u32_at(page, 4)?;
        if number == 0 {
            return Ok(def);
        }
    }
    Err(Error::Damaged)
}
