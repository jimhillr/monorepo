//! The query builders. Products describe what they want against a
//! [`Table`]; [`crate::Statement`] turns it into SQL. Names are checked against the table, and every value is a bound
//! parameter, so nothing a user typed is ever written into the SQL.

use std::fmt::Write as _;

use crate::error::{Error, plain_name};
use crate::requests::Part;
use crate::schema::{DELETED_AT, Table};
use crate::value::Value;

/// A comparison in a filter. Filters are joined with `AND`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    /// `IS NULL`; the filter's value is ignored.
    IsNull,
    /// `IS NOT NULL`; the filter's value is ignored.
    IsNotNull,
}

impl Op {
    /// Every op, for the tests that check every shape is scoped.
    pub const ALL: [Op; 8] = [
        Op::Eq,
        Op::Ne,
        Op::Lt,
        Op::Le,
        Op::Gt,
        Op::Ge,
        Op::IsNull,
        Op::IsNotNull,
    ];

    fn sql(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::Ne => "<>",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::IsNull => "IS NULL",
            Self::IsNotNull => "IS NOT NULL",
        }
    }
}

/// A sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Asc,
    Desc,
}

/// The column and value a [`crate::Scope`] pins a statement to, such as
/// `sample = 1`. It is never one of the table's declared columns, so no
/// query can set or filter it any other way.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pin {
    pub(crate) column: &'static str,
    pub(crate) value: Value,
}

/// The most values one [`Select::any_of`] takes: D1 binds at most 100
/// parameters a query, and the other filters need some of them.
pub const MAX_ANY_OF: usize = 90;

#[derive(Debug, Clone, PartialEq)]
struct Filter {
    column: String,
    test: Test,
    /// Made by the library itself, which may test the email on a request.
    library: bool,
}

/// What a filter asks of its column.
#[derive(Debug, Clone, PartialEq)]
enum Test {
    Compare(Op, Value),
    AnyOf(Vec<Value>),
}

impl Filter {
    fn compare(column: &str, op: Op, value: Value) -> Self {
        Self {
            column: column.to_owned(),
            test: Test::Compare(op, value),
            library: false,
        }
    }

    /// A test the library makes itself; `op` takes no value.
    fn library(column: &str, op: Op) -> Self {
        Self {
            library: true,
            ..Self::compare(column, op, Value::Null)
        }
    }
}

/// Collects the `?N` values in order.
#[derive(Default)]
pub(crate) struct Params(Vec<Value>);

impl Params {
    pub(crate) fn push(&mut self, value: Value) -> String {
        self.0.push(value);
        format!("?{}", self.0.len())
    }

    pub(crate) fn into_values(self) -> Vec<Value> {
        self.0
    }
}

/// `WHERE` and each filter, joined with `AND`, the pin first; nothing
/// without either. `library` lets the library's own statements name
/// `deleted_at`.
fn conditions(
    table: &Table,
    filters: &[Filter],
    pin: Option<&Pin>,
    library: bool,
    params: &mut Params,
) -> Result<String, Error> {
    let mut sql = String::new();
    if let Some(pin) = pin {
        plain_name(pin.column)?;
        let p = params.push(pin.value.clone());
        let _ = write!(sql, " WHERE {} = {p}", pin.column);
    }
    for f in filters {
        sql.push_str(if sql.is_empty() { " WHERE" } else { " AND" });
        let column = table.column_or_deleted_at(&f.column, library)?;
        if !f.library && table.has_part(column, Part::is_detail) {
            return Err(Error::BadQuery {
                message: format!(
                    "a query filters `{}` on `{column}`: find a person by account ID (PID-101)",
                    table.name
                ),
            });
        }
        match &f.test {
            Test::Compare(op @ (Op::IsNull | Op::IsNotNull), _) => {
                let _ = write!(sql, " {column} {}", op.sql());
            }
            Test::Compare(op, value) => {
                let p = params.push(value.clone());
                let _ = write!(sql, " {column} {} {p}", op.sql());
            }
            Test::AnyOf(values) => {
                if values.len() > MAX_ANY_OF {
                    return Err(Error::BadQuery {
                        message: format!(
                            "a query on `{}` lists {} values; {MAX_ANY_OF} is the most",
                            table.name,
                            values.len()
                        ),
                    });
                }
                let slots: Vec<String> = values.iter().map(|v| params.push(v.clone())).collect();
                let _ = write!(sql, " {column} IN ({})", slots.join(", "));
            }
        }
    }
    Ok(sql)
}

/// `SELECT` from one table.
#[derive(Debug, Clone, PartialEq)]
pub struct Select {
    table: &'static Table,
    columns: Vec<String>,
    filters: Vec<Filter>,
    order: Vec<(String, Order)>,
    limit: Option<u32>,
    count: bool,
    including_deleted: bool,
    pin: Option<Pin>,
}

impl Select {
    /// Every column of `table`, every row.
    #[must_use]
    pub fn all(table: &'static Table) -> Self {
        Self {
            table,
            columns: Vec::new(),
            filters: Vec::new(),
            order: Vec::new(),
            limit: None,
            count: false,
            including_deleted: false,
            pin: None,
        }
    }

    /// Only these columns.
    #[must_use]
    pub fn columns(mut self, columns: &[&str]) -> Self {
        self.columns = columns.iter().map(|&c| c.to_owned()).collect();
        self
    }

    #[must_use]
    pub fn filter(mut self, column: &str, op: Op, value: impl Into<Value>) -> Self {
        self.filters.push(Filter::compare(column, op, value.into()));
        self
    }

    /// Only the rows whose `column` is one of `values`, at most
    /// [`MAX_ANY_OF`] of them: one query for a list, where a loop of
    /// queries would run into D1's limit on queries a request. No values
    /// match no row. Ask in lots for a longer list.
    #[must_use]
    pub fn any_of<V: Into<Value>>(
        mut self,
        column: &str,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        self.filters.push(Filter {
            column: column.to_owned(),
            test: Test::AnyOf(values.into_iter().map(Into::into).collect()),
            library: false,
        });
        self
    }

    /// `column IS NULL` or `IS NOT NULL`, on any column of a request.
    pub(crate) fn library_filter(mut self, column: &str, op: Op) -> Self {
        self.filters.push(Filter::library(column, op));
        self
    }

    #[must_use]
    pub fn order_by(mut self, column: &str, order: Order) -> Self {
        self.order.push((column.to_owned(), order));
        self
    }

    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// `SELECT COUNT(*) AS n` instead of the columns.
    #[must_use]
    pub fn count(mut self) -> Self {
        self.count = true;
        self
    }

    pub(crate) fn pinned(mut self, pin: Pin) -> Self {
        self.pin = Some(pin);
        self
    }

    pub(crate) fn target(&self) -> &'static Table {
        self.table
    }

    /// Also the rows of owners who asked to delete, and lets the query
    /// name `deleted_at`. Only for the sweep, **Keep my account** and a
    /// restore (risk decision 0004): everything else must not see them.
    #[must_use]
    pub fn including_deleted(mut self) -> Self {
        self.including_deleted = true;
        self
    }

    pub(crate) fn sql(&self, params: &mut Params) -> Result<String, Error> {
        let t = self.table;
        t.check()?;
        let columns = if self.count {
            "COUNT(*) AS n".to_owned()
        } else if self.columns.is_empty() {
            t.names().collect::<Vec<_>>().join(", ")
        } else {
            self.columns
                .iter()
                .map(|c| t.column_or_deleted_at(c, self.including_deleted))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        };
        let mut sql = format!("SELECT {columns} FROM {}", t.name);
        let mut filters = self.filters.clone();
        if t.owner().is_some() && !self.including_deleted {
            filters.push(Filter::compare(DELETED_AT, Op::IsNull, Value::Null));
        }
        if !self.including_deleted && self.filters.iter().any(|f| f.column == DELETED_AT) {
            return Err(Error::UnknownColumn {
                table: t.name.to_owned(),
                column: DELETED_AT.to_owned(),
            });
        }
        let library = t.owner().is_some();
        sql.push_str(&conditions(
            t,
            &filters,
            self.pin.as_ref(),
            library,
            params,
        )?);
        if !self.order.is_empty() {
            let order = self
                .order
                .iter()
                .map(|(c, o)| {
                    t.column(c).map(|c| match o {
                        Order::Asc => format!("{c} ASC"),
                        Order::Desc => format!("{c} DESC"),
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let _ = write!(sql, " ORDER BY {}", order.join(", "));
        }
        if let Some(limit) = self.limit {
            let _ = write!(sql, " LIMIT {limit}");
        }
        Ok(sql)
    }
}

/// `INSERT` one row, or upsert it on its key.
#[derive(Debug, Clone, PartialEq)]
pub struct Insert {
    table: &'static Table,
    values: Vec<(String, Value)>,
    update_on_conflict: Option<Vec<String>>,
    pin: Option<Pin>,
    add_on_conflict: Vec<String>,
    /// Made by [`crate::requests::open`], which checked its end date.
    opened: bool,
}

impl Insert {
    #[must_use]
    pub fn row(table: &'static Table) -> Self {
        Self {
            table,
            values: Vec::new(),
            update_on_conflict: None,
            pin: None,
            add_on_conflict: Vec::new(),
            opened: false,
        }
    }

    #[must_use]
    pub fn value(mut self, column: &str, value: impl Into<Value>) -> Self {
        self.values.push((column.to_owned(), value.into()));
        self
    }

    /// When the table already has a row with this key, set these columns
    /// from the new row instead of failing.
    #[must_use]
    pub fn or_update(mut self, columns: &[&str]) -> Self {
        self.update_on_conflict = Some(columns.iter().map(|&c| c.to_owned()).collect());
        self
    }

    pub(crate) fn pinned(mut self, pin: Pin) -> Self {
        self.pin = Some(pin);
        self
    }

    /// When the table already has a row with this key, add these columns of
    /// the new row to it instead of failing: a counter.
    #[must_use]
    pub fn or_add(mut self, columns: &[&str]) -> Self {
        self.add_on_conflict = columns.iter().map(|&c| c.to_owned()).collect();
        self
    }

    pub(crate) fn target(&self) -> &'static Table {
        self.table
    }

    /// The value it gives `column`, if any.
    pub(crate) fn sets(&self, column: &str) -> Option<&Value> {
        self.values
            .iter()
            .find(|(c, _)| c == column)
            .map(|(_, v)| v)
    }

    /// Whether it changes the row it finds.
    pub(crate) fn renews(&self) -> bool {
        self.update_on_conflict
            .as_ref()
            .is_some_and(|c| !c.is_empty())
    }

    /// The row of a request or invitation that [`crate::requests::open`]
    /// checked, with its end date. A renewal replaces that and `details`.
    pub(crate) fn opened(
        mut self,
        column: &'static str,
        ends_at: Value,
        details: impl Iterator<Item = &'static str>,
    ) -> Self {
        self.opened = true;
        if let Some(update) = self.update_on_conflict.as_mut().filter(|c| !c.is_empty()) {
            for name in details.chain([column]) {
                if !update.iter().any(|c| c == name) {
                    update.push(name.to_owned());
                }
            }
        }
        self.value(column, ends_at)
    }

    pub(crate) fn sql(&self, params: &mut Params) -> Result<String, Error> {
        let t = self.table;
        t.check()?;
        if t.columns.iter().any(|c| c.part.is_some()) {
            let added = |c: &String| t.has_part(c, |_| true);
            if !self.opened || self.add_on_conflict.iter().any(added) {
                return Err(Error::BadQuery {
                    message: format!(
                        "a row in `{}` is written with requests::open (PID-103)",
                        t.name
                    ),
                });
            }
        }
        if self.values.is_empty() {
            return Err(Error::BadQuery {
                message: format!("an insert into `{}` sets no columns", t.name),
            });
        }
        let mut names = Vec::with_capacity(self.values.len());
        let mut slots = Vec::with_capacity(self.values.len());
        for (i, (column, value)) in self.values.iter().enumerate() {
            let column = t.column(column)?;
            if self.values[..i].iter().any(|(c, _)| c == column) {
                return Err(Error::BadQuery {
                    message: format!("an insert into `{}` sets `{column}` twice", t.name),
                });
            }
            names.push(column);
            slots.push(params.push(value.clone()));
        }
        if let Some(pin) = &self.pin {
            plain_name(pin.column)?;
            names.push(pin.column);
            slots.push(params.push(pin.value.clone()));
        }
        let mut sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            t.name,
            names.join(", "),
            slots.join(", ")
        );
        if self.update_on_conflict.is_some() || !self.add_on_conflict.is_empty() {
            let update = self.update_on_conflict.iter().flatten();
            let set = update
                .map(|c| t.column(c).map(|c| format!("{c} = excluded.{c}")))
                .chain(
                    self.add_on_conflict
                        .iter()
                        .map(|c| t.column(c).map(|c| format!("{c} = {c} + excluded.{c}"))),
                )
                .collect::<Result<Vec<_>, _>>()?;
            let action = if set.is_empty() {
                "DO NOTHING".to_owned()
            } else {
                // A pinned upsert only ever updates a row with the same
                // pin, so one scope never changes another scope's row.
                let only = self.pin.as_ref().map_or_else(String::new, |pin| {
                    format!(" WHERE {}.{c} = excluded.{c}", t.name, c = pin.column)
                });
                format!("DO UPDATE SET {}{only}", set.join(", "))
            };
            let _ = write!(sql, " ON CONFLICT ({}) {action}", t.key.join(", "));
        }
        Ok(sql)
    }
}

/// `UPDATE` the rows that match every filter (every row without one).
#[derive(Debug, Clone, PartialEq)]
pub struct Update {
    table: &'static Table,
    set: Vec<(String, Value)>,
    filters: Vec<Filter>,
    library: bool,
    pin: Option<Pin>,
}

impl Update {
    #[must_use]
    pub fn rows(table: &'static Table) -> Self {
        Self {
            table,
            set: Vec::new(),
            filters: Vec::new(),
            library: false,
            pin: None,
        }
    }

    /// An update the library makes itself, which may set and filter on
    /// `deleted_at` ([`crate::deletion`]).
    pub(crate) fn library(table: &'static Table) -> Self {
        Self {
            library: true,
            ..Self::rows(table)
        }
    }

    #[must_use]
    pub fn set(mut self, column: &str, value: impl Into<Value>) -> Self {
        self.set.push((column.to_owned(), value.into()));
        self
    }

    #[must_use]
    pub fn filter(mut self, column: &str, op: Op, value: impl Into<Value>) -> Self {
        self.filters.push(Filter::compare(column, op, value.into()));
        self
    }

    /// `column IS NULL` or `IS NOT NULL`, on any column of a request.
    pub(crate) fn library_filter(mut self, column: &str, op: Op) -> Self {
        self.filters.push(Filter::library(column, op));
        self
    }

    pub(crate) fn pinned(mut self, pin: Pin) -> Self {
        self.pin = Some(pin);
        self
    }

    pub(crate) fn target(&self) -> &'static Table {
        self.table
    }

    pub(crate) fn sql(&self, params: &mut Params) -> Result<String, Error> {
        let t = self.table;
        t.check()?;
        if self.set.is_empty() {
            return Err(Error::BadQuery {
                message: format!("an update of `{}` sets no columns", t.name),
            });
        }
        let part = self.set.iter().find(|(c, _)| t.has_part(c, |_| true));
        if let Some((column, _)) = part.filter(|_| !self.library) {
            return Err(Error::BadQuery {
                message: format!(
                    "an update of `{}` sets `{column}`, which only product_db::requests writes",
                    t.name
                ),
            });
        }
        let set = self
            .set
            .iter()
            .map(|(c, v)| {
                let c = t.column_or_deleted_at(c, self.library)?;
                Ok(format!("{c} = {}", params.push(v.clone())))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let mut sql = format!("UPDATE {} SET {}", t.name, set.join(", "));
        sql.push_str(&conditions(
            t,
            &self.filters,
            self.pin.as_ref(),
            self.library,
            params,
        )?);
        Ok(sql)
    }
}

/// `DELETE` the rows that match every filter (every row without one).
#[derive(Debug, Clone, PartialEq)]
pub struct Delete {
    table: &'static Table,
    filters: Vec<Filter>,
    pin: Option<Pin>,
}

impl Delete {
    #[must_use]
    pub fn rows(table: &'static Table) -> Self {
        Self {
            table,
            filters: Vec::new(),
            pin: None,
        }
    }

    #[must_use]
    pub fn filter(mut self, column: &str, op: Op, value: impl Into<Value>) -> Self {
        self.filters.push(Filter::compare(column, op, value.into()));
        self
    }

    /// `column IS NULL` or `IS NOT NULL`, on any column of a request.
    pub(crate) fn library_filter(mut self, column: &str, op: Op) -> Self {
        self.filters.push(Filter::library(column, op));
        self
    }

    pub(crate) fn pinned(mut self, pin: Pin) -> Self {
        self.pin = Some(pin);
        self
    }

    pub(crate) fn target(&self) -> &'static Table {
        self.table
    }

    pub(crate) fn sql(&self, params: &mut Params) -> Result<String, Error> {
        let t = self.table;
        t.check()?;
        let mut sql = format!("DELETE FROM {}", t.name);
        sql.push_str(&conditions(
            t,
            &self.filters,
            self.pin.as_ref(),
            false,
            params,
        )?);
        Ok(sql)
    }
}
