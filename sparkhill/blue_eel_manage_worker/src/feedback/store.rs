//! Where the notes are kept: Blue Eel's own D1 database through
//! `product_db` in the Worker, and SQLite in the tests (the engine D1
//! runs), behind one small trait so the routes are tested natively.

use product_db::{Error, Select, Write};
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
