//! [`ProductDb`]: the product's own database in the Worker's `DB` binding
//! (the `d1` feature, in a Worker only).

use serde::de::DeserializeOwned;
use worker::wasm_bindgen::JsValue;
use worker::{D1Database, D1PreparedStatement, Env};

use crate::batch::{Write, WriteBatch};
use crate::budget;
use crate::deletion::{self, Erase, Pending, Swept};
use crate::error::Error;
use crate::query::Select;
use crate::requests;
use crate::schema::Table;
use crate::statement::{Statement, check_statement};
use crate::value::Value;

/// The binding of the product's own D1 database.
pub const BINDING: &str = "DB";

/// The product's own database.
pub struct ProductDb {
    db: D1Database,
    budget: u64,
}

impl ProductDb {
    /// The database in the Worker's `DB` binding, with the standard daily
    /// budget.
    ///
    /// # Errors
    ///
    /// [`Error::Config`] when the binding is missing.
    pub fn open(env: &Env) -> Result<Self, Error> {
        let db = env.d1(BINDING).map_err(|_| Error::Config {
            message: format!("the Worker has no `{BINDING}` D1 binding"),
        })?;
        Ok(Self::new(db))
    }

    /// The product's database `db`, with the standard daily budget.
    #[must_use]
    pub fn new(db: D1Database) -> Self {
        Self {
            db,
            budget: budget::ROWS_WRITTEN_PER_DAY,
        }
    }

    /// Every matching row.
    ///
    /// # Errors
    ///
    /// A query that can't be built, or the database's error.
    pub async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        let statement = self.prepare(&Statement::select(query)?)?;
        statement
            .all()
            .await
            .map_err(database)?
            .results::<T>()
            .map_err(database)
    }

    /// The first matching row.
    ///
    /// # Errors
    ///
    /// A query that can't be built, or the database's error.
    pub async fn first<T: DeserializeOwned>(&self, query: &Select) -> Result<Option<T>, Error> {
        let statement = self.prepare(&Statement::select(query)?)?;
        statement.first::<T>(None).await.map_err(database)
    }

    /// Rows the product has written today, by its own count.
    ///
    /// # Errors
    ///
    /// The database's error.
    pub async fn written_today(&self) -> Result<u64, Error> {
        #[derive(serde::Deserialize)]
        struct Used {
            n: u64,
        }
        let statement = self.prepare(&budget::used(today())?)?;
        let used = statement.first::<Used>(None).await.map_err(database)?;
        Ok(used.map_or(0, |u| u.n))
    }

    /// Runs `writes` as one transaction, charged to today's budget.
    ///
    /// # Errors
    ///
    /// [`Error::OverBudget`] past the budget (nothing is kept), a change
    /// that can't be built, or the database's error.
    pub async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        let day = today();
        let batch = WriteBatch::new(day, self.budget, writes)?;
        let statements = batch
            .statements
            .iter()
            .map(|s| self.prepare(s))
            .collect::<Result<Vec<_>, _>>()?;
        let results = self
            .db
            .batch(statements)
            .await
            .map_err(|e| budget::refused(self.budget, &e.to_string()))?;
        let written: u64 = results
            .iter()
            .filter_map(|r| r.meta().ok().flatten())
            .filter_map(|m| m.rows_written)
            .map(|n| n as u64)
            .sum();
        if written > batch.charged {
            let top_up = budget::top_up(day, written - batch.charged)?;
            // Best effort: the change is already kept, and a missed top-up
            // only lets the product write a little more today.
            let _ = self.prepare(&top_up)?.run().await;
        }
        Ok(())
    }

    /// Soft-deletes `owner` (risk decision 0004): hides everything they
    /// have in `tables` at once and records the request under `id`, a
    /// fresh random ID. Asking again while a request waits only applies
    /// [`Erase::Now`].
    ///
    /// # Errors
    ///
    /// [`Error::OverBudget`] (nothing is kept), a table with no owner
    /// column, or the database's error.
    pub async fn soft_delete(
        &self,
        tables: &[&'static Table],
        owner: &str,
        id: &str,
        erase: Erase,
    ) -> Result<(), Error> {
        let now = now_ms();
        if self.pending(owner).await?.is_some() {
            if erase == Erase::Now {
                self.write(&deletion::erase_now(owner, now)).await?;
            }
            return Ok(());
        }
        self.write(&deletion::soft_delete(tables, owner, id, now, erase)?)
            .await
    }

    /// **Keep my account**: brings back everything `owner` has in `tables`.
    ///
    /// # Errors
    ///
    /// [`Error::OverBudget`], a table with no owner column, or the
    /// database's error.
    pub async fn undo(&self, tables: &[&'static Table], owner: &str) -> Result<(), Error> {
        self.write(&deletion::undo(tables, owner)?).await
    }

    /// **Erase now instead**: `owner` is erased at the next sweep.
    ///
    /// # Errors
    ///
    /// [`Error::OverBudget`] or the database's error.
    pub async fn erase_now(&self, owner: &str) -> Result<(), Error> {
        self.write(&deletion::erase_now(owner, now_ms())).await
    }

    /// `owner`'s waiting delete, if any.
    ///
    /// # Errors
    ///
    /// The database's error.
    pub async fn pending(&self, owner: &str) -> Result<Option<Pending>, Error> {
        #[derive(serde::Deserialize)]
        struct Row {
            id: String,
            requested_at: u64,
            erase_at: u64,
        }
        let row = self.first::<Row>(&deletion::pending(owner)).await?;
        Ok(row.map(|r| Pending {
            id: r.id,
            requested_at: r.requested_at,
            erase_at: r.erase_at,
        }))
    }

    /// The daily sweep: erases up to `limit` due owners from `tables`, one
    /// batch each, and stops while half the day's budget is still free.
    /// Run it from the Worker's daily cron with every owned table.
    ///
    /// # Errors
    ///
    /// A table with no owner column, or the database's error.
    pub async fn sweep(&self, tables: &[&'static Table], limit: u32) -> Result<Swept, Error> {
        #[derive(serde::Deserialize)]
        struct Due {
            id: String,
            owner: String,
        }
        let now = now_ms();
        let mut swept = Swept::default();
        for due in self.all::<Due>(&deletion::due(now, limit)).await? {
            if !deletion::sweep_may_continue(self.written_today().await?, self.budget) {
                swept.stopped_for_budget = true;
                break;
            }
            match self
                .write(&deletion::erase(tables, &due.id, &due.owner, now)?)
                .await
            {
                Ok(()) => swept.erased += 1,
                Err(Error::OverBudget { .. }) => {
                    swept.stopped_for_budget = true;
                    break;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(swept)
    }

    /// Closes every request and invitation in `tables` whose end date has
    /// come, erasing its email and name ([`requests::close_ended`]). Run it
    /// from the Worker's cron, at least daily.
    ///
    /// # Errors
    ///
    /// [`Error::OverBudget`], a table that holds no requests, or the
    /// database's error.
    pub async fn close_ended(&self, tables: &[&'static Table]) -> Result<(), Error> {
        self.write(&requests::close_ended(tables, now_ms())?).await
    }

    /// Checks the statement again before it leaves, then binds it.
    fn prepare(&self, statement: &Statement) -> Result<D1PreparedStatement, Error> {
        check_statement(statement)?;
        let values: Vec<JsValue> = statement.values().iter().map(js).collect();
        self.db
            .prepare(statement.sql())
            .bind(&values)
            .map_err(database)
    }
}

fn today() -> u64 {
    budget::day(now_ms())
}

fn now_ms() -> u64 {
    worker::Date::now().as_millis()
}

fn js(value: &Value) -> JsValue {
    match value {
        Value::Text(text) => JsValue::from_str(text),
        // Times, ids and counts stay far below 2^53, where JavaScript
        // numbers are exact.
        #[allow(clippy::cast_precision_loss)]
        Value::Int(n) => JsValue::from_f64(*n as f64),
        Value::Real(n) => JsValue::from_f64(*n),
        Value::Null => JsValue::NULL,
    }
}

#[allow(clippy::needless_pass_by_value)] // Used as `map_err(database)`.
fn database(e: worker::Error) -> Error {
    Error::Database {
        message: e.to_string(),
    }
}
