//! Cloudflare Workers glue for `operate/jobs`: the `Scheduler` SQLite
//! Durable Object (alarm-driven, zero Cron Triggers) and HTTP routes.

use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use serde_json::{Value, json};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use worker::{
    Context, DurableObject, Env, Headers, Method, Request, RequestInit, Response, Result, State,
    console_log, durable_object, event,
};

use crate::github_app;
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
                let rec = execute_job(&self.env, &def, now).await;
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
            let rec = execute_job(&self.env, &def, now_ms()).await;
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

async fn github_request(
    api: &str,
    token: &str,
    method: Method,
    path: &str,
) -> std::result::Result<(u16, String), String> {
    let url = format!("{api}{path}");
    let h = Headers::new();
    let _ = h.set("Authorization", &format!("Bearer {token}"));
    let _ = h.set("Accept", "application/vnd.github+json");
    let _ = h.set("User-Agent", "jimhillr-operate-jobs");
    let _ = h.set("X-GitHub-Api-Version", "2022-11-28");
    let mut init = RequestInit::new();
    init.with_method(method);
    init.with_headers(h);
    let req = Request::new_with_init(&url, &init).map_err(|e| e.to_string())?;
    let mut resp = worker::Fetch::Request(req)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status_code();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    Ok((status, text))
}

async fn run_github_prune_caches(
    api: &str,
    repo: &str,
    token: &str,
    now_s: i64,
) -> std::result::Result<(bool, String), String> {
    let mut caches = Vec::new();
    for page in 1..=20 {
        let (status, text) = github_request(
            api,
            token,
            Method::Get,
            &format!("/repos/{repo}/actions/caches?per_page=100&page={page}"),
        )
        .await?;
        if !(200..300).contains(&status) {
            return Err(format!("list caches HTTP {status}"));
        }
        let body: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let batch: Vec<crate::github::ActionsCache> = body
            .get("actions_caches")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let n = batch.len();
        caches.extend(batch);
        if n < 100 {
            break;
        }
    }

    let mut artifacts = Vec::new();
    for page in 1..=20 {
        let (status, text) = github_request(
            api,
            token,
            Method::Get,
            &format!("/repos/{repo}/actions/artifacts?per_page=100&page={page}"),
        )
        .await?;
        if !(200..300).contains(&status) {
            return Err(format!("list artifacts HTTP {status}"));
        }
        let body: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let batch: Vec<crate::github::ActionsArtifact> = body
            .get("artifacts")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let n = batch.len();
        artifacts.extend(batch);
        if n < 100 {
            break;
        }
    }

    let plan = crate::github::plan_storage_prune(
        &caches,
        &artifacts,
        now_s,
        crate::github::DEFAULT_CACHE_IDLE_DAYS,
        crate::github::DEFAULT_SMOKE_KEEP_DAYS,
    );
    let mut deleted = 0usize;
    let mut failed = 0usize;
    for id in &plan.cache_ids {
        match github_request(
            api,
            token,
            Method::Delete,
            &format!("/repos/{repo}/actions/caches/{id}"),
        )
        .await
        {
            Ok((s, _)) if (200..300).contains(&s) || s == 404 => deleted += 1,
            _ => failed += 1,
        }
    }
    for id in &plan.artifact_ids {
        match github_request(
            api,
            token,
            Method::Delete,
            &format!("/repos/{repo}/actions/artifacts/{id}"),
        )
        .await
        {
            Ok((s, _)) if (200..300).contains(&s) || s == 404 => deleted += 1,
            _ => failed += 1,
        }
    }
    if failed > 0 {
        return Err(format!("deleted {deleted}, failed {failed}"));
    }
    Ok((
        deleted > 0,
        format!(
            "pruned {} cache(s) and {} artifact(s), reclaimed {} MB",
            plan.cache_ids.len(),
            plan.artifact_ids.len(),
            plan.reclaim_bytes / 1_048_576
        ),
    ))
}

async fn run_github_delete_branches(
    api: &str,
    repo: &str,
    token: &str,
    now_s: i64,
) -> std::result::Result<(bool, String), String> {
    let mut open_heads = std::collections::BTreeSet::new();
    for page in 1..=10 {
        let (status, text) = github_request(
            api,
            token,
            Method::Get,
            &format!("/repos/{repo}/pulls?state=open&per_page=100&page={page}"),
        )
        .await?;
        if !(200..300).contains(&status) {
            return Err(format!("list open PRs HTTP {status}"));
        }
        let arr: Vec<Value> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let n = arr.len();
        for pr in arr {
            if pr.pointer("/head/repo/full_name").and_then(Value::as_str) == Some(repo)
                && let Some(r) = pr.pointer("/head/ref").and_then(Value::as_str)
            {
                open_heads.insert(r.to_string());
            }
        }
        if n < 100 {
            break;
        }
    }

    let cutoff = now_s - crate::github::DEFAULT_CLOSED_PR_DAYS * 86_400;
    let mut candidates = Vec::new();
    let (status, text) = github_request(
        api,
        token,
        Method::Get,
        &format!("/repos/{repo}/pulls?state=closed&sort=updated&direction=desc&per_page=100"),
    )
    .await?;
    if !(200..300).contains(&status) {
        return Err(format!("list closed PRs HTTP {status}"));
    }
    let closed: Vec<Value> = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    for pr in closed {
        let same_repo = pr.pointer("/head/repo/full_name").and_then(Value::as_str) == Some(repo);
        let closed_at = pr
            .get("closed_at")
            .and_then(Value::as_str)
            .and_then(crate::github::parse_iso8601_secs);
        if same_repo
            && let Some(ts) = closed_at
            && ts < cutoff
            && let Some(r) = pr.pointer("/head/ref").and_then(Value::as_str)
        {
            candidates.push(r.to_string());
        }
    }

    let to_delete = crate::github::plan_branch_deletes(&candidates, &open_heads, "main");
    let mut deleted = 0usize;
    let mut failed = 0usize;
    for branch in &to_delete {
        let encoded = crate::github::encode_ref_path(branch);
        match github_request(
            api,
            token,
            Method::Delete,
            &format!("/repos/{repo}/git/refs/heads/{encoded}"),
        )
        .await
        {
            Ok((s, _)) if (200..300).contains(&s) => deleted += 1,
            Ok((422 | 404, _)) => {}
            _ => failed += 1,
        }
    }
    if failed > 0 {
        return Err(format!("deleted {deleted} branch(es), failed {failed}"));
    }
    Ok((deleted > 0, format!("deleted {deleted} stale branch(es)")))
}

async fn sign_rs256(pkcs8: &[u8], data: &[u8]) -> std::result::Result<Vec<u8>, JsValue> {
    let crypto = Reflect::get(&js_sys::global(), &"crypto".into())?;
    let subtle = Reflect::get(&crypto, &"subtle".into())?;
    let algo = Object::new();
    Reflect::set(&algo, &"name".into(), &"RSASSA-PKCS1-v1_5".into())?;
    Reflect::set(&algo, &"hash".into(), &"SHA-256".into())?;
    let usages = Array::of1(&"sign".into());
    let import: Function = Reflect::get(&subtle, &"importKey".into())?.dyn_into()?;
    let args = Array::of5(
        &"pkcs8".into(),
        &Uint8Array::from(pkcs8).into(),
        &algo,
        &JsValue::FALSE,
        &usages,
    );
    let key = JsFuture::from(Promise::from(import.apply(&subtle, &args)?)).await?;
    let sign: Function = Reflect::get(&subtle, &"sign".into())?.dyn_into()?;
    let args = Array::of3(&algo, &key, &Uint8Array::from(data).into());
    let sig = JsFuture::from(Promise::from(sign.apply(&subtle, &args)?)).await?;
    Ok(Uint8Array::new(&sig).to_vec())
}

async fn github_post_json(
    api: &str,
    bearer: &str,
    path: &str,
    body: &Value,
) -> std::result::Result<(u16, String), String> {
    let url = format!("{api}{path}");
    let h = Headers::new();
    let _ = h.set("Authorization", &format!("Bearer {bearer}"));
    let _ = h.set("Accept", "application/vnd.github+json");
    let _ = h.set("Content-Type", "application/json");
    let _ = h.set("User-Agent", "jimhillr-operate-jobs");
    let _ = h.set("X-GitHub-Api-Version", "2022-11-28");
    let mut init = RequestInit::new();
    init.with_method(Method::Post);
    init.with_headers(h);
    init.with_body(Some(body.to_string().into()));
    let req = Request::new_with_init(&url, &init).map_err(|e| e.to_string())?;
    let mut resp = worker::Fetch::Request(req)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status_code();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    Ok((status, text))
}

async fn mint_installation_token(
    env: &Env,
    api: &str,
    repo: &str,
    kind: runner::CommandKind,
    now_s: i64,
) -> std::result::Result<String, String> {
    let app_id = env
        .secret("GITHUB_APP_ID")
        .map(|v| v.to_string())
        .or_else(|_| env.var("GITHUB_APP_ID").map(|v| v.to_string()))
        .map_err(|_| "GITHUB_APP_ID not set".to_string())?;
    let pem = env
        .secret("GITHUB_APP_KEY")
        .map(|s| s.to_string())
        .map_err(|_| "GITHUB_APP_KEY not set".to_string())?;
    let der = github_app::pkcs8_der(&pem)?;
    let input = github_app::jwt_signing_input(&app_id, now_s);
    let sig = sign_rs256(&der, input.as_bytes())
        .await
        .map_err(|_| "signing GitHub App JWT failed".to_string())?;
    let jwt = github_app::jwt(&input, &sig);

    let (status, text) = github_request(
        api,
        &jwt,
        Method::Get,
        &format!("/repos/{repo}/installation"),
    )
    .await?;
    if !(200..300).contains(&status) {
        return Err(format!("lookup app installation HTTP {status}"));
    }
    let inst: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let inst_id = inst["id"]
        .as_u64()
        .ok_or_else(|| "no GitHub App installation id on repo".to_string())?;
    let repo_name = repo.split_once('/').map(|(_, r)| r).unwrap_or(repo);
    let body = github_app::installation_token_request(repo_name, kind);
    let (status, text) = github_post_json(
        api,
        &jwt,
        &format!("/app/installations/{inst_id}/access_tokens"),
        &body,
    )
    .await?;
    if !(200..300).contains(&status) {
        return Err(format!("mint installation token HTTP {status}"));
    }
    let resp: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    resp["token"]
        .as_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| "missing token in installation response".to_string())
}

async fn execute_job(env: &Env, def: &JobDef, started_at_ms: i64) -> RunRecord {
    if is_dry_run(env) {
        return runner::dry_run(def, started_at_ms, now_ms());
    }
    let api = env
        .var("GITHUB_API")
        .map(|v| v.to_string())
        .unwrap_or_else(|_| "https://api.github.com".to_string());
    let repo = env
        .var("GITHUB_REPO")
        .map(|v| v.to_string())
        .unwrap_or_else(|_| "jimhillr/monorepo".to_string());
    let now_s = started_at_ms / 1000;

    let Some(kind) = runner::CommandKind::parse(&def.command) else {
        return RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: now_ms(),
            verdict: Verdict::Failed,
            changed: false,
            summary: format!("unknown job command `{}`", def.command),
        };
    };

    if kind == runner::CommandKind::HealthPing {
        return RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: now_ms(),
            verdict: Verdict::Ok,
            changed: false,
            summary: "health-ping ok".to_string(),
        };
    }

    let token = match mint_installation_token(env, &api, &repo, kind, now_s).await {
        Ok(t) => t,
        Err(e) => {
            return RunRecord {
                job: def.name.clone(),
                started_at_ms,
                ended_at_ms: now_ms(),
                verdict: Verdict::Failed,
                changed: false,
                summary: e,
            };
        }
    };

    let outcome = match kind {
        runner::CommandKind::GithubPruneCaches => {
            run_github_prune_caches(&api, &repo, &token, now_s).await
        }
        runner::CommandKind::GithubDeleteBranches => {
            run_github_delete_branches(&api, &repo, &token, now_s).await
        }
        runner::CommandKind::HealthPing => Ok((false, "health-ping ok".to_string())),
    };

    match outcome {
        Ok((changed, summary)) => RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: now_ms(),
            verdict: if changed {
                Verdict::Changed
            } else {
                Verdict::Ok
            },
            changed,
            summary,
        },
        Err(e) => RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: now_ms(),
            verdict: Verdict::Failed,
            changed: false,
            summary: e,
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
