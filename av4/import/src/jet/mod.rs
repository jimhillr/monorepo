//! Reads the original's database file: a Microsoft Jet 4 file (an
//! Access 2000 `.mdb` under the name `.AV4DB`).
//!
//! This is a reader only, and only of what an AV4 database holds:
//! tables, their columns and their rows. It reads no index and no
//! query, and never writes. Why it is written here, and not taken from
//! a library or a helper program, is in
//! `docs/decisions/0002-read-the-original-database-in-rust.md`.

mod memo;
mod page;
mod row;
mod tdef;
mod text;
mod usage;

use page::{DATA_PAGE, PAGE, Pages};
use row::Field;
use tdef::{Column, TableDef};

use crate::table::{Column as NamedColumn, Table};
use crate::value::{Kind, Value};

/// What every Jet file starts with, after four bytes.
const ENGINE_NAME: &[u8] = b"Standard Jet DB\0";
/// Where the format number is. 0 is Jet 3, 1 is Jet 4.
const FORMAT_AT: usize = 0x14;
/// The page the list of tables is defined on.
const CATALOG_PAGE: u32 = 2;
/// A catalog row of this type is a table.
const TABLE: i64 = 1;
/// A catalog row with either of these marks is the database's own.
const SYSTEM: i64 = 0x8000_0002;
/// The part of a catalog row's id that is a page number.
const PAGE_NUMBER: i64 = 0x00FF_FFFF;

/// Why a file could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The file is not a database of this family at all.
    #[error("this file is not an AV4 database")]
    NotADatabase,
    /// The file is in the format before Jet 4.
    #[error("this database is in an older file format than this version of AV4 can open")]
    OlderFormat,
    /// The file is in a format after Jet 4.
    #[error("this database is in a newer file format than this version of AV4 can open")]
    NewerFormat,
    /// Something in the file does not add up.
    #[error("this database file is damaged or cannot be read")]
    Damaged,
}

/// An open database file.
pub struct Database {
    pages: Pages,
    /// Each table's name and the page its definition starts on.
    catalog: Vec<(String, u32)>,
}

impl Database {
    /// Opens a database from the bytes of its file.
    ///
    /// # Errors
    ///
    /// Fails when the bytes are not a Jet 4 database, or its list of
    /// tables cannot be read.
    pub fn open(bytes: Vec<u8>) -> Result<Self, Error> {
        if bytes.get(4..4 + ENGINE_NAME.len()) != Some(ENGINE_NAME) {
            return Err(Error::NotADatabase);
        }
        match bytes.get(FORMAT_AT) {
            Some(0) => return Err(Error::OlderFormat),
            Some(1) => {}
            Some(_) => return Err(Error::NewerFormat),
            None => return Err(Error::Damaged),
        }
        let pages = Pages::new(bytes);
        let mut database = Self {
            pages,
            catalog: Vec::new(),
        };
        database.catalog = database.read_catalog()?;
        Ok(database)
    }

    /// The names of the tables people made (not the database's own).
    pub fn table_names(&self) -> impl Iterator<Item = &str> {
        self.catalog.iter().map(|(name, _)| name.as_str())
    }

    /// Reads a table by name, whatever its letter case. `None` when the
    /// database has no such table.
    ///
    /// # Errors
    ///
    /// Fails when the table is there and cannot be read.
    pub fn table(&self, name: &str) -> Result<Option<Table>, Error> {
        let Some((_, page)) = self
            .catalog
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
        else {
            return Ok(None);
        };
        self.read_table(*page).map(Some)
    }

    /// The tables listed in the database's own catalog table.
    fn read_catalog(&self) -> Result<Vec<(String, u32)>, Error> {
        let table = self.read_table(CATALOG_PAGE)?;
        let column = |name: &str| {
            table
                .columns
                .iter()
                .position(|known| known.name == name)
                .ok_or(Error::Damaged)
        };
        let (id, name, kind, flags) = (
            column("Id")?,
            column("Name")?,
            column("Type")?,
            column("Flags")?,
        );
        let mut tables = Vec::new();
        for row in &table.rows {
            let is_table = row[kind].as_int() == Some(TABLE);
            let is_system = row[flags].as_int().unwrap_or(0) & SYSTEM != 0;
            if is_table && !is_system {
                let page = row[id].as_int().ok_or(Error::Damaged)? & PAGE_NUMBER;
                let page = u32::try_from(page).map_err(|_| Error::Damaged)?;
                tables.push((row[name].text().to_owned(), page));
            }
        }
        Ok(tables)
    }

    /// Reads the table whose definition starts on a page.
    fn read_table(&self, def_page: u32) -> Result<Table, Error> {
        let def = tdef::read(&self.pages, def_page)?;
        let mut rows = Vec::new();
        for number in usage::pages_of(&self.pages, def.used_pages)? {
            // A page the table lists and the file does not have means
            // the file was cut short. A page that now belongs to
            // something else holds no rows of this table.
            let page = self.pages.page(number)?;
            if page.first() != Some(&DATA_PAGE) || page::u32_at(page, 4)? != def_page {
                continue;
            }
            for index in 0..page::row_count(page)? {
                let slot = page::row_slot(page, index)?;
                if slot.deleted {
                    continue;
                }
                let stored = page::slice(page, slot.start, slot.end)?;
                let stored = if slot.moved {
                    self.moved_row(stored)?
                } else {
                    stored
                };
                rows.push(self.values(stored, &def)?);
            }
        }
        Ok(Table {
            columns: def
                .columns
                .iter()
                .map(|column| NamedColumn {
                    name: column.name.clone(),
                    kind: kind_of(column.kind),
                })
                .collect(),
            rows,
        })
    }

    /// A row that outgrew its page leaves a pointer behind. This
    /// follows it to the row.
    fn moved_row(&self, pointer: &[u8]) -> Result<&[u8], Error> {
        let mut pointer = page::u32_at(pointer, 0)?;
        // A pointer can lead to another pointer, but not for ever.
        for _ in 0..=self.pages.count() {
            let page = self.pages.page(pointer >> 8)?;
            let slot = page::row_slot(page, (pointer & 0xFF) as usize)?;
            let stored = page::slice(page, slot.start, slot.end)?;
            if !slot.moved {
                return Ok(stored);
            }
            pointer = page::u32_at(stored, 0)?;
        }
        Err(Error::Damaged)
    }

    /// One row's values.
    fn values(&self, stored: &[u8], def: &TableDef) -> Result<Vec<Value>, Error> {
        row::fields(stored, def)?
            .into_iter()
            .zip(&def.columns)
            .map(|(field, column)| match field {
                Field::Null => Ok(Value::Null),
                Field::YesNo(yes) => Ok(Value::Int(if yes { -1 } else { 0 })),
                Field::Bytes(bytes) => self.value(bytes, column),
            })
            .collect()
    }

    /// One value, from its stored bytes.
    fn value(&self, bytes: &[u8], column: &Column) -> Result<Value, Error> {
        Ok(match column.kind {
            0x02 => Value::Int(i64::from(*bytes.first().ok_or(Error::Damaged)?)),
            0x03 => Value::Int(i64::from(page::u16_at(bytes, 0)?.cast_signed())),
            0x04 => Value::Int(i64::from(page::u32_at(bytes, 0)?.cast_signed())),
            0x05 => Value::Money(i64::from_le_bytes(page::eight_at(bytes, 0)?)),
            0x06 => Value::Real(f64::from(f32::from_le_bytes(page::four_at(bytes, 0)?))),
            0x07 => Value::Real(f64::from_le_bytes(page::eight_at(bytes, 0)?)),
            0x08 => Value::Date(f64::from_le_bytes(page::eight_at(bytes, 0)?)),
            0x0A => Value::Text(text::decode(bytes)),
            0x0C => Value::Text(text::decode(&memo::read(&self.pages, bytes)?)),
            _ => Value::Other,
        })
    }
}

/// The kind of a column, from its Jet type code.
fn kind_of(code: u8) -> Kind {
    match code {
        0x01..=0x04 => Kind::Int,
        0x05 => Kind::Money,
        0x06 | 0x07 => Kind::Real,
        0x08 => Kind::Date,
        0x0A => Kind::Text,
        0x0C => Kind::Memo,
        _ => Kind::Other,
    }
}

/// The size of a page, for the code that makes test databases.
pub const PAGE_SIZE: usize = PAGE;
