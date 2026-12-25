//! The rows of a made-up Jet 4 file: values, how a row is laid out,
//! and where long text goes.

use super::jet_file::{
    DATE, DOUBLE, JetTable, LONG, MEMO, MONEY, PAGE, TEXT, Writer, YES_NO, pointer,
};

/// One value to write.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Null,
    YesNo(bool),
    Long(i32),
    Money(i64),
    Double(f64),
    Date(f64),
    Text(String),
}

/// Money from cents: `cents(1234)` is 12.34.
pub fn cents(cents: i64) -> Cell {
    Cell::Money(cents * 100)
}

/// Text.
pub fn text(text: &str) -> Cell {
    Cell::Text(text.to_owned())
}

/// How a row sits in the file.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// On its page.
    Live,
    /// Deleted: its bytes are still there, marked.
    Deleted,
    /// Moved to another page, a pointer left where it was.
    Moved,
    /// Written when the table had only its first columns.
    Short(usize),
}

/// A row to write.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub state: State,
}

impl Row {
    pub fn live(cells: Vec<Cell>) -> Self {
        Self {
            cells,
            state: State::Live,
        }
    }
}

/// Whether a column's values vary in length.
pub fn is_variable(kind: u8) -> bool {
    kind == TEXT || kind == MEMO
}

/// How many bytes a fixed-length column takes in a row. A Yes/No takes
/// none: it is only its bit in the row's mask.
pub fn fixed_length(kind: u8) -> u16 {
    match kind {
        LONG => 4,
        MONEY | DOUBLE | DATE => 8,
        _ => 0,
    }
}

/// Text as Jet 4 stores it: two bytes a character, or, behind a mark,
/// one byte a character. Here even-length plain text takes the short
/// form, so tests meet both.
fn stored_text(text: &str) -> Vec<u8> {
    if text.is_ascii() && text.len() % 2 == 0 && !text.is_empty() {
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend_from_slice(text.as_bytes());
        bytes
    } else {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }
}

/// What a long-text column keeps in its row. Short text stays in the
/// row, longer text goes to one record on another page, and the
/// longest is spread over a chain of records.
fn stored_memo(writer: &mut Writer, text: &str) -> Vec<u8> {
    let bytes = stored_text(text);
    let length = u32::try_from(bytes.len()).unwrap();
    let mut field = Vec::new();
    if bytes.len() <= 200 {
        field.extend_from_slice(&(length | 0x8000_0000).to_le_bytes());
        field.extend_from_slice(&[0; 8]);
        field.extend_from_slice(&bytes);
    } else if bytes.len() <= 3000 {
        let page = writer.add_data_page(0);
        let row = writer.add_record(page, &bytes, 0).unwrap();
        field.extend_from_slice(&(length | 0x4000_0000).to_le_bytes());
        field.extend_from_slice(&pointer(page, row).to_le_bytes());
        field.extend_from_slice(&[0; 4]);
    } else {
        // The last part is written first, so each part can name the
        // one after it.
        let mut next = 0_u32;
        for part in bytes.chunks(2000).rev() {
            let mut record = next.to_le_bytes().to_vec();
            record.extend_from_slice(part);
            let page = writer.add_data_page(0);
            let row = writer.add_record(page, &record, 0).unwrap();
            next = pointer(page, row);
        }
        field.extend_from_slice(&length.to_le_bytes());
        field.extend_from_slice(&next.to_le_bytes());
        field.extend_from_slice(&[0; 4]);
    }
    field
}

/// One row's bytes: how many columns, the fixed-length values, the
/// variable-length values, where each of those starts (last first),
/// how many there are, and a mask of which columns hold a value.
fn stored_row(writer: &mut Writer, table: &JetTable, cells: &[Cell], columns: usize) -> Vec<u8> {
    let mut fixed = Vec::new();
    let mut variable: Vec<Vec<u8>> = Vec::new();
    let mut mask = vec![0_u8; columns.div_ceil(8)];
    for (number, ((_, kind), cell)) in table.columns.iter().zip(cells).enumerate().take(columns) {
        let present = !matches!(cell, Cell::Null | Cell::YesNo(false));
        if present {
            mask[number / 8] |= 1 << (number % 8);
        }
        let bytes = match cell {
            Cell::Null | Cell::YesNo(_) => Vec::new(),
            Cell::Long(number) => number.to_le_bytes().to_vec(),
            Cell::Money(raw) => raw.to_le_bytes().to_vec(),
            Cell::Double(number) | Cell::Date(number) => number.to_le_bytes().to_vec(),
            Cell::Text(text) if *kind == MEMO => stored_memo(writer, text),
            Cell::Text(text) => stored_text(text),
        };
        if is_variable(*kind) {
            variable.push(bytes);
        } else if *kind != YES_NO {
            // An empty fixed-length value still takes its room.
            let mut room = bytes;
            room.resize(usize::from(fixed_length(*kind)), 0);
            fixed.extend_from_slice(&room);
        }
    }
    let mut row = u16::try_from(columns).unwrap().to_le_bytes().to_vec();
    row.extend_from_slice(&fixed);
    let mut starts = Vec::new();
    for value in &variable {
        starts.push(u16::try_from(row.len()).unwrap());
        row.extend_from_slice(value);
    }
    starts.push(u16::try_from(row.len()).unwrap());
    for start in starts.iter().rev() {
        row.extend_from_slice(&start.to_le_bytes());
    }
    row.extend_from_slice(&u16::try_from(variable.len()).unwrap().to_le_bytes());
    row.extend_from_slice(&mask);
    row
}

/// Writes a table's rows onto data pages and returns those pages.
pub fn write(writer: &mut Writer, table: &JetTable, def_page: u32) -> Vec<u32> {
    const DELETED: u16 = 0xC000;
    const POINTER: u16 = 0x4000;
    const TARGET: u16 = 0x8000;
    let mut current = writer.add_data_page(def_page);
    let mut pages = vec![current];
    for row in &table.rows {
        let columns = match row.state {
            State::Short(columns) => columns,
            _ => table.columns.len(),
        };
        let stored = stored_row(writer, table, &row.cells, columns);
        assert!(stored.len() < PAGE - 16, "a test row fits on a page");
        let (record, marks) = match row.state {
            State::Live | State::Short(_) => (stored, 0),
            State::Deleted => (stored, DELETED),
            State::Moved => {
                let other = writer.add_data_page(def_page);
                let target = writer.add_record(other, &stored, TARGET).unwrap();
                pages.push(other);
                (pointer(other, target).to_le_bytes().to_vec(), POINTER)
            }
        };
        if writer.add_record(current, &record, marks).is_none() {
            current = writer.add_data_page(def_page);
            pages.push(current);
            writer.add_record(current, &record, marks).unwrap();
        }
    }
    pages.sort_unstable();
    pages
}
