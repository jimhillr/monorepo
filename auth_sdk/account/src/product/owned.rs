//! The delete handler of a product whose rows are in `product_db` tables
//! with an owner column.

use product_db::deletion::{self, Erase};
use product_db::{Error, Select, Table, Write};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::Handler;

/// The product's database: `ProductDb` in the Worker, `SQLite` in tests.
#[allow(async_fn_in_trait)] // Workers run on one thread.
pub trait Store {
    /// Every row `query` matches.
    ///
    /// # Errors
    ///
    /// A query that can't be built, or the database's error.
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error>;

    /// `writes` as one transaction.
    ///
    /// # Errors
    ///
    /// Past the day's budget (nothing is kept), or the database's error.
    async fn write(&self, writes: &[Write]) -> Result<(), Error>;
}

#[cfg(target_arch = "wasm32")]
impl Store for product_db::ProductDb {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        product_db::ProductDb::all(self, query).await
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        product_db::ProductDb::write(self, writes).await
    }
}

/// Every owned table a product has. The account service decides when an
/// account is erased, so a product using this doesn't also run
/// `ProductDb::sweep` over the same tables.
pub struct OwnedTables<'a, S> {
    pub store: &'a S,
    pub tables: &'a [&'static Table],
    /// A fresh random ID for the deletion record.
    pub record_id: &'a str,
    /// Unix milliseconds.
    pub now_ms: u64,
}

#[derive(Deserialize)]
struct Pending {
    id: String,
}

impl<S: Store> OwnedTables<'_, S> {
    /// Whether `sub`'s account is closed. A Worker checks it on every
    /// signed-in call and answers 403 when it is.
    ///
    /// # Errors
    ///
    /// The database's; refuse the call then too.
    pub async fn closed(&self, sub: &str) -> Result<bool, Error> {
        Ok(self.record(sub).await?.is_some())
    }

    async fn record(&self, sub: &str) -> Result<Option<String>, Error> {
        let rows: Vec<Pending> = self.store.all(&deletion::pending(sub)).await?;
        Ok(rows.into_iter().next().map(|row| row.id))
    }

    fn hide(&self, sub: &str) -> Result<Vec<Write>, Error> {
        deletion::soft_delete(
            self.tables,
            sub,
            self.record_id,
            self.now_ms,
            Erase::AfterUndoWindow,
        )
    }

    async fn try_close(&self, sub: &str) -> Result<(), Error> {
        if self.closed(sub).await? {
            return Ok(());
        }
        self.store.write(&self.hide(sub)?).await
    }

    async fn try_erase(&self, sub: &str) -> Result<(), Error> {
        // The record outlives the rows, so a restored backup can be
        // cleaned again (PRIV-402): one is made if there is none.
        let (id, mut writes) = match self.record(sub).await? {
            Some(id) => (id, Vec::new()),
            None => (self.record_id.to_owned(), self.hide(sub)?),
        };
        writes.extend(deletion::erase(self.tables, &id, sub, self.now_ms)?);
        self.store.write(&writes).await
    }
}

impl<S: Store> Handler for OwnedTables<'_, S> {
    async fn close(&self, sub: &str) -> Result<(), String> {
        self.try_close(sub).await.map_err(|e| e.to_string())
    }

    async fn open(&self, sub: &str) -> Result<(), String> {
        // Nothing waits for most accounts, so don't spend writes on them.
        if !self.closed(sub).await.map_err(|e| e.to_string())? {
            return Ok(());
        }
        let writes = deletion::undo(self.tables, sub).map_err(|e| e.to_string())?;
        self.store.write(&writes).await.map_err(|e| e.to_string())
    }

    async fn erase(&self, sub: &str) -> Result<(), String> {
        self.try_erase(sub).await.map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests;
