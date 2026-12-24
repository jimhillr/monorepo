//! The probe's workers-rs glue, built only for wasm: the status routes
//! (reachable only over a service binding, since the Worker has no public
//! host) and the `Probe` Durable Object, which keeps the state and the
//! rows and whose alarm is the timer.

use serde_json::{Value, json};
use worker::{
    Context, Date, DurableObject, Env, ListOptions, Method, Request, RequestInit, Response, Result,
    State, durable_object, event,
};

use crate::{Row, State as ProbeState, Trigger, summary, version_json};

/// The one object, by name.
const OBJECT: &str = "probe";
/// Storage keys.
const STATE: &str = "state";
const ROW_PREFIX: &str = "row:";

fn now_secs() -> u64 {
    Date::now().as_millis() / 1000
}

/// The status routes, each with the headers every public surface sends
/// (security rule 3).
#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let mut response = status(&req, &env)?;
    let headers = response.headers_mut();
    headers.set("X-Content-Type-Options", "nosniff")?;
    headers.set("Referrer-Policy", "no-referrer")?;
    headers.set(
        "Strict-Transport-Security",
        "max-age=31536000; includeSubDomains",
    )?;
    headers.set(
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    )?;
    Ok(response)
}

fn status(req: &Request, env: &Env) -> Result<Response> {
    match (req.method(), req.path().as_str()) {
        (Method::Get, "/health" | "/livez" | "/readyz" | "/startupz" | "/healthz") => {
            Response::ok("ok")
        }
        (Method::Get, "/version.json" | "/infoz") => {
            let body = version_json(|n| env.var(n).ok().map(|v| v.to_string()));
            let mut r = Response::ok(body)?;
            r.headers_mut().set("Content-Type", "application/json")?;
            Ok(r)
        }
        _ => Response::error("not found", 404),
    }
}

/// Calls the `Probe` object: `begin`, `record` or `rows`.
#[expect(
    clippy::disallowed_methods,
    reason = "builds a request to the probe's own Durable Object (no network)"
)]
pub async fn object(env: &Env, op: &str, body: &Value) -> Result<Value> {
    let stub = env
        .durable_object("PROBE")?
        .id_from_name(OBJECT)?
        .get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(body.to_string().into()));
    let req = Request::new_with_init(&format!("https://probe/{op}"), &init)?;
    stub.fetch_with_request(req).await?.json().await
}

/// Keeps the probe's state and rows; its alarm is the timer.
#[durable_object(alarm)]
pub struct Probe {
    state: State,
    env: Env,
}

impl Probe {
    async fn load(&self) -> Result<ProbeState> {
        Ok(self.state.storage().get(STATE).await?.unwrap_or_default())
    }

    /// Keeps a row, takes it into the state and sets the next alarm.
    async fn keep(&self, mut s: ProbeState, row: &Row) -> Result<()> {
        let now = now_secs();
        s.record(row, now);
        let storage = self.state.storage();
        let key = format!("{ROW_PREFIX}{:015}", row.at_ms);
        storage.put(&key, serde_json::to_string(row)?).await?;
        storage.put(STATE, &s).await?;
        self.schedule(&s, now).await
    }

    /// Sets the alarm to the state's next run, or clears it once the week
    /// is over.
    async fn schedule(&self, s: &ProbeState, now: u64) -> Result<()> {
        let storage = self.state.storage();
        match s.next_alarm(now) {
            Some(at) => {
                let ms = i64::try_from(at.saturating_sub(now) * 1000).unwrap_or(i64::MAX);
                storage.set_alarm(ms).await
            }
            None => storage.delete_alarm().await,
        }
    }

    async fn rows(&self, limit: usize) -> Result<Value> {
        let map = self
            .state
            .storage()
            .list_with_options(ListOptions::new().prefix(ROW_PREFIX))
            .await?;
        let rows: Vec<Row> = map
            .values()
            .into_iter()
            .filter_map(|v| v.ok()?.as_string())
            .filter_map(|t| serde_json::from_str(&t).ok())
            .collect();
        let latest: Vec<&Row> = rows.iter().rev().take(limit).collect();
        let s = self.load().await?;
        Ok(json!({
            "state": s,
            "ends_at": s.ends_at(),
            "rows_total": rows.len(),
            "summary": summary(&rows),
            "rows": latest,
        }))
    }
}

impl DurableObject for Probe {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    /// Internal only, reached through the `PROBE` binding.
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let body: Value = req.json().await.unwrap_or_default();
        let now = now_secs();
        match req.path().as_str() {
            // A run started by a request: refuse, or start the week (once)
            // and say whether to keep the echo headers.
            "/begin" => {
                let mut s = self.load().await?;
                if let Some(why) = s.refuse(now) {
                    return Response::from_json(&json!({ "refuse": why }));
                }
                s.start(now);
                self.state.storage().put(STATE, &s).await?;
                if self.state.storage().get_alarm().await?.is_none() {
                    self.schedule(&s, now).await?;
                }
                Response::from_json(
                    &json!({ "ok": true, "keep_headers": s.keeps_headers(Trigger::Request, now) }),
                )
            }
            "/record" => {
                let row: Row = serde_json::from_value(body)?;
                self.keep(self.load().await?, &row).await?;
                Response::from_json(&json!({ "kept": row.at_ms }))
            }
            "/rows" => {
                let limit = body["limit"]
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .unwrap_or(200);
                Response::from_json(&self.rows(limit).await?)
            }
            _ => Response::error("not found", 404),
        }
    }

    /// The timer: one run unless the week is over or GitHub asked us to
    /// wait, then the next alarm.
    async fn alarm(&self) -> Result<Response> {
        let now = now_secs();
        let s = self.load().await?;
        if s.refuse(now).is_some() {
            self.schedule(&s, now).await?;
            return Response::ok("not run");
        }
        let keep = s.keeps_headers(Trigger::Timer, now);
        let row = crate::measure::run(&self.env, Trigger::Timer, keep).await;
        // Reload: a run started by a request may have been kept meanwhile.
        self.keep(self.load().await?, &row).await?;
        Response::ok("ran")
    }
}
