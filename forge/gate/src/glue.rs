//! The Worker: routes, GitLab calls and the local D1.
//!
//! Routes:
//! - `GET  /v1/health`
//! - `GET  /v1/approved/<project>/<sha>`: the verdict, read only. The
//!   jimhillr-gate CI job applies the same rules itself, so it never needs
//!   to reach this Worker.
//! - `POST /v1/webhooks/gitlab`: merge request and approval events, checked
//!   against `GATE_WEBHOOK_SECRET`.
//! - `POST /v1/poll`, and the cron: sync every open MR into main.
//!
//! Syncing an MR posts the `jimhillr/gate` status when the verdict changes,
//! and retries a failed gate job once the change is approved, so the
//! pipeline turns green without anyone pressing Retry.

use serde_json::{Value, json};
use worker::wasm_bindgen::JsValue;
use worker::{
    Context, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result, ScheduleContext,
    ScheduledEvent, event,
};

use crate::budget::{self, Spend};
use crate::gitlab;
use crate::policy::{self, Change, Verdict};
use crate::reviewers::Reviewers;

const HOST_KIND: &str = "gitlab";

struct Gate {
    env: Env,
    api: String,
    token: String,
    projects: Vec<String>,
    reviewers: Reviewers,
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    match route(req, env).await {
        Ok(r) => Ok(r),
        Err(e) => Response::error(format!("gate error: {e}"), 500),
    }
}

#[event(scheduled)]
async fn scheduled(_e: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    if let Ok(gate) = Gate::new(env)
        && let Err(e) = gate.poll().await
    {
        worker::console_error!("poll failed: {e}");
    }
}

async fn route(mut req: Request, env: Env) -> Result<Response> {
    let path = req.path();
    let method = req.method();
    if method == Method::Get && path == "/v1/health" {
        return Response::from_json(&json!({"ok": true, "name": gitlab::STATUS_NAME}));
    }
    let gate = Gate::new(env)?;
    if method == Method::Get
        && let Some(rest) = path.strip_prefix("/v1/approved/")
    {
        let Some((project, sha)) = rest.rsplit_once('/') else {
            return Response::error("use /v1/approved/<project>/<sha>", 400);
        };
        let project = decode(project);
        let v = gate.verdict_for_sha(&project, sha).await?;
        return Response::from_json(&v);
    }
    if method == Method::Post && path == "/v1/webhooks/gitlab" {
        let secret = gate.env.secret("GATE_WEBHOOK_SECRET")?.to_string();
        let given = req.headers().get("X-Gitlab-Token")?.unwrap_or_default();
        if secret.is_empty() || !same(&given, &secret) {
            return Response::error("bad webhook token", 401);
        }
        let body: Value = req.json().await?;
        return match webhook_target(&body) {
            Some((project, iid)) if gate.projects.contains(&project) => {
                let v = gate.sync(&project, iid).await?;
                Response::from_json(&v)
            }
            Some(_) => Response::error("project not served by this gate", 403),
            None => Response::ok("ignored"),
        };
    }
    if method == Method::Post && path == "/v1/poll" {
        let out = gate.poll().await?;
        return Response::from_json(&out);
    }
    Response::error("not found", 404)
}

/// The project and MR a webhook is about: merge request events (including
/// approve and unapprove) and notes on an MR.
fn webhook_target(body: &Value) -> Option<(String, u64)> {
    let project = body
        .get("project")?
        .get("path_with_namespace")?
        .as_str()?
        .to_string();
    let iid = match body.get("object_kind")?.as_str()? {
        "merge_request" => body.get("object_attributes")?.get("iid")?.as_u64()?,
        "note" => body.get("merge_request")?.get("iid")?.as_u64()?,
        _ => return None,
    };
    Some((project, iid))
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

fn decode(s: &str) -> String {
    s.replace("%2F", "/").replace("%2f", "/")
}

fn now_ms() -> i64 {
    // Milliseconds since the epoch fit an i64 for any real date.
    #[allow(clippy::cast_possible_truncation)]
    {
        worker::Date::now().as_millis() as i64
    }
}

impl Gate {
    fn new(env: Env) -> Result<Self> {
        let api = env.var("GITLAB_API")?.to_string();
        let token = env.secret("GITLAB_TOKEN")?.to_string();
        let projects = env
            .var("GATE_PROJECTS")?
            .to_string()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let reviewers = Reviewers::builtin().map_err(worker::Error::RustError)?;
        Ok(Self {
            env,
            api,
            token,
            projects,
            reviewers,
        })
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "calls the GitLab API with the gate's token"
    )]
    async fn call(&self, method: Method, url: &str, body: Option<&Value>) -> Result<(u16, Value)> {
        let headers = Headers::new();
        headers.set("PRIVATE-TOKEN", &self.token)?;
        headers.set("User-Agent", "jimhillr-gate")?;
        let mut init = RequestInit::new();
        init.with_method(method).with_headers(headers.clone());
        if let Some(b) = body {
            headers.set("Content-Type", "application/json")?;
            init.with_headers(headers)
                .with_body(Some(JsValue::from_str(&b.to_string())));
        }
        let mut resp = Fetch::Request(Request::new_with_init(url, &init)?)
            .send()
            .await?;
        let status = resp.status_code();
        let text = resp.text().await.unwrap_or_default();
        let v = serde_json::from_str(&text).unwrap_or(Value::String(text));
        Ok((status, v))
    }

    async fn get(&self, url: &str) -> Result<Value> {
        let (status, v) = self.call(Method::Get, url, None).await?;
        if !(200..300).contains(&status) {
            return Err(worker::Error::RustError(format!(
                "GET {url}: HTTP {status}"
            )));
        }
        Ok(v)
    }

    /// One write to the host, inside the budget. A 429 stops every later
    /// write until the stop row is deleted by hand.
    async fn write(&self, what: &str, url: &str, body: Option<&Value>) -> Result<Option<Value>> {
        let db = self.env.d1("DB")?;
        let since = (now_ms() - budget::HOUR_MS) as f64;
        let used = db
            .prepare("SELECT COUNT(*) AS n FROM writes WHERE at > ?1")
            .bind(&[JsValue::from_f64(since)])?
            .first::<Value>(None)
            .await?
            .and_then(|r| r.get("n").and_then(Value::as_u64))
            .unwrap_or(0);
        let stop = db
            .prepare("SELECT reason FROM stops WHERE host = ?1")
            .bind(&[JsValue::from_str(HOST_KIND)])?
            .first::<Value>(None)
            .await?
            .and_then(|r| r.get("reason").and_then(Value::as_str).map(str::to_string));
        let used = u32::try_from(used).unwrap_or(u32::MAX);
        match budget::check(
            used,
            self.reviewers.budgets.gate_writes_per_hour,
            stop.as_deref(),
        ) {
            Spend::Ok => {}
            Spend::OverBudget { used, cap } => {
                worker::console_warn!("skipping {what}: {used} of {cap} writes used this hour");
                return Ok(None);
            }
            Spend::Stopped(reason) => {
                worker::console_warn!("skipping {what}: writes stopped ({reason})");
                return Ok(None);
            }
        }
        db.prepare("INSERT INTO writes (at, what) VALUES (?1, ?2)")
            .bind(&[JsValue::from_f64(now_ms() as f64), JsValue::from_str(what)])?
            .run()
            .await?;
        let (status, v) = self.call(Method::Post, url, body).await?;
        if budget::is_rate_limit(status) {
            db.prepare("INSERT OR REPLACE INTO stops (host, reason, at) VALUES (?1, ?2, ?3)")
                .bind(&[
                    JsValue::from_str(HOST_KIND),
                    JsValue::from_str(&format!("HTTP 429 on {what}")),
                    JsValue::from_f64(now_ms() as f64),
                ])?
                .run()
                .await?;
            return Err(worker::Error::RustError(format!(
                "{what}: rate limited, writes stopped"
            )));
        }
        if !(200..300).contains(&status) {
            return Err(worker::Error::RustError(format!(
                "{what}: HTTP {status}: {v}"
            )));
        }
        Ok(Some(v))
    }

    async fn evaluate(&self, project: &str, iid: u64, sha: &str) -> Result<Verdict> {
        let api = &self.api;
        let notes = self.get(&gitlab::notes(api, project, iid)).await?;
        let versions = self.get(&gitlab::versions(api, project, iid)).await?;
        let diffs = self.get(&gitlab::diffs(api, project, iid)).await?;
        let paths = gitlab::paths(&diffs);
        let events = gitlab::events(&notes);
        Ok(policy::verdict(
            &self.reviewers,
            &Change {
                host_kind: HOST_KIND,
                project,
                number: iid,
                sha,
                head_at: gitlab::head_at(&versions, sha),
                paths: &paths,
                events: &events,
            },
        ))
    }

    async fn verdict_for_sha(&self, project: &str, sha: &str) -> Result<Verdict> {
        if !self.projects.iter().any(|p| p == project) {
            return Ok(policy::unknown(
                project,
                sha,
                "project not served by this gate",
            ));
        }
        let mrs = self
            .get(&gitlab::mrs_for_commit(&self.api, project, sha))
            .await?;
        let Some(iid) = gitlab::mr_for_head(&mrs, sha) else {
            return Ok(policy::unknown(
                project,
                sha,
                "no open merge request into main has this commit as its head",
            ));
        };
        let v = self.evaluate(project, iid, sha).await?;
        self.store(&v, None).await?;
        Ok(v)
    }

    async fn stored_post(&self, project: &str, sha: &str) -> Result<Option<String>> {
        let row = self
            .env
            .d1("DB")?
            .prepare("SELECT posted FROM verdicts WHERE project = ?1 AND sha = ?2")
            .bind(&[JsValue::from_str(project), JsValue::from_str(sha)])?
            .first::<Value>(None)
            .await?;
        Ok(row.and_then(|r| r.get("posted").and_then(Value::as_str).map(str::to_string)))
    }

    async fn store(&self, v: &Verdict, posted: Option<&str>) -> Result<()> {
        let body = serde_json::to_string(v).map_err(|e| worker::Error::RustError(e.to_string()))?;
        let posted = match posted {
            Some(p) => JsValue::from_str(p),
            None => match self.stored_post(&v.project, &v.sha).await? {
                Some(p) => JsValue::from_str(&p),
                None => JsValue::NULL,
            },
        };
        self.env
            .d1("DB")?
            .prepare(
                "INSERT OR REPLACE INTO verdicts (project, sha, change, approved, verdict, posted, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, datetime('now'))",
            )
            .bind(&[
                JsValue::from_str(&v.project),
                JsValue::from_str(&v.sha),
                JsValue::from_f64(v.change as f64),
                JsValue::from_f64(if v.approved { 1.0 } else { 0.0 }),
                JsValue::from_str(&body),
                posted,
            ])?
            .run()
            .await?;
        Ok(())
    }

    /// Evaluate one MR, post the status if it changed, and retry the gate
    /// job once it is approved.
    async fn sync(&self, project: &str, iid: u64) -> Result<Verdict> {
        let m = self.get(&gitlab::mr(&self.api, project, iid)).await?;
        let Some(open) = gitlab::parse_mr(&m) else {
            return Err(worker::Error::RustError(format!("MR !{iid}: unreadable")));
        };
        let v = self.evaluate(project, iid, &open.sha).await?;
        let want = if v.approved { "success" } else { "failed" };
        let had = self.stored_post(project, &open.sha).await?;
        let mut posted = had.clone();
        let post_status = self
            .env
            .var("GATE_POST_STATUS")
            .map(|s| s.to_string() == "true")
            .unwrap_or(false);
        if post_status && had.as_deref() != Some(want) {
            let body = gitlab::status_body(v.approved, &v.reason);
            if self
                .write(
                    "status",
                    &gitlab::status(&self.api, project, &open.sha),
                    Some(&body),
                )
                .await?
                .is_some()
            {
                posted = Some(want.to_string());
            }
        }
        self.store(&v, posted.as_deref()).await?;
        if v.approved
            && let Some(pipeline) = open.pipeline
        {
            let jobs = self
                .get(&gitlab::pipeline_jobs(&self.api, project, pipeline))
                .await?;
            if let Some(job) = gitlab::failed_gate_job(&jobs) {
                self.write(
                    "retry gate job",
                    &gitlab::retry_job(&self.api, project, job),
                    None,
                )
                .await?;
            }
        }
        Ok(v)
    }

    async fn poll(&self) -> Result<Value> {
        let mut out = vec![];
        for project in &self.projects {
            let list = self.get(&gitlab::open_mrs(&self.api, project)).await?;
            for m in list.as_array().into_iter().flatten() {
                if let Some(open) = gitlab::parse_mr(m) {
                    match self.sync(project, open.iid).await {
                        Ok(v) => out.push(json!({"project": project, "mr": open.iid, "approved": v.approved, "reason": v.reason})),
                        Err(e) => out.push(json!({"project": project, "mr": open.iid, "error": e.to_string()})),
                    }
                }
            }
        }
        Ok(Value::Array(out))
    }
}
