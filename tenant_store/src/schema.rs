//! [`Table`]: a product's table, and the migration that makes it with
//! `tenant` first in its key and in every index (decision 0021 item 2).

use std::fmt::Write as _;

use crate::error::{Error, plain_name};

/// The column every table starts with. A product's own columns can't use
/// the name.
pub const TENANT_COLUMN: &str = "tenant";

/// A column's SQLite type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Integer,
    Real,
}

impl Kind {
    fn sql(self) -> &'static str {
        match self {
            Self::Text => "TEXT",
            Self::Integer => "INTEGER",
            Self::Real => "REAL",
        }
    }
}

/// One of a product's columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    pub name: &'static str,
    pub kind: Kind,
    /// `NOT NULL` when true.
    pub required: bool,
}

impl Column {
    #[must_use]
    pub const fn new(name: &'static str, kind: Kind) -> Self {
        Self {
            name,
            kind,
            required: true,
        }
    }

    #[must_use]
    pub const fn optional(name: &'static str, kind: Kind) -> Self {
        Self {
            name,
            kind,
            required: false,
        }
    }
}

/// An index; the migration puts `tenant` in front of its columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Index {
    pub name: &'static str,
    pub columns: &'static [&'static str],
}

/// A product's table, shared by every tenant and keyed by tenant first.
/// Declare it as a `static` next to the code that uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    pub name: &'static str,
    pub columns: &'static [Column],
    /// The primary key after `tenant`, at least one column.
    pub key: &'static [&'static str],
    pub indexes: &'static [Index],
}

impl Table {
    /// Checks the names are plain, the key and indexes name its columns,
    /// and no column of its own is called `tenant`.
    ///
    /// # Errors
    ///
    /// [`Error::BadName`] or [`Error::BadTable`].
    pub fn check(&self) -> Result<(), Error> {
        plain_name(self.name)?;
        let bad = |message: String| Error::BadTable {
            table: self.name.to_owned(),
            message,
        };
        if self.columns.is_empty() {
            return Err(bad("has no columns".to_owned()));
        }
        for (i, column) in self.columns.iter().enumerate() {
            plain_name(column.name)?;
            if column.name == TENANT_COLUMN {
                return Err(bad(
                    "declares `tenant` itself; the store adds it to every table".to_owned(),
                ));
            }
            if self.columns[..i].iter().any(|c| c.name == column.name) {
                return Err(bad(format!("lists `{}` twice", column.name)));
            }
        }
        if self.key.is_empty() {
            return Err(bad("has no key after `tenant`".to_owned()));
        }
        for index in self.indexes {
            plain_name(index.name)?;
            if index.columns.is_empty() {
                return Err(bad(format!("index `{}` has no columns", index.name)));
            }
        }
        let indexed = self.indexes.iter().flat_map(|i| i.columns.iter());
        for name in self.key.iter().chain(indexed) {
            if !self.has(name) {
                return Err(bad(format!("has no column `{name}`")));
            }
        }
        Ok(())
    }

    /// Whether `name` is one of its own columns.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.columns.iter().any(|c| c.name == name)
    }

    /// The table's own column names, in order, without `tenant`.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.columns.iter().map(|c| c.name)
    }

    pub(crate) fn column(&self, name: &str) -> Result<&'static str, Error> {
        self.columns
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.name)
            .ok_or_else(|| Error::UnknownColumn {
                table: self.name.to_owned(),
                column: name.to_owned(),
            })
    }

    fn create(&self) -> String {
        let t = self.name;
        let mut lines = vec![format!("  {TENANT_COLUMN} TEXT NOT NULL")];
        for c in self.columns {
            let null = if c.required { " NOT NULL" } else { "" };
            lines.push(format!("  {} {}{null}", c.name, c.kind.sql()));
        }
        lines.push(format!(
            "  PRIMARY KEY ({TENANT_COLUMN}, {})",
            self.key.join(", ")
        ));
        let mut sql = format!(
            "CREATE TABLE IF NOT EXISTS {t} (\n{}\n);\n",
            lines.join(",\n")
        );
        for index in self.indexes {
            let _ = writeln!(
                sql,
                "CREATE INDEX IF NOT EXISTS {} ON {t} ({TENANT_COLUMN}, {});",
                index.name,
                index.columns.join(", ")
            );
        }
        sql
    }
}

/// The D1 migration that makes `tables` and the [`crate::budget`] table.
/// A product commits it in its Worker's `migrations/` folder; it is safe
/// to run twice and next to other products' migrations.
///
/// # Errors
///
/// The first table [`Table::check`] refuses.
pub fn migration(tables: &[&Table]) -> Result<String, Error> {
    let mut sql = String::from(
        "-- Tenant-scoped tables (decision 0021), from tenant_store::migration.\n\
         -- Every table is keyed by tenant first; only tenant_store queries them.\n",
    );
    sql.push_str(crate::budget::MIGRATION);
    for table in tables {
        table.check()?;
        sql.push_str(&table.create());
    }
    Ok(sql)
}
