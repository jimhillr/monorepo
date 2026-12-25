//! Makes a Microsoft Jet 4 file in memory, for tests. It writes only
//! what the reader reads: the header, the list of tables, table
//! definitions and rows. Every value in it is made up.
//!
//! It writes the shapes real files have, so the reader meets them all:
//! long definitions that run over pages, text stored both ways, long
//! text in a row, on one page and over a chain of pages, deleted rows,
//! rows that moved to another page, rows from before a column was
//! added, and both kinds of page map.

use super::rows::{self, Cell, Row};

/// The size of a page.
pub const PAGE: usize = 4096;

/// Jet type codes.
pub const YES_NO: u8 = 0x01;
pub const LONG: u8 = 0x04;
pub const MONEY: u8 = 0x05;
pub const DOUBLE: u8 = 0x07;
pub const DATE: u8 = 0x08;
pub const TEXT: u8 = 0x0A;
pub const MEMO: u8 = 0x0C;

/// A table to write.
#[derive(Clone, Default)]
pub struct JetTable {
    pub name: String,
    /// Each column's name and Jet type code.
    pub columns: Vec<(String, u8)>,
    pub rows: Vec<Row>,
    /// List the columns in the definition last to first. Rows still
    /// count them first to last.
    pub columns_listed_backwards: bool,
    /// Keep the table's page map on a page of its own.
    pub map_on_its_own_page: bool,
}

impl JetTable {
    pub fn new(name: &str, columns: &[(&str, u8)]) -> Self {
        Self {
            name: name.to_owned(),
            columns: columns
                .iter()
                .map(|(name, kind)| ((*name).to_owned(), *kind))
                .collect(),
            ..Self::default()
        }
    }

    /// Adds a row that is simply there.
    pub fn push(&mut self, cells: Vec<Cell>) {
        self.rows.push(Row::live(cells));
    }
}

/// The file being written: its pages.
pub struct Writer {
    pub pages: Vec<Vec<u8>>,
}

impl Writer {
    /// Adds an empty page and returns its number.
    pub fn add_page(&mut self) -> u32 {
        self.pages.push(vec![0; PAGE]);
        u32::try_from(self.pages.len() - 1).unwrap()
    }

    /// Adds a data page that belongs to a table definition.
    pub fn add_data_page(&mut self, owner: u32) -> u32 {
        let number = self.add_page();
        let page = &mut self.pages[number as usize];
        page[0] = 0x01;
        page[1] = 0x01;
        page[4..8].copy_from_slice(&owner.to_le_bytes());
        number
    }

    /// Puts a record on a data page, if it fits, and returns its row
    /// number. Records fill a page from its end.
    pub fn add_record(&mut self, number: u32, record: &[u8], marks: u16) -> Option<u8> {
        let page = &mut self.pages[number as usize];
        let count = usize::from(u16::from_le_bytes([page[12], page[13]]));
        let lowest = if count == 0 {
            PAGE
        } else {
            let at = 14 + 2 * (count - 1);
            usize::from(u16::from_le_bytes([page[at], page[at + 1]]) & 0x1FFF)
        };
        let table_end = 14 + 2 * (count + 1);
        if count >= 255 || lowest < table_end + record.len() {
            return None;
        }
        let start = lowest - record.len();
        page[start..lowest].copy_from_slice(record);
        let entry = u16::try_from(start).unwrap() | marks;
        page[14 + 2 * count..16 + 2 * count].copy_from_slice(&entry.to_le_bytes());
        page[12..14].copy_from_slice(&u16::try_from(count + 1).unwrap().to_le_bytes());
        Some(u8::try_from(count).unwrap())
    }
}

/// A pointer to a record: its row number in the low byte, its page in
/// the rest.
pub fn pointer(page: u32, row: u8) -> u32 {
    page << 8 | u32::from(row)
}

/// The catalog's own columns.
fn catalog_columns() -> Vec<(String, u8)> {
    [
        ("Id", LONG),
        ("Name", TEXT),
        ("Type", LONG),
        ("Flags", LONG),
    ]
    .iter()
    .map(|(name, kind)| ((*name).to_owned(), *kind))
    .collect()
}

/// Builds the bytes of a database file holding these tables.
pub fn build(tables: &[JetTable]) -> Vec<u8> {
    let mut writer = Writer { pages: Vec::new() };
    // Page 0 is the header, page 1 the file's own page map (not read),
    // page 2 the catalog's definition, page 3 holds the page maps.
    for _ in 0..4 {
        writer.add_page();
    }
    writer.pages[0][4..20].copy_from_slice(b"Standard Jet DB\0");
    writer.pages[0][0] = 0x00;
    writer.pages[0][1] = 0x01;
    writer.pages[0][0x14] = 1;
    writer.pages[3][0] = 0x01;
    writer.pages[3][1] = 0x01;

    let mut catalog = JetTable {
        name: "MSysObjects".to_owned(),
        columns: catalog_columns(),
        ..JetTable::default()
    };
    // The catalog lists itself as a system table, and a saved query,
    // as real files do. Neither is a table to import.
    let system = i32::MIN;
    catalog.push(vec![
        Cell::Long(2),
        Cell::Text("MSysObjects".to_owned()),
        Cell::Long(1),
        Cell::Long(system),
    ]);
    catalog.push(vec![
        Cell::Long(900),
        Cell::Text("A saved query".to_owned()),
        Cell::Long(5),
        Cell::Long(0),
    ]);

    let mut maps: Vec<(u32, Vec<u32>, bool)> = Vec::new();
    for table in tables {
        let def_page = writer.add_page();
        let data = write_table(&mut writer, table, def_page, maps.len() + 1);
        maps.push((def_page, data, table.map_on_its_own_page));
        catalog.push(vec![
            Cell::Long(i32::try_from(def_page).unwrap()),
            Cell::Text(table.name.clone()),
            Cell::Long(1),
            Cell::Long(0),
        ]);
    }
    let catalog_data = write_table(&mut writer, &catalog, 2, 0);
    write_map(&mut writer, &catalog_data, false);
    for (_, data, on_its_own_page) in &maps {
        write_map(&mut writer, data, *on_its_own_page);
    }
    writer.pages.concat()
}

/// Writes a table's definition and rows. `map_row` is the row of page
/// 3 that will hold its page map. Returns its data pages.
fn write_table(writer: &mut Writer, table: &JetTable, def_page: u32, map_row: usize) -> Vec<u32> {
    let definition = definition(table, pointer(3, u8::try_from(map_row).unwrap()));
    let mut number = def_page;
    let mut chunks = definition.chunks(PAGE - 8).peekable();
    while let Some(chunk) = chunks.next() {
        let next = if chunks.peek().is_some() {
            writer.add_page()
        } else {
            0
        };
        let page = &mut writer.pages[number as usize];
        page[0] = 0x02;
        page[1] = 0x01;
        page[4..8].copy_from_slice(&next.to_le_bytes());
        page[8..8 + chunk.len()].copy_from_slice(chunk);
        number = next;
    }
    rows::write(writer, table, def_page)
}

/// A table definition: a fixed block, one entry per column, then the
/// column names.
fn definition(table: &JetTable, map: u32) -> Vec<u8> {
    let variable = table
        .columns
        .iter()
        .filter(|(_, kind)| rows::is_variable(*kind))
        .count();
    let mut def = vec![0_u8; 55];
    def[8..12].copy_from_slice(&u32::try_from(table.rows.len()).unwrap().to_le_bytes());
    def[32] = 0x4E;
    let count = u16::try_from(table.columns.len()).unwrap().to_le_bytes();
    def[33..35].copy_from_slice(&count);
    def[35..37].copy_from_slice(&u16::try_from(variable).unwrap().to_le_bytes());
    def[37..39].copy_from_slice(&count);
    def[47..51].copy_from_slice(&map.to_le_bytes());
    def[51..55].copy_from_slice(&map.to_le_bytes());

    let mut entries = Vec::new();
    let (mut fixed_at, mut variable_at) = (0_u16, 0_u16);
    for (number, (name, kind)) in table.columns.iter().enumerate() {
        let mut entry = [0_u8; 25];
        entry[0] = *kind;
        entry[5..7].copy_from_slice(&u16::try_from(number).unwrap().to_le_bytes());
        entry[9..11].copy_from_slice(&u16::try_from(number).unwrap().to_le_bytes());
        let length = rows::fixed_length(*kind);
        if rows::is_variable(*kind) {
            entry[7..9].copy_from_slice(&variable_at.to_le_bytes());
            entry[15] = 0x02;
            variable_at += 1;
            let most: u16 = if *kind == TEXT { 510 } else { 0 };
            entry[23..25].copy_from_slice(&most.to_le_bytes());
        } else {
            entry[15] = 0x03;
            entry[21..23].copy_from_slice(&fixed_at.to_le_bytes());
            entry[23..25].copy_from_slice(&length.to_le_bytes());
            fixed_at += length;
        }
        let mut written_name = Vec::new();
        let units: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        written_name.extend_from_slice(&u16::try_from(units.len()).unwrap().to_le_bytes());
        written_name.extend_from_slice(&units);
        entries.push((entry, written_name));
    }
    if table.columns_listed_backwards {
        entries.reverse();
    }
    for (entry, _) in &entries {
        def.extend_from_slice(entry);
    }
    for (_, name) in &entries {
        def.extend_from_slice(name);
    }
    let length = u32::try_from(def.len()).unwrap().to_le_bytes();
    def[0..4].copy_from_slice(&length);
    def
}

/// Adds a table's page map as the next row of page 3: a bitmap in the
/// row, or the number of a page that holds the bitmap.
fn write_map(writer: &mut Writer, data: &[u32], on_its_own_page: bool) {
    let mut record;
    if on_its_own_page {
        let map_page = writer.add_page();
        let page = &mut writer.pages[map_page as usize];
        page[0] = 0x05;
        page[1] = 0x01;
        for number in data {
            page[4 + (*number / 8) as usize] |= 1 << (number % 8);
        }
        record = vec![1_u8];
        record.extend_from_slice(&map_page.to_le_bytes());
    } else {
        // The bitmap starts at page 0 and is long enough for the file.
        let highest = data.iter().max().copied().unwrap_or(0);
        record = vec![0_u8; 5 + (highest / 8) as usize + 1];
        for number in data {
            record[5 + (*number / 8) as usize] |= 1 << (number % 8);
        }
    }
    assert!(
        writer.add_record(3, &record, 0).is_some(),
        "the page maps of a test database fit on one page"
    );
}
