//! Cloudflare Workers glue for `operate/jobs`: the `Scheduler` SQLite
//! Durable Object (alarm-driven, zero Cron Triggers) and HTTP routes.

use serde_json::{Value, json};
use worker::{
    Context, DurableObject, Env, Headers, Method, Request, RequestInit, Response, Result, State,
    console_log, durable_object, event,
};

use crate::runner;
use crate::scheduler::{self, JobDef, RunRecord, Verdict};

const STORAGE_KEY: &str = "scheduler_state";

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

fn now_ms() -> i64 {
    worker::Date::now().as_millis() as i64
}

fn is_dry_run(env: &Env) -> bool {
    env.var("DRY_RUN")
        .map(|v| v.to_string() != "0")
        .unwrap_or(true)
}

#[durable_object(alarm)]
pub struct Scheduler {
    state: State,
    env: Env,
}

impl DurableObject for Scheduler {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let path = req.path();
        let method = req.method();
        let body: Option<Value> = if method == Method::Post {
            req.json().await.ok()
        } else {
            None
        };
        let mut st = self.load().await?;
        let now = now_ms();

        match (method, path.as_str()) {
            (Method::Get, "/state") => Response::from_json(&st),
            (Method::Post, "/sync") => {
                let defs: Vec<JobDef> = body
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or_default();
                let errors = st.sync_jobs(defs, now);
                self.save_and_arm(&st).await?;
                Response::from_json(&json!({
                    "jobs": st.jobs.len(),
                    "next_alarm_ms": st.next_alarm_ms(),
                    "errors": errors,
                }))
            }
            (Method::Post, p) if p.starts_with("/run/") => {
                let name = p.trim_start_matches("/run/");
                let Some(def) = st.jobs.get(name).map(|s| s.def.clone()) else {
                    return Response::error("unknown job", 404);
                };
                let rec = execute_job(&self.env, &def, now);
                if let Some(alert) = st.record_outcome(rec.clone()) {
                    console_log!(
                        "operate-jobs alert [{}] -> {}: {}",
                        alert.job,
                        alert.notify,
                        alert.reason
                    );
                }
                self.save_and_arm(&st).await?;
                Response::from_json(&rec)
            }
            _ => Response::error("not found", 404),
        }
    }

    async fn alarm(&self) -> Result<Response> {
        let mut st = self.load().await?;
        let now = now_ms();
        let (due, missed) = st.due_jobs(now);
        for alert in missed {
            console_log!(
                "operate-jobs alert [{}] -> {}: {}",
                alert.job,
                alert.notify,
                alert.reason
            );
        }
        for name in due {
            let Some(def) = st.jobs.get(&name).map(|s| s.def.clone()) else {
                continue;
            };
            let rec = execute_job(&self.env, &def, now_ms());
            if let Some(alert) = st.record_outcome(rec) {
                console_log!(
                    "operate-jobs alert [{}] -> {}: {}",
                    alert.job,
                    alert.notify,
                    alert.reason
                );
            }
        }
        self.save_and_arm(&st).await?;
        Response::ok("tick")
    }
}

impl Scheduler {
    async fn load(&self) -> Result<scheduler::State> {
        match self.state.storage().get::<String>(STORAGE_KEY).await? {
            Some(text) => serde_json::from_str(&text).map_err(err),
            None => Ok(scheduler::State::default()),
        }
    }

    async fn save_and_arm(&self, st: &scheduler::State) -> Result<()> {
        let storage = self.state.storage();
        storage
            .put(STORAGE_KEY, serde_json::to_string(st).map_err(err)?)
            .await?;
        if let Some(next_ms) = st.next_alarm_ms() {
            let delay_ms = (next_ms - now_ms()).max(1_000);
            storage.set_alarm(delay_ms).await?;
        }
        Ok(())
    }
}

fn execute_job(env: &Env, def: &JobDef, started_at_ms: i64) -> RunRecord {
    let ended_at_ms = now_ms();
    if is_dry_run(env) {
        return runner::dry_run(def, started_at_ms, ended_at_ms);
    }
    match runner::CommandKind::parse(&def.command) {
        Some(runner::CommandKind::HealthPing) => RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms,
            verdict: Verdict::Ok,
            changed: false,
            summary: "health-ping ok".to_string(),
        },
        Some(other) => RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms,
            verdict: Verdict::Ok,
            changed: false,
            summary: format!("{other:?}: live broker execution pending Phase 3"),
        },
        None => RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms,
            verdict: Verdict::Failed,
            changed: false,
            summary: format!("unknown job command `{}`", def.command),
        },
    }
}

async fn call_scheduler(
    env: &Env,
    method: Method,
    path: &str,
    body: Option<String>,
) -> Result<Response> {
    let stub = env
        .durable_object("SCHEDULER")?
        .id_from_name("main")?
        .get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(method);
    if let Some(b) = body {
        let h = Headers::new();
        h.set("Content-Type", "application/json")?;
        init.with_headers(h);
        init.with_body(Some(b.into()));
    }
    let req = Request::new_with_init(&format!("http://do{path}"), &init)?;
    stub.fetch_with_request(req).await
}

#[event(fetch)]
pub async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let path = req.path();
    let method = req.method();
    match (method, path.as_str()) {
        (Method::Get, "/health") => Response::ok("ok"),
        (Method::Get, "/version.json") => {
            let body = crate::version_json(|k| env.var(k).ok().map(|v| v.to_string()));
            let h = Headers::new();
            h.set("Content-Type", "application/json")?;
            Ok(Response::ok(body)?.with_headers(h))
        }
        (Method::Get, "/v1/jobs") => call_scheduler(&env, Method::Get, "/state", None).await,
        (Method::Post, "/v1/jobs/sync") => {
            let text = req.text().await?;
            call_scheduler(&env, Method::Post, "/sync", Some(text)).await
        }
        (Method::Post, p) if p.starts_with("/v1/jobs/") && p.ends_with("/run") => {
            let name = p.trim_start_matches("/v1/jobs/").trim_end_matches("/run");
            call_scheduler(&env, Method::Post, &format!("/run/{name}"), None).await
        }
        _ => Response::error("not found", 404),
    }
}
