//! [`Scope`] turns queries into [`Statement`]s for one tenant, and
//! [`check_scoped`] is the rule every statement must pass before it is
//! sent (decision 0021 item 3, FDBK-011).

use crate::error::Error;
use crate::query::{Delete, Insert, Params, Select, Update};
use crate::schema::TENANT_COLUMN;
use crate::tenant::Tenant;
use crate::value::Value;

/// One statement and its `?N` values, in order, with the tenant as `?1`.
/// Only this library makes them, so a product can't send raw SQL.
#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    sql: String,
    values: Vec<Value>,
}

impl Statement {
    pub(crate) fn new(sql: String, params: Params) -> Self {
        Self {
            sql,
            values: params.into_values(),
        }
    }

    #[must_use]
    pub fn sql(&self) -> &str {
        &self.sql
    }

    #[must_use]
    pub fn values(&self) -> &[Value] {
        &self.values
    }
}

/// The queries of one tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    tenant: Tenant,
}

impl Scope {
    #[must_use]
    pub fn new(tenant: Tenant) -> Self {
        Self { tenant }
    }

    #[must_use]
    pub fn tenant(&self) -> &Tenant {
        &self.tenant
    }

    /// # Errors
    ///
    /// A bad table or a column it doesn't have.
    pub fn select(&self, query: &Select) -> Result<Statement, Error> {
        self.build(|p| query.sql(p))
    }

    /// # Errors
    ///
    /// A bad table, a column it doesn't have, or no values.
    pub fn insert(&self, query: &Insert) -> Result<Statement, Error> {
        self.build(|p| query.sql(p))
    }

    /// # Errors
    ///
    /// A bad table, a column it doesn't have, or nothing to set.
    pub fn update(&self, query: &Update) -> Result<Statement, Error> {
        self.build(|p| query.sql(p))
    }

    /// # Errors
    ///
    /// A bad table or a column it doesn't have.
    pub fn delete(&self, query: &Delete) -> Result<Statement, Error> {
        self.build(|p| query.sql(p))
    }

    pub(crate) fn build(
        &self,
        sql: impl FnOnce(&mut Params) -> Result<String, Error>,
    ) -> Result<Statement, Error> {
        let mut params = Params::new(self.tenant.as_str());
        let sql = sql(&mut params)?;
        let statement = Statement::new(sql, params);
        check_scoped(&statement, &self.tenant)?;
        Ok(statement)
    }
}

/// The isolation rule: `statement` is one `SELECT`, `INSERT`, `UPDATE` or
/// `DELETE` on one table, binds `tenant` as `?1`, and limits itself to the
/// tenant's rows: `WHERE tenant = ?1` right after its table (or `SET`
/// list), every other condition joined with `AND`, or an insert whose
/// first column is `tenant` with the value `?1`. Nothing else is sent.
///
/// # Errors
///
/// [`Error::Unscoped`] for anything else.
pub fn check_scoped(statement: &Statement, tenant: &Tenant) -> Result<(), Error> {
    let sql = statement.sql.as_str();
    let refuse = || Error::Unscoped {
        sql: sql.to_owned(),
    };
    if statement.values.first() != Some(&Value::Text(tenant.as_str().to_owned())) {
        return Err(refuse());
    }
    // One statement, no comments, no subqueries, no other joins.
    let upper = sql.to_ascii_uppercase();
    let words: Vec<&str> = upper
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .collect();
    let banned = [
        "OR",
        "UNION",
        "JOIN",
        "ATTACH",
        "PRAGMA",
        "WITH",
        "EXCEPT",
        "INTERSECT",
    ];
    if sql.contains(';')
        || sql.contains("--")
        || sql.contains("/*")
        || sql.contains('\'')
        || sql.contains('"')
        || words.iter().filter(|w| **w == "SELECT").count()
            > usize::from(words.first() == Some(&"SELECT"))
        || words.iter().any(|w| banned.contains(w))
    {
        return Err(refuse());
    }
    let ok = match words.first().copied() {
        Some("SELECT") => after_table(sql, " FROM ").is_some_and(scoped_where),
        Some("DELETE") => sql
            .strip_prefix("DELETE FROM ")
            .and_then(|rest| skip_name(rest))
            .is_some_and(scoped_where),
        Some("UPDATE") => sql
            .strip_prefix("UPDATE ")
            .and_then(skip_name)
            .and_then(|rest| rest.strip_prefix(" SET "))
            .and_then(|set| set.find(" WHERE ").map(|at| &set[at..]))
            .is_some_and(scoped_where),
        Some("INSERT") => {
            sql.strip_prefix("INSERT INTO ")
                .and_then(skip_name)
                .and_then(|rest| rest.strip_prefix(&format!(" ({TENANT_COLUMN}, ")))
                .and_then(|rest| {
                    rest.find(") VALUES (?1, ")
                        .or_else(|| rest.find(") VALUES (?1)"))
                })
                .is_some()
                && upper.matches(" WHERE ").count() == 0
        }
        _ => false,
    };
    // The tenant condition, once: a second could be an `OR`-free trick
    // that still reads other rows, so the whole statement has only one.
    let once = sql.matches(&format!("{TENANT_COLUMN} = ?1")).count() <= 1;
    if ok && once { Ok(()) } else { Err(refuse()) }
}

/// The text after `marker` and the plain table name that follows it.
fn after_table<'a>(sql: &'a str, marker: &str) -> Option<&'a str> {
    let at = sql.find(marker)?;
    skip_name(&sql[at + marker.len()..])
}

/// Drops a plain name from the front of `text`.
fn skip_name(text: &str) -> Option<&str> {
    let end = text
        .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
        .unwrap_or(text.len());
    (end > 0 && text.starts_with(|c: char| c.is_ascii_lowercase())).then(|| &text[end..])
}

/// `rest` starts with the tenant condition, which ends the statement or is
/// followed by `AND`, `ORDER BY` or `LIMIT`.
fn scoped_where(rest: &str) -> bool {
    rest.strip_prefix(&format!(" WHERE {TENANT_COLUMN} = ?1"))
        .is_some_and(|after| {
            after.is_empty()
                || after.starts_with(" AND ")
                || after.starts_with(" ORDER BY ")
                || after.starts_with(" LIMIT ")
        })
}
