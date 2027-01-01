//! A database, the title sources and a clock the tests set.
#![allow(clippy::unused_async_trait_impl)] // Nothing here waits.

use std::cell::{Cell, RefCell};

use auth_sdk_account::product::{OwnedTables, Store, apply};
use auth_sdk_account::wire::{Current, Standing};
use cued_catalog::{NoAnswer, Request, Response};
use pollster::block_on;
use product_db::{Error, Select, Statement, Value, Write, WriteBatch, budget};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::app::{Answer, App, Asked, Closing, Fault, Refreshed};
use crate::tables::OWNED;

#[path = "../../../tests/support/sources.rs"]
mod sources;

pub const ADA: &str = "auth0|ada";
pub const BOB: &str = "auth0|bob";
/// Nobody's partner.
pub const EVE: &str = "auth0|eve";

/// 2026-12-31 06:13:20 UTC.
const START_MS: u64 = 1_798_697_600_000;
const HOUR_MS: u64 = 60 * 60 * 1000;

struct Sqlite {
    db: RefCell<Connection>,
    budget: u64,
}

fn params(statement: &Statement) -> Vec<Sql> {
    let sql = |value: &Value| match value {
        Value::Text(text) => Sql::Text(text.clone()),
        Value::Int(n) => Sql::Integer(*n),
        Value::Real(n) => Sql::Real(*n),
        Value::Null => Sql::Null,
    };
    statement.values().iter().map(sql).collect()
}

fn json(value: Sql) -> serde_json::Value {
    match value {
        Sql::Text(text) => text.into(),
        Sql::Integer(n) => n.into(),
        _ => serde_json::Value::Null,
    }
}

impl Sqlite {
    fn rows(&self, sql: &str, params: Vec<Sql>) -> Vec<serde_json::Value> {
        let db = self.db.borrow();
        let mut statement = db.prepare(sql).unwrap();
        let names: Vec<String> = statement.column_names().map(Into::into).collect();
        let rows = statement.query_map(params_from_iter(params), |row| {
            let cell = |(i, name): (usize, &String)| (name.clone(), json(row.get(i).unwrap()));
            Ok(names.iter().enumerate().map(cell).collect())
        });
        rows.unwrap().map(Result::unwrap).collect()
    }
}

impl Store for Sqlite {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        let statement = Statement::select(query)?;
        let rows = self.rows(statement.sql(), params(&statement));
        Ok(rows
            .into_iter()
            .map(|row| serde_json::from_value(row).unwrap())
            .collect())
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        let batch = WriteBatch::new(START_MS, self.budget, writes)?;
        let mut db = self.db.borrow_mut();
        let transaction = db.transaction().unwrap();
        for statement in &batch.statements {
            transaction
                .execute(statement.sql(), params_from_iter(params(statement)))
                .map_err(|error| budget::refused(self.budget, &error.to_string()))?;
        }
        transaction.commit().unwrap();
        Ok(())
    }
}

/// The recorded sources, and what is wrong with them.
#[derive(Default)]
struct Sources {
    asked: RefCell<Vec<String>>,
    /// Addresses with this in them don't answer.
    broken: Cell<Option<&'static str>>,
    dropped_shows: Cell<bool>,
    now_ms: Cell<u64>,
    /// How long the request being sent waited in the queue.
    waited_ms: Cell<u64>,
    /// When each request went out.
    sent_ms: RefCell<Vec<(u64, String)>>,
}

impl crate::app::Sources for &Sources {
    fn now_ms(&self) -> u64 {
        self.now_ms.get()
    }

    async fn wait(&self, ms: u64) {
        self.waited_ms.set(ms);
    }

    async fn send(&self, request: Request) -> Result<Response, NoAnswer> {
        let at = self.now_ms() + self.waited_ms.take();
        self.sent_ms.borrow_mut().push((at, request.url.clone()));
        self.asked.borrow_mut().push(request.url.clone());
        if self
            .broken
            .get()
            .is_some_and(|host| request.url.contains(host))
        {
            return Err(NoAnswer("connection refused".into()));
        }
        let dropped = self.dropped_shows.get() && request.url.contains("/shows/");
        let body = sources::answer(&request.url).filter(|_| !dropped);
        Ok(Response {
            status: if body.is_some() { 200 } else { 404 },
            retry_after: None,
            body: body.unwrap_or_default(),
        })
    }
}

pub struct World {
    store: Sqlite,
    sources: Sources,
    now_ms: Cell<u64>,
    day: Option<String>,
    secrets: Cell<u32>,
    hurried: bool,
}

impl World {
    pub fn new() -> Self {
        Self::with_budget(budget::ROWS_WRITTEN_PER_DAY)
    }

    pub fn with_budget(budget: u64) -> Self {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../../../migrations/0001_cued.sql"))
            .unwrap();
        let world = Self {
            store: Sqlite {
                db: RefCell::new(db),
                budget,
            },
            sources: Sources::default(),
            now_ms: Cell::new(START_MS),
            day: None,
            secrets: Cell::new(0),
            hurried: false,
        };
        for account in [ADA, BOB, EVE] {
            world.agree(account);
        }
        world
    }

    pub fn agree(&self, account: &str) {
        let version = 1;
        let agreed = self.post(
            account,
            "/api/agreement",
            &serde_json::json!({ "version": version }),
        );
        assert_eq!(agreed, 200);
    }

    /// From now on every request comes at the same moment.
    pub fn hurry(&mut self) {
        self.hurried = true;
    }

    /// When each request to `host` went out.
    pub fn sent_ms(&self, host: &str) -> Vec<u64> {
        let sent = self.sources.sent_ms.borrow();
        let to_host = sent.iter().filter(|(_, url)| url.contains(host));
        to_host.map(|(at, _)| *at).collect()
    }

    /// What the account service has Cued do with `account`.
    pub fn stand(&self, account: &str, standing: Standing) {
        let closing = Closing(self.owned());
        let current = Current { rev: 1, standing };
        block_on(apply(&closing, account, current)).unwrap();
    }

    pub fn closed(&self, account: &str) -> bool {
        block_on(self.owned().closed(account)).unwrap()
    }

    fn owned(&self) -> OwnedTables<'_, Sqlite> {
        OwnedTables {
            store: &self.store,
            tables: &OWNED,
            record_id: "a-random-id",
            now_ms: self.now_ms.get(),
        }
    }

    pub fn later(&mut self, hours: u64) {
        self.now_ms.set(self.now_ms.get() + hours * HOUR_MS);
    }

    /// Moves the clock to noon UTC of `day`.
    pub fn on(&mut self, day: &str) {
        let noon = format!("{day}T12:00:00Z").parse::<chrono::DateTime<chrono::Utc>>();
        let ms = noon.unwrap().timestamp_millis();
        self.now_ms.set(u64::try_from(ms).unwrap());
    }

    pub fn says_today_is(&mut self, day: Option<&str>) {
        self.day = day.map(Into::into);
    }

    pub fn break_source(&self, host: &'static str) {
        self.sources.broken.set(Some(host));
    }

    pub fn mend_sources(&self) {
        self.sources.broken.set(None);
    }

    pub fn drop_shows(&self) {
        self.sources.dropped_shows.set(true);
    }

    pub fn asked(&self) -> Vec<String> {
        self.sources.asked.borrow().clone()
    }

    fn open(&self) -> App<'_, Sqlite, &Sources> {
        // Requests come a second apart, so the sources' limits never bite.
        if !self.hurried {
            self.now_ms.set(self.now_ms.get() + 1_000);
        }
        self.sources.now_ms.set(self.now_ms.get());
        let day = self.day.as_deref();
        block_on(App::open(
            &self.store,
            &self.sources,
            self.now_ms.get(),
            day,
        ))
        .unwrap()
    }

    pub fn ask(&self, account: &str, method: &str, path: &str, body: &str) -> Answer {
        let (path, words) = match path.split_once("?q=") {
            Some((path, words)) => (path, Some(words)),
            None => (path, None),
        };
        let secret = format!("secret-{}", self.secrets.replace(self.secrets.get() + 1));
        let asked = Asked {
            method,
            path,
            words,
            body,
            secret: &secret,
        };
        let app = self.open();
        let answer = block_on(app.answer(account, asked)).unwrap_or_else(|fault| fault.answer());
        let _ = block_on(app.close());
        answer
    }

    pub fn get<T: DeserializeOwned>(&self, account: &str, path: &str) -> T {
        let answer = self.ask(account, "GET", path, "");
        assert_eq!(answer.status, 200, "{path}: {}", answer.body);
        serde_json::from_str(&answer.body).unwrap()
    }

    pub fn post(&self, account: &str, path: &str, body: &impl Serialize) -> u16 {
        let body = serde_json::to_string(body).unwrap();
        self.ask(account, "POST", path, &body).status
    }

    pub fn delete(&self, account: &str, path: &str) -> u16 {
        self.ask(account, "DELETE", path, "").status
    }

    pub fn refresh(&self) -> Result<Refreshed, Fault> {
        let app = self.open();
        let done = block_on(app.refresh());
        block_on(app.close()).unwrap();
        done
    }

    /// Writes past the API, as a request at the same moment would.
    pub fn write(&self, writes: &[Write]) -> Result<(), Error> {
        block_on(self.store.write(writes))
    }

    /// What was charged to the day's budget so far.
    pub fn rows_written(&self) -> usize {
        let rows = self
            .store
            .rows("SELECT rows_written AS n FROM product_db_usage", Vec::new());
        rows.iter()
            .filter_map(|row| row["n"].as_u64())
            .sum::<u64>()
            .try_into()
            .unwrap()
    }

    /// Every row of `table`.
    pub fn dump(&self, table: &str) -> String {
        let rows = self
            .store
            .rows(&format!("SELECT * FROM {table}"), Vec::new());
        rows.iter().map(ToString::to_string).collect()
    }
}
