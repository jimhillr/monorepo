//! What can go wrong.

use std::fmt;

/// An error from building or running a tenant-scoped query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A tenant, table, column or index name that isn't a plain
    /// identifier (lowercase letters, digits and `_`, starting with a
    /// letter, at most 40 characters).
    BadName { name: String },
    /// A table definition that can't be scoped: no key, a key or index
    /// column it doesn't have, or a column of its own named `tenant`.
    BadTable { table: String, message: String },
    /// A query names a column its table doesn't have.
    UnknownColumn { table: String, column: String },
    /// A query that can't be built, such as an insert with no values.
    BadQuery { message: String },
    /// A statement without the tenant condition. Never sent.
    Unscoped { sql: String },
    /// The write would take the tenant past its daily budget of rows
    /// written; nothing of it was kept. It works again after midnight UTC.
    OverBudget { tenant: String, budget: u64 },
    /// The Worker is missing its `TENANT` variable or `DB` binding.
    Config { message: String },
    /// The database refused the query.
    Database { message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName { name } => write!(
                f,
                "`{name}` is not a plain name (lowercase letters, digits and `_`, starting with a letter)"
            ),
            Self::BadTable { table, message } => write!(f, "table `{table}`: {message}"),
            Self::UnknownColumn { table, column } => {
                write!(f, "table `{table}` has no column `{column}`")
            }
            Self::BadQuery { message } | Self::Config { message } => write!(f, "{message}"),
            Self::Unscoped { sql } => write!(f, "refused a query without the tenant: {sql}"),
            Self::OverBudget { tenant, budget } => write!(
                f,
                "`{tenant}` has written its {budget} rows for today; writes resume after midnight UTC"
            ),
            Self::Database { message } => write!(f, "database: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// Lowercase letters, digits and `_`, starting with a letter, at most 40
/// characters: safe to write into SQL as a name.
pub(crate) fn plain_name(name: &str) -> Result<(), Error> {
    let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && name.len() <= 40;
    if ok {
        Ok(())
    } else {
        Err(Error::BadName {
            name: name.to_owned(),
        })
    }
}
