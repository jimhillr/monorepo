//! The workers-rs glue: the status paths and the `EventLog` Durable Object,
//! which holds the log and whose alarm delivers, retries, sweeps and
//! reports. Nothing here decides anything; [`crate::log`] does.

use std::cell::Cell;

use events_envelope::{Event, Subscription};
use futures_util::future::join_all;
use serde::Deserialize;
use serde_json::{Value as Json, json};
use worker::{
    Context, Date, DurableObject, Env, Error, Method, Request, RequestInit, Response, Result,
    SqlStorage, SqlStorageValue, State, console_error, console_log, durable_object, event,
};

use crate::log::Log;
use crate::sql::{Row, Sql, Value};
use crate::{deliver, lab, status};

/// The one object, by name: one log, so one order.
const OBJECT: &str = "log";
/// Where the hub's report goes, beside the job engine's.
const REPORT: &str = "reports/event-hub.json";
/// The most batches one alarm sends to each subscription; the rest go in
/// the next alarm, which is set at once.
const ROUNDS: usize = 20;
/// How long the alarm waits after the hub itself failed, in milliseconds.
const STUMBLE: i64 = 60_000;

fn now() -> i64 {
    i64::try_from(Date::now().as_millis() / 1000).unwrap_or(i64::MAX)
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let path = req.path();
    if req.method() == Method::Post && path == lab::PATH && lab::on(&env) {
        return lab::publish(&env).await;
    }
    if !matches!(req.method(), Method::Get | Method::Head) {
        return Response::error("not found", 404);
    }
    let asks_log = matches!(path.as_str(), "/readyz" | "/healthz");
    let log_ok = asks_log && ask(&env, &Ask::Health).await.is_ok();
    let var = |name: &str| env.var(name).ok().map(|v| v.to_string());
    match status::answer(&path, log_ok, var) {
        None => Response::error("not found", 404),
        Some(a) => {
            let mut r = Response::ok(a.body)?.with_status(a.status);
            let headers = r.headers_mut();
            headers.set("Content-Type", a.content_type)?;
            headers.set("Cache-Control", "no-store")?;
            Ok(r)
        }
    }
}

/// What the Worker asks its log.
#[derive(serde::Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ask {
    Publish(Event),
    Read {
        subscription: String,
        after: Option<i64>,
        limit: u32,
    },
    Health,
}

/// Asks the log. A refusal is `{"refused": why}`; an `Err` is a failure
/// worth trying again.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the hub's own Durable Object (no network)"
)]
pub async fn ask(env: &Env, ask: &Ask) -> Result<String> {
    let stub = env.durable_object("LOG")?.get_by_name(OBJECT)?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(serde_json::to_string(ask)?.into()));
    let req = Request::new_with_init("https://log/", &init)?;
    let mut answer = stub.fetch_with_request(req).await?;
    let text = answer.text().await?;
    if answer.status_code() == 200 {
        Ok(text)
    } else {
        Err(Error::RustError(text))
    }
}

/// The Durable Object's own SQLite.
struct Storage(SqlStorage);

impl Sql for Storage {
    fn run(&self, statement: &str, values: Vec<Value>) -> std::result::Result<Vec<Row>, String> {
        let values = values
            .into_iter()
            .map(|v| match v {
                Value::Null => Ok(SqlStorageValue::Null),
                Value::Int(n) => SqlStorageValue::try_from_i64(n),
                Value::Text(t) => Ok(SqlStorageValue::String(t)),
            })
            .collect::<Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        let cursor = self.0.exec(statement, values).map_err(|e| e.to_string())?;
        cursor
            .raw()
            .map(|row| {
                Ok(row
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .map(from_storage)
                    .collect())
            })
            .collect()
    }
}

/// JavaScript has one number type, so a whole number can come back as a
/// float.
fn from_storage(value: SqlStorageValue) -> Value {
    match value {
        SqlStorageValue::Integer(n) => Value::Int(n),
        SqlStorageValue::Boolean(b) => b.into(),
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the log only stores whole numbers"
        )]
        SqlStorageValue::Float(f) => Value::Int(f as i64),
        SqlStorageValue::String(t) => Value::Text(t),
        SqlStorageValue::Null | SqlStorageValue::Blob(_) => Value::Null,
    }
}

#[durable_object(alarm)]
pub struct EventLog {
    state: State,
    env: Env,
    sql: Storage,
    subscriptions: std::result::Result<Vec<Subscription>, String>,
    ready: Cell<bool>,
}

impl EventLog {
    /// The log, opened once for each start of the object.
    fn log(&self) -> std::result::Result<Log<'_, Storage>, String> {
        let subscriptions = self.subscriptions.as_ref().map_err(Clone::clone)?;
        if self.ready.get() {
            return Ok(Log::new(&self.sql, subscriptions));
        }
        let log = Log::open(&self.sql, subscriptions)?;
        self.ready.set(true);
        Ok(log)
    }

    fn answer(&self, ask: Ask) -> std::result::Result<Json, String> {
        let log = self.log()?;
        Ok(match ask {
            Ask::Publish(event) => json!(log.publish(&event, now())?),
            Ask::Read {
                subscription,
                after,
                limit,
            } => match log.read(&subscription, after, limit)? {
                Some(page) => json!({
                    "events": serde_json::from_str::<Json>(&page.events).map_err(|e| e.to_string())?,
                    "next": page.next,
                    "more": page.more,
                    "missed": page.missed,
                }),
                None => json!({ "refused": "no such subscription is on" }),
            },
            Ask::Health => json!(log.report(now())?),
        })
    }

    /// Sets the alarm for the next thing to do, unless one is set sooner.
    async fn arm(&self) -> Result<()> {
        let at = self.log()?.wake_at(now())? * 1000;
        let storage = self.state.storage();
        if storage.get_alarm().await?.is_none_or(|set| set > at) {
            let from_now = at - i64::try_from(Date::now().as_millis()).unwrap_or(at);
            storage.set_alarm(from_now.max(0)).await?;
        }
        Ok(())
    }

    async fn work(&self) -> Result<()> {
        let sweeping = self.log()?.sweep_at(now())? <= now();
        if sweeping {
            self.log()?.sweep(now())?;
        }
        for _ in 0..ROUNDS {
            let due = self.log()?.due(now())?;
            if due.is_empty() {
                break;
            }
            let subscriptions = self.subscriptions.as_ref().map_err(Clone::clone)?;
            // Each subscriber on its own, so a slow one holds up nobody.
            let outcomes = join_all(
                due.iter()
                    .map(|attempt| deliver::attempt(&self.env, subscriptions, attempt, now())),
            )
            .await;
            for (attempt, outcome) in due.iter().zip(outcomes) {
                console_log!("event hub: {}: {}", attempt.id, outcome.why());
                self.log()?.finish(attempt, outcome, now())?;
            }
        }
        self.tell(sweeping).await?;
        if sweeping {
            // Only now, so a day whose report could not be written tries again.
            self.log()?.swept(now())?;
        }
        Ok(())
    }

    /// Writes the report once a day and whenever its alerts change, and
    /// logs each new alert.
    async fn tell(&self, daily: bool) -> Result<()> {
        let report = self.log()?.report(now())?;
        let alerts = serde_json::to_string(&report.alerts)?;
        let news = self.log()?.news(&alerts)?;
        if !(daily || news) {
            return Ok(());
        }
        self.env
            .bucket("ARTIFACTS")?
            .put(REPORT, serde_json::to_string(&report)?)
            .execute()
            .await?;
        if news {
            for alert in &report.alerts {
                console_error!("{}: {}", alert.key, alert.what);
            }
            self.log()?.told(&alerts)?;
        }
        Ok(())
    }
}

impl DurableObject for EventLog {
    fn new(state: State, env: Env) -> Self {
        let sql = Storage(state.storage().sql());
        Self {
            state,
            env,
            sql,
            subscriptions: crate::subscriptions(),
            ready: Cell::new(false),
        }
    }

    /// Only the hub's own Worker reaches this ([`ask`]).
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let answer = match serde_json::from_str(&req.text().await?) {
            Ok(ask) => self.answer(ask),
            Err(e) => Err(e.to_string()),
        };
        self.arm().await?;
        match answer {
            Ok(json) => Response::from_json(&json),
            Err(why) => Response::error(why, 500),
        }
    }

    async fn alarm(&self) -> Result<Response> {
        if let Err(e) = self.work().await {
            // The hub itself is broken: say so, and don't spin.
            console_error!("operate/event-hub/broken: {e}");
            self.state.storage().set_alarm(STUMBLE).await?;
            return Response::ok("failed");
        }
        self.arm().await?;
        Response::ok("done")
    }
}
