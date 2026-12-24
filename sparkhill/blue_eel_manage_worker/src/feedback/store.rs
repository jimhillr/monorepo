//! Where the notes are kept: Blue Eel's own D1 database through
//! `product_db` in the Worker, and SQLite in the tests (the engine D1
//! runs), behind one small trait so the routes are tested natively.

use product_db::{Error, MAX_ANY_OF, Select, Write};
use serde::de::DeserializeOwned;

/// Reads and writes in the product's own database.
#[allow(async_fn_in_trait)] // Only this crate implements it, on one thread.
pub trait FeedbackDb {
    /// Every row `query` matches.
    ///
    /// # Errors
    ///
    /// A query that can't be built, or the database's error.
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error>;

    /// Every row `query` matches whose `column` is one of `ids`, asked for
    /// in lots of [`MAX_ANY_OF`] instead of one query an ID. A limit on
    /// `query` holds for each lot, and so does its order.
    ///
    /// # Errors
    ///
    /// As [`FeedbackDb::all`].
    async fn all_of<T: DeserializeOwned>(
        &self,
        query: &Select,
        column: &str,
        ids: &[&str],
    ) -> Result<Vec<T>, Error> {
        let mut rows = Vec::new();
        for lot in ids.chunks(MAX_ANY_OF) {
            let query = query.clone().any_of(column, lot.iter().copied());
            rows.extend(self.all(&query).await?);
        }
        Ok(rows)
    }

    /// `writes` as one transaction, charged to the day's budget.
    ///
    /// # Errors
    ///
    /// [`Error::OverBudget`] past the budget (nothing is kept), or the
    /// database's error.
    async fn write(&self, writes: &[Write]) -> Result<(), Error>;
}

#[cfg(target_arch = "wasm32")]
impl FeedbackDb for product_db::ProductDb {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        product_db::ProductDb::all(self, query).await
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        product_db::ProductDb::write(self, writes).await
    }
}
