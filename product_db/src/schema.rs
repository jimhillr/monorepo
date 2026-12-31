//! [`Table`]: a product's table, and the migration that makes it.

use std::fmt::Write as _;

use crate::error::{Error, plain_name};
use crate::requests::{self, Clock, OnClose, Part, Shape};

/// The column every owned table gets from [`migration`]: when the owner
/// asked to delete (unix ms), or `NULL`. Only the library reads or writes
/// it ([`crate::deletion`]); a product can't name it.
pub const DELETED_AT: &str = "deleted_at";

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

/// One of a table's columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    pub name: &'static str,
    pub kind: Kind,
    /// `NOT NULL` when true.
    pub required: bool,
    /// The person each row belongs to (their account ID), whose delete
    /// hides and then erases the row ([`crate::deletion`]).
    pub owner: bool,
    /// What it holds of a request or invitation ([`crate::requests`]).
    pub part: Option<Part>,
}

impl Column {
    #[must_use]
    pub const fn new(name: &'static str, kind: Kind) -> Self {
        Self {
            name,
            kind,
            required: true,
            owner: false,
            part: None,
        }
    }

    #[must_use]
    pub const fn optional(name: &'static str, kind: Kind) -> Self {
        Self {
            name,
            kind,
            required: false,
            owner: false,
            part: None,
        }
    }

    /// The owner column: the account ID of the person the row belongs to.
    /// A table with one gets soft delete (risk decision 0004): its rows
    /// are hidden from every [`crate::Select`] once the owner deletes,
    /// and erased by the daily sweep ([`crate::deletion::erase`]).
    #[must_use]
    pub const fn owner(name: &'static str, kind: Kind) -> Self {
        Self {
            name,
            kind,
            required: true,
            owner: true,
            part: None,
        }
    }

    const fn part(name: &'static str, kind: Kind, required: bool, part: Part) -> Self {
        Self {
            name,
            kind,
            required,
            owner: false,
            part: Some(part),
        }
    }

    /// The email on a request or invitation, for the person who answers
    /// it. Only a table of those may keep one (PID-102).
    #[must_use]
    pub const fn shared_email(name: &'static str) -> Self {
        Self::part(name, Kind::Text, false, Part::Email)
    }

    /// What to call the person, on a request or invitation.
    #[must_use]
    pub const fn shared_name(name: &'static str) -> Self {
        Self::part(name, Kind::Text, false, Part::Name)
    }

    /// The account ID of who asked: the table holds requests.
    #[must_use]
    pub const fn asker(name: &'static str) -> Self {
        Self::part(name, Kind::Text, true, Part::Asker)
    }

    /// The account ID of who accepted, empty until someone does: the
    /// table holds invitations.
    #[must_use]
    pub const fn invitee(name: &'static str) -> Self {
        Self::part(name, Kind::Text, false, Part::Invitee)
    }

    /// When a request or invitation closes by itself, kept in `clock`, and
    /// what closing one does to its row.
    #[must_use]
    pub const fn ends_at(name: &'static str, on_close: OnClose, clock: Clock) -> Self {
        Self::part(name, Kind::Integer, true, Part::EndsAt(on_close, clock))
    }
}

/// An index on some of a table's columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Index {
    pub name: &'static str,
    pub columns: &'static [&'static str],
}

/// A table in the product's own database. Declare it as a `static` next to
/// the code that uses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    pub name: &'static str,
    pub columns: &'static [Column],
    /// The primary key, at least one column.
    pub key: &'static [&'static str],
    pub indexes: &'static [Index],
}

impl Table {
    /// Checks the names are plain, the key and indexes name its columns,
    /// the name isn't one of the library's own tables, an owned table has
    /// one required owner column that leads its key or an index (so a
    /// delete finds the owner's rows without reading the whole table), a
    /// table of requests is declared whole ([`crate::requests`]), and no
    /// other column is named like an email or phone number (PID-102).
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
        let own = std::ptr::eq(self, &raw const crate::deletion::DELETIONS);
        if self.name == crate::budget::USAGE_TABLE
            || (!own && self.name == crate::deletion::DELETIONS.name)
        {
            return Err(bad(
                "is the name of one of the library's own tables".to_owned()
            ));
        }
        if self.columns.is_empty() {
            return Err(bad("has no columns".to_owned()));
        }
        for (i, column) in self.columns.iter().enumerate() {
            plain_name(column.name)?;
            if self.columns[..i].iter().any(|c| c.name == column.name) {
                return Err(bad(format!("lists `{}` twice", column.name)));
            }
            if column.name == DELETED_AT {
                return Err(bad(format!(
                    "has a column `{DELETED_AT}`, which soft delete keeps for itself"
                )));
            }
            if column.part != Some(Part::Email) && crate::contact::refused(self.name, column) {
                return Err(bad(format!(
                    "has a column `{}`, named like an email, mail address or phone number: \
                     PID-102 allows one only on an open request or invitation, declared with \
                     `Column::shared_email` (standards/docs/account-ids.md)",
                    column.name
                )));
            }
        }
        if self.key.is_empty() {
            return Err(bad("has no key".to_owned()));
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
        requests::check(self).map_err(bad)?;
        self.check_owner().map_err(bad)
    }

    /// The owner column's half of [`Self::check`].
    fn check_owner(&self) -> Result<(), String> {
        let owners: Vec<&Column> = self
            .columns
            .iter()
            .filter(|c| c.owner || self.owner() == Some(c.name))
            .collect();
        match owners.as_slice() {
            [] => {}
            [owner] => {
                // An invitation has no account until someone accepts it.
                if !owner.required && owner.part != Some(Part::Invitee) {
                    return Err(format!("owner column `{}` is optional", owner.name));
                }
                if owner.kind != Kind::Text {
                    return Err(format!(
                        "owner column `{}` isn't text (an account ID)",
                        owner.name
                    ));
                }
                if !requests::leads(self, owner.name) {
                    return Err(format!(
                        "owner column `{}` leads neither the key nor an index",
                        owner.name
                    ));
                }
            }
            _ => return Err("has more than one owner column".to_owned()),
        }
        Ok(())
    }

    /// Whether `name` is one of its columns.
    #[must_use]
    pub fn has(&self, name: &str) -> bool {
        self.columns.iter().any(|c| c.name == name)
    }

    /// The column names, in order.
    pub fn names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.columns.iter().map(|c| c.name)
    }

    /// The owner column's name, when the table has one. The account ID on
    /// a request or invitation whose row stays after closing is one too.
    #[must_use]
    pub fn owner(&self) -> Option<&'static str> {
        let declared = self.columns.iter().find(|c| c.owner).map(|c| c.name);
        declared.or_else(|| {
            Shape::of(self)
                .filter(Shape::keeps_ids)
                .map(|shape| shape.account)
        })
    }

    /// Whether `name` is a column of a request or invitation whose part
    /// `wanted` picks.
    pub(crate) fn has_part(&self, name: &str, wanted: fn(Part) -> bool) -> bool {
        self.columns
            .iter()
            .any(|c| c.name == name && c.part.is_some_and(wanted))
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

    /// [`Self::column`], and also `deleted_at` on an owned table when the
    /// library itself asks (`library`).
    pub(crate) fn column_or_deleted_at(
        &self,
        name: &str,
        library: bool,
    ) -> Result<&'static str, Error> {
        if library && name == DELETED_AT && self.owner().is_some() {
            Ok(DELETED_AT)
        } else {
            self.column(name)
        }
    }

    fn create(&self) -> String {
        let t = self.name;
        let mut lines: Vec<String> = self
            .columns
            .iter()
            .map(|c| {
                let null = if c.required { " NOT NULL" } else { "" };
                format!("  {} {}{null}", c.name, c.kind.sql())
            })
            .collect();
        if self.owner().is_some() {
            lines.push(format!("  {DELETED_AT} INTEGER"));
        }
        lines.push(format!("  PRIMARY KEY ({})", self.key.join(", ")));
        let mut sql = format!(
            "CREATE TABLE IF NOT EXISTS {t} (\n{}\n);\n",
            lines.join(",\n")
        );
        for index in self.indexes {
            let _ = writeln!(
                sql,
                "CREATE INDEX IF NOT EXISTS {} ON {t} ({});",
                index.name,
                index.columns.join(", ")
            );
        }
        sql
    }
}

/// The D1 migration that makes `tables` and the budget's usage table, and
/// the deletion records when any table has an owner. A product commits it
/// in its Worker's `migrations/` folder; it is safe to run twice.
///
/// # Errors
///
/// The first table [`Table::check`] refuses.
pub fn migration(tables: &[&Table]) -> Result<String, Error> {
    let mut sql = String::from("-- The product's own tables, from product_db::migration.\n");
    sql.push_str(crate::budget::MIGRATION);
    for table in tables {
        table.check()?;
        sql.push_str(&table.create());
    }
    if tables.iter().any(|t| t.owner().is_some()) {
        sql.push_str(crate::deletion::MIGRATION);
    }
    Ok(sql)
}

/// The one-time D1 migration that turns on soft delete for a table that
/// already exists without it: `table` now declares an owner column, and
/// this adds `deleted_at` and the deletion records. Commit it once, after
/// the migration that made the table; unlike [`migration`] it can't run
/// twice.
///
/// # Errors
///
/// [`Error::BadTable`] when `table` has no owner column, or what
/// [`Table::check`] refuses.
pub fn add_soft_delete(table: &Table) -> Result<String, Error> {
    table.check()?;
    if table.owner().is_none() {
        return Err(Error::BadTable {
            table: table.name.to_owned(),
            message: "has no owner column".to_owned(),
        });
    }
    Ok(format!(
        "-- Soft delete for {t}, from product_db::add_soft_delete.\n\
         ALTER TABLE {t} ADD COLUMN {DELETED_AT} INTEGER;\n{}",
        crate::deletion::MIGRATION,
        t = table.name
    ))
}
