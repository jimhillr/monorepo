//! [`D1Store`]: the access tables on Cloudflare D1 (the `d1` feature, in a
//! Worker only). It runs the statements in [`Sql`], which the SQLite tests
//! run too, and `commit` is one D1 batch, which D1 runs as one transaction.

use worker::D1Database;
use worker::wasm_bindgen::JsValue;

use super::sql::{Sql, Statement, Value};
use super::{
    AccessRequest, AccessStore, Appointment, Change, HistoryEntry, HistoryStart, Names, StoreError,
};

/// One tenant's access tables in a D1 database binding.
pub struct D1Store {
    db: D1Database,
    sql: Sql,
}

impl D1Store {
    /// The store for `tenant`'s tables in `db`.
    ///
    /// # Errors
    ///
    /// [`crate::Error::BadReference`] for a tenant that isn't a plain
    /// identifier.
    pub fn new(db: D1Database, tenant: &str) -> Result<Self, crate::Error> {
        Ok(Self {
            db,
            sql: Sql::new(tenant)?,
        })
    }

    /// The store for a tenant whose tables still keep emails
    /// ([`super::Names::Emails`]).
    ///
    /// # Errors
    ///
    /// As [`D1Store::new`].
    pub fn with_emails(db: D1Database, tenant: &str) -> Result<Self, crate::Error> {
        Ok(Self {
            db,
            sql: Sql::with_emails(tenant)?,
        })
    }

    /// The store for a tenant on its way from emails to labels
    /// ([`super::Names::Moving`]).
    ///
    /// # Errors
    ///
    /// As [`D1Store::new`].
    pub fn moving(db: D1Database, tenant: &str) -> Result<Self, crate::Error> {
        Ok(Self {
            db,
            sql: Sql::moving(tenant)?,
        })
    }

    /// The same store, for tables with [`Sql::end_migration`].
    #[must_use]
    pub fn ending(self) -> Self {
        Self {
            sql: self.sql.ending(),
            ..self
        }
    }

    fn statement(
        &self,
        (query, values): Statement,
    ) -> Result<worker::D1PreparedStatement, StoreError> {
        let values: Vec<JsValue> = values.into_iter().map(js).collect();
        self.db.prepare(query).bind(&values).map_err(store_error)
    }

    async fn all<T: serde::de::DeserializeOwned>(
        &self,
        statement: Statement,
    ) -> Result<Vec<T>, StoreError> {
        self.statement(statement)?
            .all()
            .await
            .map_err(store_error)?
            .results::<T>()
            .map_err(store_error)
    }

    async fn first<T: serde::de::DeserializeOwned>(
        &self,
        statement: Statement,
    ) -> Result<Option<T>, StoreError> {
        self.statement(statement)?
            .first::<T>(None)
            .await
            .map_err(store_error)
    }

    async fn run(&self, statement: Statement) -> Result<(), StoreError> {
        self.statement(statement)?
            .run()
            .await
            .map_err(store_error)?;
        Ok(())
    }
}

impl AccessStore for D1Store {
    fn names(&self) -> Names {
        self.sql.names()
    }

    async fn appointment(&self, sub: &str) -> Result<Option<Appointment>, StoreError> {
        self.first((self.sql.appointment(), vec![sub.into()])).await
    }

    async fn appointments(&self) -> Result<Vec<Appointment>, StoreError> {
        self.all((self.sql.appointments(), vec![])).await
    }

    async fn requests(&self) -> Result<Vec<AccessRequest>, StoreError> {
        self.all((self.sql.requests(), vec![])).await
    }

    async fn put_request(&self, request: &AccessRequest) -> Result<(), StoreError> {
        self.run(self.sql.put_request(request)).await
    }

    async fn delete_request(&self, sub: &str) -> Result<(), StoreError> {
        self.run((self.sql.delete_request(), vec![sub.into()]))
            .await
    }

    async fn delete_requests_before(&self, cutoff: u64) -> Result<(), StoreError> {
        self.run((self.sql.delete_requests_before(), vec![Value::Int(cutoff)]))
            .await
    }

    async fn set_label(&self, sub: &str, label: Option<&str>) -> Result<(), StoreError> {
        self.run((self.sql.set_label(), vec![sub.into(), label.into()]))
            .await
    }

    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError> {
        self.first((self.sql.last_entry(), vec![])).await
    }

    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError> {
        self.all((self.sql.history(), vec![])).await
    }

    async fn history_start(&self) -> Result<HistoryStart, StoreError> {
        let Some(query) = self.sql.history_start() else {
            return Ok(HistoryStart::default());
        };
        Ok(self.first((query, vec![])).await?.unwrap_or_default())
    }

    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError> {
        let batch = self
            .sql
            .commit(change, entry)
            .into_iter()
            .map(|s| self.statement(s))
            .collect::<Result<Vec<_>, _>>()?;
        self.db.batch(batch).await.map_err(store_error)?;
        Ok(())
    }
}

fn js(value: Value) -> JsValue {
    match value {
        Value::Text(text) => JsValue::from_str(&text),
        // Times and ids stay far below 2^53, where JavaScript numbers are
        // exact.
        #[allow(clippy::cast_precision_loss)]
        Value::Int(n) => JsValue::from_f64(n as f64),
        Value::Null => JsValue::NULL,
    }
}

#[allow(clippy::needless_pass_by_value)] // Used as `map_err(store_error)`.
fn store_error(e: worker::Error) -> StoreError {
    StoreError(e.to_string())
}
