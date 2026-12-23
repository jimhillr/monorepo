//! [`Scope`]: pins every statement on some of a product's tables to one
//! value of a column those tables carry but don't declare, such as the
//! `sample` row rule of [`auth_sdk` decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
//! item 6: a persona session reads and writes only rows marked `sample`,
//! and a real session never does.
//!
//! The product wraps its store once per request, so no query can forget
//! the rule:
//!
//! ```
//! use product_db::{Column, Kind, Scope, Select, Statement, Table};
//!
//! static LEARNERS: Table = Table {
//!     name: "learners",
//!     columns: &[Column::new("id", Kind::Text)],
//!     key: &["id"],
//!     indexes: &[],
//! };
//! const SAMPLE_TABLES: &[&str] = &["learners"];
//!
//! let persona = Scope::new("sample", 1, SAMPLE_TABLES);
//! let query = persona.select(&Select::all(&LEARNERS));
//! let statement = Statement::select(&query).unwrap();
//! assert_eq!(statement.sql(), "SELECT id FROM learners WHERE sample = ?1");
//! ```
//!
//! - A `SELECT`, `UPDATE` or `DELETE` gets `<column> = <value>` before its
//!   own filters.
//! - An `INSERT` writes the column, and its upsert only updates a row with
//!   the same value (`ON CONFLICT ... DO UPDATE ... WHERE t.c = excluded.c`).
//! - The column isn't one of the table's declared columns, so no query can
//!   set or filter it any other way, and the migration that adds it gives
//!   it a default (`NOT NULL DEFAULT 0`).
//! - A table not in the list is left as it is (the budget table, or a
//!   table the product keeps outside the rule).

use crate::query::Pin;
use crate::{Delete, Insert, Select, Update, Value, Write};

/// One column's value, pinned on the tables named.
#[derive(Debug, Clone, PartialEq)]
pub struct Scope {
    column: &'static str,
    value: Value,
    tables: &'static [&'static str],
}

impl Scope {
    /// Pins `column` to `value` on `tables`.
    #[must_use]
    pub fn new(
        column: &'static str,
        value: impl Into<Value>,
        tables: &'static [&'static str],
    ) -> Self {
        Self {
            column,
            value: value.into(),
            tables,
        }
    }

    /// The column it pins.
    #[must_use]
    pub fn column(&self) -> &'static str {
        self.column
    }

    /// The value it pins the column to.
    #[must_use]
    pub fn value(&self) -> &Value {
        &self.value
    }

    /// Whether statements on `table` are pinned.
    #[must_use]
    pub fn covers(&self, table: &str) -> bool {
        self.tables.contains(&table)
    }

    fn pin(&self) -> Pin {
        Pin {
            column: self.column,
            value: self.value.clone(),
        }
    }

    /// `query`, pinned if its table is covered.
    #[must_use]
    pub fn select(&self, query: &Select) -> Select {
        let query = query.clone();
        if self.covers(query.target().name) {
            query.pinned(self.pin())
        } else {
            query
        }
    }

    /// `write`, pinned if its table is covered.
    #[must_use]
    pub fn write(&self, write: &Write) -> Write {
        match write {
            Write::Insert(q) => Write::Insert(self.insert(q)),
            Write::Update(q) => Write::Update(self.update(q)),
            Write::Delete(q) => Write::Delete(self.delete(q)),
        }
    }

    /// Every write in `writes`, pinned.
    #[must_use]
    pub fn writes(&self, writes: &[Write]) -> Vec<Write> {
        writes.iter().map(|w| self.write(w)).collect()
    }

    fn insert(&self, query: &Insert) -> Insert {
        let query = query.clone();
        if self.covers(query.target().name) {
            query.pinned(self.pin())
        } else {
            query
        }
    }

    fn update(&self, query: &Update) -> Update {
        let query = query.clone();
        if self.covers(query.target().name) {
            query.pinned(self.pin())
        } else {
            query
        }
    }

    fn delete(&self, query: &Delete) -> Delete {
        let query = query.clone();
        if self.covers(query.target().name) {
            query.pinned(self.pin())
        } else {
            query
        }
    }
}
