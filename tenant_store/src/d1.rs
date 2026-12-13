//! [`TenantStore`]: the tenant's tables in the Worker's `DB` binding (the
//! `d1` feature, in a Worker only).

use serde::de::DeserializeOwned;
use worker::wasm_bindgen::JsValue;
use worker::{D1Database, D1PreparedStatement, Env};

use crate::batch::{Write, WriteBatch};
use crate::budget;
use crate::error::Error;
use crate::query::Select;
use crate::scope::{Scope, Statement, check_scoped};
use crate::tenant::Tenant;
use crate::value::Value;

/// The Worker variable that names its tenant, set in `wrangler.toml`.
pub const TENANT_VAR: &str = "TENANT";
/// The binding of the `jimhillr-products` database.
pub const BINDING: &str = "DB";

/// One tenant's view of the shared database.
pub struct TenantStore {
    db: D1Database,
    scope: Scope,
    budget: u64,
}

impl TenantStore {
    /// The store for the tenant in the Worker's `TENANT` variable, in its
    /// `DB` binding. The tenant is fixed at deploy time, never taken from
    /// a request.
    ///
    /// # Errors
    ///
    /// [`Error::Config`] when either is missing, [`Error::BadName`] for a
    /// tenant that isn't a plain name.
    pub fn open(env: &Env) -> Result<Self, Error> {
        let tenant = env
            .var(TENANT_VAR)
            .map_err(|_| Error::Config {
                message: format!("the Worker has no `{TENANT_VAR}` variable"),
            })?
            .to_string();
        let db = env.d1(BINDING).map_err(|_| Error::Config {
            message: format!("the Worker has no `{BINDING}` D1 binding"),
        })?;
        Self::new(db, Tenant::new(&tenant)?)
    }

    /// The store for `tenant` in `db`, with the standard daily budget.
    ///
    /// # Errors
    ///
    /// Never today; kept fallible for budgets per tenant.
    pub fn new(db: D1Database, tenant: Tenant) -> Result<Self, Error> {
        Ok(Self {
            db,
            scope: Scope::new(tenant),
            budget: budget::ROWS_WRITTEN_PER_DAY,
        })
    }

    #[must_use]
    pub fn tenant(&self) -> &Tenant {
        self.scope.tenant()
    }

    /// Every matching row of the tenant.
    ///
    /// # Errors
    ///
    /// A query that can't be built, or the database's error.
    pub async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        let statement = self.prepare(&self.scope.select(query)?)?;
        statement
            .all()
            .await
            .map_err(database)?
            .results::<T>()
            .map_err(database)
    }

    /// The first matching row of the tenant.
    ///
    /// # Errors
    ///
    /// A query that can't be built, or the database's error.
    pub async fn first<T: DeserializeOwned>(&self, query: &Select) -> Result<Option<T>, Error> {
        let statement = self.prepare(&self.scope.select(query)?)?;
        statement.first::<T>(None).await.map_err(database)
    }

    /// Rows the tenant has written today, by its own count.
    ///
    /// # Errors
    ///
    /// The database's error.
    pub async fn written_today(&self) -> Result<u64, Error> {
        #[derive(serde::Deserialize)]
        struct Used {
            n: u64,
        }
        let statement = self.prepare(&budget::used(&self.scope, today())?)?;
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
        let batch = WriteBatch::new(&self.scope, day, self.budget, writes)?;
        let statements = batch
            .statements
            .iter()
            .map(|s| self.prepare(s))
            .collect::<Result<Vec<_>, _>>()?;
        let results = self
            .db
            .batch(statements)
            .await
            .map_err(|e| budget::refused(self.tenant(), self.budget, &e.to_string()))?;
        let written: u64 = results
            .iter()
            .filter_map(|r| r.meta().ok().flatten())
            .filter_map(|m| m.rows_written)
            .map(|n| n as u64)
            .sum();
        if written > batch.charged {
            let top_up = budget::top_up(&self.scope, day, written - batch.charged)?;
            // Best effort: the change is already kept, and a missed top-up
            // only lets the tenant write a little more today.
            let _ = self.prepare(&top_up)?.run().await;
        }
        Ok(())
    }

    /// Checks the statement again before it leaves, then binds it.
    fn prepare(&self, statement: &Statement) -> Result<D1PreparedStatement, Error> {
        check_scoped(statement, self.tenant())?;
        let values: Vec<JsValue> = statement.values().iter().map(js).collect();
        self.db
            .prepare(statement.sql())
            .bind(&values)
            .map_err(database)
    }
}

fn today() -> u64 {
    budget::day(worker::Date::now().as_millis())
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
