//! [`WriteBatch`]: the statements of one write, charged to the tenant's
//! budget, for the store to send as one transaction.

use crate::budget;
use crate::error::Error;
use crate::query::{Delete, Insert, Update};
use crate::scope::{Scope, Statement};

/// One change in a write.
#[derive(Debug, Clone, PartialEq)]
pub enum Write {
    Insert(Insert),
    Update(Update),
    Delete(Delete),
}

impl From<Insert> for Write {
    fn from(q: Insert) -> Self {
        Self::Insert(q)
    }
}

impl From<Update> for Write {
    fn from(q: Update) -> Self {
        Self::Update(q)
    }
}

impl From<Delete> for Write {
    fn from(q: Delete) -> Self {
        Self::Delete(q)
    }
}

/// The statements for one write: the budget charge first, then each
/// change. Run them as one batch, so a refused charge keeps nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct WriteBatch {
    pub statements: Vec<Statement>,
    /// Rows charged up front: the charge's own row, and each change's row
    /// and index rows. An update or delete that touches more is topped up
    /// after it runs ([`budget::top_up`]).
    pub charged: u64,
}

impl WriteBatch {
    /// # Errors
    ///
    /// The first change that can't be built, or an empty write.
    pub fn new(scope: &Scope, day: u64, budget: u64, writes: &[Write]) -> Result<Self, Error> {
        if writes.is_empty() {
            return Err(Error::BadQuery {
                message: "a write with no changes".to_owned(),
            });
        }
        let mut changes = Vec::with_capacity(writes.len());
        let mut charged = 1;
        for write in writes {
            let (statement, table) = match write {
                Write::Insert(q) => (scope.insert(q)?, q.target()),
                Write::Update(q) => (scope.update(q)?, q.target()),
                Write::Delete(q) => (scope.delete(q)?, q.target()),
            };
            charged += budget::rows_per_write(table);
            changes.push(statement);
        }
        let mut statements = vec![budget::charge(scope, day, charged, budget)?];
        statements.extend(changes);
        Ok(Self {
            statements,
            charged,
        })
    }
}
