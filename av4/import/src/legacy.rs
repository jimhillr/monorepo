//! The original's database, read into memory: the layout it states and
//! the tables the import carries over.

use std::collections::BTreeMap;

use crate::columns::{CARD_COLUMNS, TABLES, VERSION_COLUMN, VERSION_TABLE};
use crate::jet::{self, Database};
use crate::layout::Stated;
use crate::table::Table;
use crate::value::Value;

/// The original's database in memory.
#[derive(Clone, Debug, PartialEq)]
pub struct Legacy {
    /// What the database says its layout is.
    pub stated: Stated,
    /// How many customers had anything in a card column. The values
    /// themselves are dropped as the table comes in.
    pub customers_with_card_details: usize,
    /// The tables, by lower-case name.
    tables: BTreeMap<String, Table>,
}

impl Legacy {
    /// A database with no tables yet, stating a layout.
    #[must_use]
    pub fn new(stated: Stated) -> Self {
        Self {
            stated,
            customers_with_card_details: 0,
            tables: BTreeMap::new(),
        }
    }

    /// Reads the layout number and every table the import carries
    /// over. Other tables (report scratch tables, Palm sync) are not
    /// read at all.
    ///
    /// # Errors
    ///
    /// Fails when a table cannot be read.
    pub fn read(database: &Database) -> Result<Self, jet::Error> {
        let stated = match database.table(VERSION_TABLE)? {
            None => Stated::NoTable,
            Some(table) => table
                .rows
                .first()
                .and_then(|row| table.value(row, VERSION_COLUMN).as_int())
                .map_or(Stated::NoNumber, Stated::Layout),
        };
        let mut legacy = Self::new(stated);
        for map in TABLES {
            if let Some(table) = database.table(map.legacy)? {
                legacy.insert(map.legacy, table);
            }
        }
        Ok(legacy)
    }

    /// Adds a table. The card columns of Customers are counted and
    /// removed here, so nothing past this point can hold them.
    pub fn insert(&mut self, name: &str, mut table: Table) {
        if name.eq_ignore_ascii_case("Customers") {
            self.customers_with_card_details += strip_card_columns(&mut table);
        }
        self.tables.insert(name.to_ascii_lowercase(), table);
    }

    /// A table, whatever the letter case of its name.
    #[must_use]
    pub fn table(&self, name: &str) -> Option<&Table> {
        self.tables.get(&name.to_ascii_lowercase())
    }

    /// A table to change. One the database lacks is made, empty.
    pub fn table_mut(&mut self, name: &str) -> &mut Table {
        self.tables.entry(name.to_ascii_lowercase()).or_default()
    }

    /// Every table, to change.
    pub fn tables_mut(&mut self) -> impl Iterator<Item = &mut Table> {
        self.tables.values_mut()
    }
}

/// Removes the card columns and returns how many rows had something in
/// one of them. Only whether a value is there is looked at.
fn strip_card_columns(table: &mut Table) -> usize {
    let indexes: Vec<usize> = CARD_COLUMNS
        .iter()
        .filter_map(|name| table.column(name))
        .collect();
    let holds_something = |value: &Value| match value {
        Value::Null => false,
        Value::Text(text) => !text.trim().is_empty(),
        _ => true,
    };
    let rows_with_cards = table
        .rows
        .iter()
        .filter(|row| {
            indexes
                .iter()
                .any(|index| row.get(*index).is_some_and(holds_something))
        })
        .count();
    let mut keep = vec![true; table.columns.len()];
    for index in indexes {
        keep[index] = false;
    }
    let mut flags = keep.iter();
    table
        .columns
        .retain(|_| flags.next().copied().unwrap_or(true));
    for row in &mut table.rows {
        let mut flags = keep.iter();
        row.retain(|_| flags.next().copied().unwrap_or(true));
    }
    rows_with_cards
}
