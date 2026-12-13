//! [`Statement`]: what the builders make, and [`check_statement`], the rule
//! every statement passes before it is sent.

use crate::error::{Error, plain_name};
use crate::query::{Delete, Insert, Params, Select, Update};
use crate::value::Value;

/// One statement and its `?N` values, in order. Only this library makes
/// them, so a product can't send raw SQL.
#[derive(Debug, Clone, PartialEq)]
pub struct Statement {
    sql: String,
    values: Vec<Value>,
}

impl Statement {
    #[must_use]
    pub fn sql(&self) -> &str {
        &self.sql
    }

    #[must_use]
    pub fn values(&self) -> &[Value] {
        &self.values
    }

    /// Builds and checks a statement.
    pub(crate) fn build(
        sql: impl FnOnce(&mut Params) -> Result<String, Error>,
    ) -> Result<Self, Error> {
        let mut params = Params::default();
        let sql = sql(&mut params)?;
        let statement = Self {
            sql,
            values: params.into_values(),
        };
        check_statement(&statement)?;
        Ok(statement)
    }

    /// # Errors
    ///
    /// A bad table or a column it doesn't have.
    pub fn select(query: &Select) -> Result<Self, Error> {
        Self::build(|p| query.sql(p))
    }

    /// # Errors
    ///
    /// A bad table, a column it doesn't have, or no values.
    pub fn insert(query: &Insert) -> Result<Self, Error> {
        Self::build(|p| query.sql(p))
    }

    /// # Errors
    ///
    /// A bad table, a column it doesn't have, or nothing to set.
    pub fn update(query: &Update) -> Result<Self, Error> {
        Self::build(|p| query.sql(p))
    }

    /// # Errors
    ///
    /// A bad table or a column it doesn't have.
    pub fn delete(query: &Delete) -> Result<Self, Error> {
        Self::build(|p| query.sql(p))
    }
}

/// The rule: one `SELECT`, `INSERT`, `UPDATE` or `DELETE` on exactly one
/// table. No joins, subqueries, unions, `WITH`, `ATTACH` or `PRAGMA`, no
/// second statement, no comments, and no literals: every value is a bound
/// `?N`, and every `?N` has its value.
///
/// # Errors
///
/// [`Error::Refused`] for anything else.
pub fn check_statement(statement: &Statement) -> Result<(), Error> {
    let sql = statement.sql.as_str();
    let refuse = || Error::Refused {
        sql: sql.to_owned(),
    };
    let upper: Vec<String> = sql
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_uppercase)
        .collect();
    let count = |word: &str| upper.iter().filter(|w| *w == word).count();
    let banned = [
        "OR",
        "UNION",
        "JOIN",
        "ATTACH",
        "DETACH",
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
        || sql.contains('`')
        || sql.contains('[')
        || sql.contains(',') && upper.first().is_some_and(|w| w == "SELECT") && from_list(sql)
        || upper.iter().any(|w| banned.contains(&w.as_str()))
        || count("SELECT") > usize::from(upper.first().is_some_and(|w| w == "SELECT"))
        || !params_match(sql, statement.values.len())
    {
        return Err(refuse());
    }
    let (table, ok, from_count) = match upper.first().map_or("", String::as_str) {
        "SELECT" => sql.find(" FROM ").map_or(("", false, 1), |at| {
            let (t, rest) = name(&sql[at + 6..]);
            let tail = [" WHERE ", " ORDER BY ", " LIMIT "];
            (
                t,
                rest.is_empty() || tail.iter().any(|x| rest.starts_with(x)),
                1,
            )
        }),
        "DELETE" => sql
            .strip_prefix("DELETE FROM ")
            .map_or(("", false, 1), |s| {
                let (t, rest) = name(s);
                (t, rest.is_empty() || rest.starts_with(" WHERE "), 1)
            }),
        "UPDATE" => sql.strip_prefix("UPDATE ").map_or(("", false, 0), |s| {
            let (t, rest) = name(s);
            (t, rest.starts_with(" SET "), 0)
        }),
        "INSERT" => sql
            .strip_prefix("INSERT INTO ")
            .map_or(("", false, 0), |s| {
                let (t, rest) = name(s);
                (t, rest.starts_with(" (") && count("VALUES") == 1, 0)
            }),
        _ => ("", false, 0),
    };
    if ok && plain_name(table).is_ok() && count("FROM") == from_count {
        Ok(())
    } else {
        Err(refuse())
    }
}

/// A comma after `FROM <table>`: a second table.
fn from_list(sql: &str) -> bool {
    sql.find(" FROM ")
        .is_some_and(|at| name(&sql[at + 6..]).1.trim_start().starts_with(','))
}

/// Every `?N` is between 1 and `n`, and each of 1 to `n` is used.
fn params_match(sql: &str, n: usize) -> bool {
    let mut used = vec![false; n];
    let mut rest = sql;
    while let Some(at) = rest.find('?') {
        rest = &rest[at + 1..];
        let digits = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        let Ok(i) = rest[..digits].parse::<usize>() else {
            return false;
        };
        if i == 0 || i > n {
            return false;
        }
        used[i - 1] = true;
    }
    used.into_iter().all(|u| u)
}

/// A name from the front of `text`, and the text after it.
fn name(text: &str) -> (&str, &str) {
    let end = text
        .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
        .unwrap_or(text.len());
    text.split_at(end)
}
