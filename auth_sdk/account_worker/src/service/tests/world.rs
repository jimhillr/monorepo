//! A database, two products and an Auth0 for the tests.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use auth_sdk_account::wire::{AccountState, Action, Applied, Standing, Stuck};
use futures_executor::block_on;
use product_db::{Error, Select, Statement, Value, Write, WriteBatch, migration};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};
use serde::de::DeserializeOwned;

use crate::service::{ACCOUNTS, ANSWERS, AskError, Db, LOOKUPS, Products, Service, Swept, TURNS};
use crate::vendor::{User, Vendor};

pub const HOUR: u64 = 60 * 60 * 1000;
pub const DAY: u64 = 24 * HOUR;
pub const ADA: &str = "auth0|ada";

/// Everything the service touches.
pub struct World {
    db: RefCell<Connection>,
    pub now: Cell<u64>,
    /// What each product last did for an account.
    pub applied: RefCell<BTreeMap<(String, String), Standing>>,
    /// Products, or `auth0`, that don't answer.
    pub down: RefCell<BTreeSet<&'static str>>,
    /// What Auth0 was told, in order, between the products' erasures.
    pub log: RefCell<Vec<String>>,
    /// Everybody Auth0 knows.
    pub users: RefCell<Vec<User>>,
    /// Whether this Worker already holds an Auth0 token.
    pub token: Cell<bool>,
}

impl World {
    pub fn new() -> Self {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(&migration(&[&ACCOUNTS, &ANSWERS, &LOOKUPS, &TURNS]).unwrap())
            .unwrap();
        Self {
            db: RefCell::new(db),
            now: Cell::new(1_800_000_000_000),
            applied: RefCell::default(),
            down: RefCell::default(),
            log: RefCell::default(),
            users: RefCell::default(),
            token: Cell::new(true),
        }
    }

    pub fn service(&self) -> Service<'_, Self, Self, Self> {
        Service {
            db: self,
            vendor: self,
            products: self,
            now: self.now.get(),
        }
    }

    pub fn ask(&self, action: Action) -> Result<AccountState, AskError> {
        self.ask_as(ADA, action)
    }

    pub fn ask_as(&self, sub: &str, action: Action) -> Result<AccountState, AskError> {
        block_on(self.service().ask(sub, action))
    }

    /// What pane is told.
    pub fn stuck(&self) -> Stuck {
        block_on(self.service().stuck()).unwrap()
    }

    pub fn state(&self) -> AccountState {
        block_on(self.service().state(ADA)).unwrap()
    }

    /// Lets `ms` pass, then runs the cron.
    pub fn later(&self, ms: u64) -> Swept {
        self.now.set(self.now.get() + ms);
        block_on(self.service().sweep()).unwrap()
    }

    /// What `product` last did for Ada.
    pub fn at(&self, product: &str) -> Option<Standing> {
        let key = (product.to_owned(), ADA.to_owned());
        self.applied.borrow().get(&key).copied()
    }

    pub fn log(&self) -> Vec<String> {
        self.log.borrow().clone()
    }

    /// Everything the service keeps, as text.
    pub fn kept(&self) -> String {
        let db = self.db.borrow();
        let count = "SELECT (SELECT count(*) FROM accounts), (SELECT count(*) FROM answers), \
                     (SELECT count(*) FROM accounts WHERE sub IS NOT NULL)";
        db.query_row(count, [], |r| {
            let n = |i| r.get::<_, i64>(i);
            Ok(format!(
                "{} accounts, {} answers, {} named",
                n(0)?,
                n(1)?,
                n(2)?
            ))
        })
        .unwrap()
    }

    /// Every cell of the tables lookups write, as text.
    pub fn lookup_rows(&self) -> String {
        let query = "SELECT group_concat(day || ' ' || product || ' ' || reason || ' ' || n) \
                     || ' ' || (SELECT group_concat(n || ' ' || at) FROM turns) FROM lookups";
        let db = self.db.borrow();
        db.query_row(query, [], |r| r.get(0)).unwrap()
    }

    fn is_down(&self, who: &str) -> Result<(), String> {
        if self.down.borrow().contains(who) {
            return Err(format!("{who} is down"));
        }
        Ok(())
    }
}

impl Products for World {
    fn names(&self) -> Vec<String> {
        vec!["eel".into(), "recipes".into()]
    }

    async fn changed(&self, name: &str, sub: &str) -> Result<Applied, String> {
        self.is_down(name)?;
        let current = self.service().standing(sub).await.unwrap();
        if current.standing == Standing::Erase {
            self.log.borrow_mut().push(format!("{name} erased"));
        }
        let key = (name.to_owned(), sub.to_owned());
        self.applied.borrow_mut().insert(key, current.standing);
        Ok(Applied { rev: current.rev })
    }
}

impl Vendor for World {
    async fn block(&self, sub: &str) -> Result<(), String> {
        self.is_down("auth0")?;
        self.log.borrow_mut().push(format!("block {sub}"));
        Ok(())
    }

    async fn delete(&self, sub: &str) -> Result<(), String> {
        self.is_down("auth0")?;
        self.log.borrow_mut().push(format!("delete {sub}"));
        Ok(())
    }

    async fn user(&self, sub: &str) -> Result<Option<User>, String> {
        self.is_down("auth0")?;
        self.log.borrow_mut().push("read a user".to_owned());
        let is_them = |u: &&User| u.user_id.as_deref() == Some(sub);
        Ok(self.users.borrow().iter().find(is_them).cloned())
    }

    async fn users_with(&self, email: &str) -> Result<Vec<User>, String> {
        self.is_down("auth0")?;
        self.log.borrow_mut().push("read by email".to_owned());
        let has_it = |u: &&User| u.email.as_deref() == Some(email);
        Ok(self.users.borrow().iter().filter(has_it).cloned().collect())
    }

    fn has_token(&self) -> bool {
        self.token.get()
    }

    async fn wait(&self, ms: u64) {
        self.log.borrow_mut().push(format!("wait {ms}"));
    }
}

fn params(statement: &Statement) -> Vec<Sql> {
    let sql = |v: &Value| match v {
        Value::Text(t) => Sql::Text(t.clone()),
        Value::Int(n) => Sql::Integer(*n),
        Value::Real(n) => Sql::Real(*n),
        Value::Null => Sql::Null,
    };
    statement.values().iter().map(sql).collect()
}

impl Db for World {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        let statement = Statement::select(query)?;
        let db = self.db.borrow();
        let mut prepared = db.prepare(statement.sql()).unwrap();
        let names: Vec<String> = prepared.column_names().map(Into::into).collect();
        let rows = prepared
            .query_map(params_from_iter(params(&statement)), |row| {
                let cell = |(i, name): (usize, &String)| {
                    let value = match row.get::<_, Sql>(i).unwrap() {
                        Sql::Text(t) => t.into(),
                        Sql::Integer(n) => n.into(),
                        _ => serde_json::Value::Null,
                    };
                    (name.clone(), value)
                };
                Ok(names.iter().enumerate().map(cell).collect())
            })
            .unwrap()
            .map(|row| serde_json::from_value(serde_json::Value::Object(row.unwrap())).unwrap())
            .collect();
        Ok(rows)
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        let batch = WriteBatch::new(0, 10_000, writes)?;
        let mut db = self.db.borrow_mut();
        let tx = db.transaction().unwrap();
        for s in &batch.statements {
            tx.execute(s.sql(), params_from_iter(params(s)))
                .map_err(|e| Error::Database {
                    message: e.to_string(),
                })?;
        }
        tx.commit().unwrap();
        Ok(())
    }
}
