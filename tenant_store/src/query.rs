//! The query builders. Products describe what they want against a
//! [`Table`]; [`crate::Scope`] turns it into SQL that binds the tenant as
//! `?1`. Names are checked against the table, and every value is a bound
//! parameter, so nothing a user typed is ever written into the SQL.

use std::fmt::Write as _;

use crate::error::Error;
use crate::schema::{TENANT_COLUMN, Table};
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

#[derive(Debug, Clone, PartialEq)]
struct Filter {
    column: String,
    op: Op,
    value: Value,
}

/// Collects the `?N` values in order, with the tenant as `?1`.
pub(crate) struct Params(Vec<Value>);

impl Params {
    pub(crate) fn new(tenant: &str) -> Self {
        Self(vec![Value::Text(tenant.to_owned())])
    }

    pub(crate) fn push(&mut self, value: Value) -> String {
        self.0.push(value);
        format!("?{}", self.0.len())
    }

    pub(crate) fn into_values(self) -> Vec<Value> {
        self.0
    }
}

/// `WHERE tenant = ?1` and then each filter.
fn conditions(table: &Table, filters: &[Filter], params: &mut Params) -> Result<String, Error> {
    let mut sql = format!(" WHERE {TENANT_COLUMN} = ?1");
    for f in filters {
        let column = table.column(&f.column)?;
        match f.op {
            Op::IsNull | Op::IsNotNull => {
                let _ = write!(sql, " AND {column} {}", f.op.sql());
            }
            op => {
                let p = params.push(f.value.clone());
                let _ = write!(sql, " AND {column} {} {p}", op.sql());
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
}

impl Select {
    /// Every column of `table` (without `tenant`), every row of the tenant.
    #[must_use]
    pub fn all(table: &'static Table) -> Self {
        Self {
            table,
            columns: Vec::new(),
            filters: Vec::new(),
            order: Vec::new(),
            limit: None,
            count: false,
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
        self.filters.push(Filter {
            column: column.to_owned(),
            op,
            value: value.into(),
        });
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
                .map(|c| t.column(c))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        };
        let mut sql = format!("SELECT {columns} FROM {}", t.name);
        sql.push_str(&conditions(t, &self.filters, params)?);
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
}

impl Insert {
    #[must_use]
    pub fn row(table: &'static Table) -> Self {
        Self {
            table,
            values: Vec::new(),
            update_on_conflict: None,
        }
    }

    #[must_use]
    pub fn value(mut self, column: &str, value: impl Into<Value>) -> Self {
        self.values.push((column.to_owned(), value.into()));
        self
    }

    /// When the tenant already has a row with this key, set these columns
    /// from the new row instead of failing.
    #[must_use]
    pub fn or_update(mut self, columns: &[&str]) -> Self {
        self.update_on_conflict = Some(columns.iter().map(|&c| c.to_owned()).collect());
        self
    }

    pub(crate) fn target(&self) -> &'static Table {
        self.table
    }

    pub(crate) fn sql(&self, params: &mut Params) -> Result<String, Error> {
        let t = self.table;
        t.check()?;
        if self.values.is_empty() {
            return Err(Error::BadQuery {
                message: format!("an insert into `{}` sets no columns", t.name),
            });
        }
        let mut names = vec![TENANT_COLUMN];
        let mut slots = vec!["?1".to_owned()];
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
        let mut sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            t.name,
            names.join(", "),
            slots.join(", ")
        );
        if let Some(update) = &self.update_on_conflict {
            let set = update
                .iter()
                .map(|c| t.column(c).map(|c| format!("{c} = excluded.{c}")))
                .collect::<Result<Vec<_>, _>>()?;
            let action = if set.is_empty() {
                "DO NOTHING".to_owned()
            } else {
                format!("DO UPDATE SET {}", set.join(", "))
            };
            let _ = write!(
                sql,
                " ON CONFLICT ({TENANT_COLUMN}, {}) {action}",
                t.key.join(", ")
            );
        }
        Ok(sql)
    }
}

/// `UPDATE` the tenant's rows that match every filter.
#[derive(Debug, Clone, PartialEq)]
pub struct Update {
    table: &'static Table,
    set: Vec<(String, Value)>,
    filters: Vec<Filter>,
}

impl Update {
    #[must_use]
    pub fn rows(table: &'static Table) -> Self {
        Self {
            table,
            set: Vec::new(),
            filters: Vec::new(),
        }
    }

    #[must_use]
    pub fn set(mut self, column: &str, value: impl Into<Value>) -> Self {
        self.set.push((column.to_owned(), value.into()));
        self
    }

    #[must_use]
    pub fn filter(mut self, column: &str, op: Op, value: impl Into<Value>) -> Self {
        self.filters.push(Filter {
            column: column.to_owned(),
            op,
            value: value.into(),
        });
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
        let set = self
            .set
            .iter()
            .map(|(c, v)| {
                let c = t.column(c)?;
                Ok(format!("{c} = {}", params.push(v.clone())))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let mut sql = format!("UPDATE {} SET {}", t.name, set.join(", "));
        sql.push_str(&conditions(t, &self.filters, params)?);
        Ok(sql)
    }
}

/// `DELETE` the tenant's rows that match every filter.
#[derive(Debug, Clone, PartialEq)]
pub struct Delete {
    table: &'static Table,
    filters: Vec<Filter>,
}

impl Delete {
    #[must_use]
    pub fn rows(table: &'static Table) -> Self {
        Self {
            table,
            filters: Vec::new(),
        }
    }

    #[must_use]
    pub fn filter(mut self, column: &str, op: Op, value: impl Into<Value>) -> Self {
        self.filters.push(Filter {
            column: column.to_owned(),
            op,
            value: value.into(),
        });
        self
    }

    pub(crate) fn target(&self) -> &'static Table {
        self.table
    }

    pub(crate) fn sql(&self, params: &mut Params) -> Result<String, Error> {
        let t = self.table;
        t.check()?;
        let mut sql = format!("DELETE FROM {}", t.name);
        sql.push_str(&conditions(t, &self.filters, params)?);
        Ok(sql)
    }
}
