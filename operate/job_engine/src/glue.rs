//! Cloudflare Workers glue for `operate/jobs`: the `Scheduler` SQLite
//! Durable Object (alarm-driven, zero Cron Triggers) and HTTP routes.

use serde_json::{Value, json};
use worker::{
    Context, DurableObject, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result,
    State, console_log, durable_object, event,
};

use std::collections::BTreeSet;

use crate::billing::{self, BillingReport, VendorBudget};
use crate::free_tiers::{self, CloudflareSnapshot, Limits};
use crate::osv::{self, DependencyAuditReport};
use crate::public_surfaces::{self, LiveAccount};
use crate::retire::{self, PagesProject, RetireReport};
use crate::runner;
use crate::scheduler::{self, Alert, JobDef, RunRecord, Verdict};

const STORAGE_KEY: &str = "scheduler_state";
const CF_API: &str = "https://api.cloudflare.com/client/v4";
const GH_API: &str = "https://api.github.com";
const DEFAULT_POSTHOG_HOST: &str = "https://us.posthog.com";

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

fn now_ms() -> i64 {
    worker::Date::now().as_millis() as i64
}

fn iso_utc_from_ms(ms: i64) -> String {
    let date = worker::js_sys::Date::new(&worker::wasm_bindgen::JsValue::from_f64(ms as f64));
    date.to_iso_string()
        .as_string()
        .unwrap_or_else(|| "1970-01-01T00:00:00Z".to_string())
}

fn ymd_days_ago(ms: i64, days: i64) -> String {
    let past = ms - days * 86_400_000;
    let iso = iso_utc_from_ms(past);
    iso.get(..10).unwrap_or("1970-01-01").to_string()
}

fn is_dry_run(env: &Env) -> bool {
    env.var("DRY_RUN")
        .map(|v| v.to_string() != "0")
        .unwrap_or(true)
}

fn record_storage_key(job: &str) -> String {
    format!("record:{job}")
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
            (Method::Get, "/alerts") => Response::from_json(&st.alerts),
            (Method::Get, p) if p.starts_with("/record/") => {
                let job = p.trim_start_matches("/record/");
                match self
                    .state
                    .storage()
                    .get::<String>(&record_storage_key(job))
                    .await?
                {
                    Some(text) => {
                        let h = Headers::new();
                        h.set("Content-Type", "application/json")?;
                        Ok(Response::ok(text)?.with_headers(h))
                    }
                    None => Response::error("no record", 404),
                }
            }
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
                let (rec, payload) = execute_job(&self.env, &def, now).await;
                if let Some(json_payload) = payload {
                    self.state
                        .storage()
                        .put(&record_storage_key(&def.name), json_payload)
                        .await?;
                }
                if let Some(alert) = st.record_outcome(rec.clone()) {
                    emit_alert(&self.env, &mut st, &alert, now_ms()).await;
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
            emit_alert(&self.env, &mut st, &alert, now).await;
        }
        for name in due {
            let Some(def) = st.jobs.get(&name).map(|s| s.def.clone()) else {
                continue;
            };
            let (rec, payload) = execute_job(&self.env, &def, now_ms()).await;
            if let Some(json_payload) = payload {
                self.state
                    .storage()
                    .put(&record_storage_key(&def.name), json_payload)
                    .await?;
            }
            if let Some(alert) = st.record_outcome(rec) {
                emit_alert(&self.env, &mut st, &alert, now_ms()).await;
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

async fn emit_alert(env: &Env, st: &mut scheduler::State, alert: &Alert, ts_ms: i64) {
    st.record_alert(alert, ts_ms);
    console_log!(
        "operate-jobs alert [{}] -> {}: {}",
        alert.job,
        alert.notify,
        alert.reason
    );
    if let Ok(url) = env.var("WATCHDOG_URL") {
        let target = url.to_string();
        if !target.is_empty() {
            let payload = json!({
                "timestamp_ms": ts_ms,
                "job": alert.job,
                "notify": alert.notify,
                "reason": alert.reason,
            })
            .to_string();
            let _ = post_json(&target, None, payload).await;
        }
    }
}

async fn cf_get(token: &str, url: &str) -> std::result::Result<String, String> {
    let h = Headers::new();
    h.set("Authorization", &format!("Bearer {token}"))
        .map_err(|e| e.to_string())?;
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(h);
    let req = Request::new_with_init(url, &init).map_err(|e| e.to_string())?;
    let mut resp = Fetch::Request(req)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    resp.text().await.map_err(|e| e.to_string())
}

async fn post_json(
    url: &str,
    bearer: Option<&str>,
    body: String,
) -> std::result::Result<String, String> {
    let h = Headers::new();
    h.set("Content-Type", "application/json")
        .map_err(|e| e.to_string())?;
    if let Some(tok) = bearer {
        h.set("Authorization", &format!("Bearer {tok}"))
            .map_err(|e| e.to_string())?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(h)
        .with_body(Some(body.into()));
    let req = Request::new_with_init(url, &init).map_err(|e| e.to_string())?;
    let mut resp = Fetch::Request(req)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    resp.text().await.map_err(|e| e.to_string())
}

async fn run_free_tier_usage(
    env: &Env,
    def: &JobDef,
    started_at_ms: i64,
) -> (RunRecord, Option<String>) {
    let token = env
        .secret("CLOUDFLARE_API_TOKEN")
        .ok()
        .map(|v| v.to_string());
    let account = env.var("CLOUDFLARE_ACCOUNT_ID").ok().map(|v| v.to_string());
    let (Some(token), Some(account)) = (token, account) else {
        return (
            RunRecord {
                job: def.name.clone(),
                started_at_ms,
                ended_at_ms: now_ms(),
                verdict: Verdict::Failed,
                changed: false,
                summary: "CLOUDFLARE_API_TOKEN or CLOUDFLARE_ACCOUNT_ID not configured".to_string(),
            },
            None,
        );
    };

    let mut snap = CloudflareSnapshot::default();

    // 1. Pages projects (10 per page).
    let mut pages_total = 0u64;
    let mut pages_ok = true;
    for page in 1..=25u32 {
        let url = format!("{CF_API}/accounts/{account}/pages/projects?per_page=10&page={page}");
        match cf_get(&token, &url)
            .await
            .and_then(|b| free_tiers::parse_pages_projects_page(&b))
        {
            Ok(n) => {
                pages_total += n as u64;
                if n < 10 {
                    break;
                }
            }
            Err(_) => {
                pages_ok = false;
                break;
            }
        }
    }
    if pages_ok {
        snap.pages_projects = Some(pages_total);
    }

    // 2. Workers and their Cron Triggers.
    let workers_url = format!("{CF_API}/accounts/{account}/workers/scripts");
    if let Ok(names) = cf_get(&token, &workers_url)
        .await
        .and_then(|b| free_tiers::parse_workers_list(&b))
    {
        snap.workers = Some(names.len() as u64);
        let mut crons = 0u64;
        let mut crons_ok = true;
        for name in &names {
            let sched_url = format!("{CF_API}/accounts/{account}/workers/scripts/{name}/schedules");
            match cf_get(&token, &sched_url)
                .await
                .and_then(|b| free_tiers::parse_worker_schedules(&b))
            {
                Ok(c) => crons += c,
                Err(_) => {
                    crons_ok = false;
                    break;
                }
            }
        }
        if crons_ok {
            snap.cron_triggers = Some(crons);
        }
    }

    // 3. D1 databases + total storage.
    let d1_url = format!("{CF_API}/accounts/{account}/d1/database?per_page=100");
    if let Ok((count, bytes)) = cf_get(&token, &d1_url)
        .await
        .and_then(|b| free_tiers::parse_d1_databases(&b))
    {
        snap.d1_databases = Some(count);
        snap.d1_storage_bytes = Some(bytes);
    }

    // 4. R2 buckets.
    let r2_url = format!("{CF_API}/accounts/{account}/r2/buckets");
    if let Ok(count) = cf_get(&token, &r2_url)
        .await
        .and_then(|b| free_tiers::parse_r2_buckets(&b))
    {
        snap.r2_buckets = Some(count);
    }

    // 5. Busiest day of last 7 via GraphQL analytics.
    let since = ymd_days_ago(started_at_ms, 7);
    let gql_payload = free_tiers::busiest_day_graphql_payload(&account, &since);
    if let Ok((reqs, reads, writes)) =
        post_json(&format!("{CF_API}/graphql"), Some(&token), gql_payload)
            .await
            .and_then(|b| free_tiers::parse_busiest_day_graphql(&b))
    {
        snap.busiest_workers_requests = Some(reqs);
        snap.busiest_d1_rows_read = Some(reads);
        snap.busiest_d1_rows_written = Some(writes);
    }

    let limits = Limits::embedded();
    let ended = now_ms();
    let report = free_tiers::evaluate_usage(&limits, &snap, iso_utc_from_ms(ended));
    let verdict = if report.red > 0 {
        Verdict::Failed
    } else {
        Verdict::Ok
    };
    let summary = report.summary();
    let payload = serde_json::to_string(&report).ok();
    (
        RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: ended,
            verdict,
            changed: false,
            summary,
        },
        payload,
    )
}

async fn bearer_get(token: &str, url: &str) -> std::result::Result<String, String> {
    let h = Headers::new();
    h.set("Authorization", &format!("Bearer {token}"))
        .map_err(|e| e.to_string())?;
    h.set("Accept", "application/json")
        .map_err(|e| e.to_string())?;
    h.set("User-Agent", "jimhillr-operate-jobs")
        .map_err(|e| e.to_string())?;
    let mut init = RequestInit::new();
    init.with_method(Method::Get).with_headers(h);
    let req = Request::new_with_init(url, &init).map_err(|e| e.to_string())?;
    let mut resp = Fetch::Request(req)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status_code();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        return Err(format!("GET {url}: HTTP {status}"));
    }
    Ok(text)
}

async fn run_billing_check(
    env: &Env,
    def: &JobDef,
    started_at_ms: i64,
) -> (RunRecord, Option<String>) {
    let mut items = Vec::new();
    let iso_now = iso_utc_from_ms(started_at_ms);
    let year_str = iso_now.get(..4).unwrap_or("2026");
    let month_str = iso_now.get(5..7).unwrap_or("01");
    let year: u32 = year_str.parse().unwrap_or(2026);
    let month: u32 = month_str.parse().unwrap_or(1);

    // 1. Cloudflare billing
    let cf_budget = VendorBudget::parse(billing::CLOUDFLARE_BUDGET_TOML, "Cloudflare");
    let cf_token = env
        .secret("CLOUDFLARE_BILLING_READ_TOKEN")
        .ok()
        .map(|v| v.to_string());
    let cf_acct = env.var("CLOUDFLARE_ACCOUNT_ID").ok().map(|v| v.to_string());
    match (cf_token, cf_acct) {
        (Some(tok), Some(acct)) => {
            let base = format!("{CF_API}/accounts/{acct}");
            let pm = bearer_get(&tok, &format!("{base}/payment-methods")).await;
            let subs = bearer_get(&tok, &format!("{base}/subscriptions")).await;
            let hist = if cf_budget.is_billed() {
                Some(bearer_get(&tok, &format!("{base}/billing/history?per_page=100")).await)
            } else {
                None
            };
            let prefix = if cf_budget.period == "year" {
                year_str.to_string()
            } else {
                format!("{year_str}-{month_str}")
            };
            items.extend(billing::evaluate_cloudflare(
                &cf_budget,
                pm.as_deref().map_err(String::as_str),
                subs.as_deref().map_err(String::as_str),
                hist.as_ref().map(|r| r.as_deref().map_err(String::as_str)),
                &prefix,
            ));
        }
        _ => items.push(billing::skipped_item(
            &cf_budget,
            "CLOUDFLARE_BILLING_READ_TOKEN or CLOUDFLARE_ACCOUNT_ID not configured",
        )),
    }

    // 2. GitHub billing
    let gh_budget = VendorBudget::parse(billing::GITHUB_BUDGET_TOML, "GitHub");
    let gh_token = env
        .secret("GITHUB_BILLING_READ_TOKEN")
        .ok()
        .map(|v| v.to_string());
    let gh_user = env.var("GITHUB_BILLING_USER").ok().map(|v| v.to_string());
    match (gh_token, gh_user) {
        (Some(tok), Some(user)) => {
            let url =
                format!("{GH_API}/users/{user}/settings/billing/usage?year={year}&month={month}");
            let res = bearer_get(&tok, &url).await;
            items.push(billing::evaluate_github(
                &gh_budget,
                res.as_deref().map_err(String::as_str),
                year,
                month,
            ));
        }
        _ => items.push(billing::skipped_item(
            &gh_budget,
            "GITHUB_BILLING_READ_TOKEN or GITHUB_BILLING_USER not configured",
        )),
    }

    // 3. PostHog billing
    let ph_budget = VendorBudget::parse(billing::POSTHOG_BUDGET_TOML, "PostHog");
    let ph_key = env
        .secret("POSTHOG_BILLING_READ_KEY")
        .ok()
        .map(|v| v.to_string());
    let ph_host = env
        .var("POSTHOG_API_HOST")
        .ok()
        .map(|v| v.to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_POSTHOG_HOST.to_string());
    match ph_key {
        Some(key) => {
            let url = format!("{}/api/billing/", ph_host.trim_end_matches('/'));
            let res = bearer_get(&key, &url).await;
            items.push(billing::evaluate_posthog(
                &ph_budget,
                res.as_deref().map_err(String::as_str),
            ));
        }
        None => items.push(billing::skipped_item(
            &ph_budget,
            "POSTHOG_BILLING_READ_KEY not configured",
        )),
    }

    let ended = now_ms();
    let report = BillingReport::from_items(iso_utc_from_ms(ended), items);
    let verdict = if report.red > 0 {
        Verdict::Failed
    } else {
        Verdict::Ok
    };
    let summary = report.summary();
    let payload = serde_json::to_string(&report).ok();
    (
        RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: ended,
            verdict,
            changed: false,
            summary,
        },
        payload,
    )
}

async fn run_public_surfaces(
    env: &Env,
    def: &JobDef,
    started_at_ms: i64,
) -> (RunRecord, Option<String>) {
    let token = env
        .secret("CLOUDFLARE_API_TOKEN")
        .ok()
        .map(|v| v.to_string());
    let account = env.var("CLOUDFLARE_ACCOUNT_ID").ok().map(|v| v.to_string());
    let (Some(token), Some(account)) = (token, account) else {
        return (
            RunRecord {
                job: def.name.clone(),
                started_at_ms,
                ended_at_ms: now_ms(),
                verdict: Verdict::Failed,
                changed: false,
                summary: "CLOUDFLARE_API_TOKEN or CLOUDFLARE_ACCOUNT_ID not configured".to_string(),
            },
            None,
        );
    };

    let mut live = LiveAccount::default();
    if let Ok(sub) = cf_get(
        &token,
        &format!("{CF_API}/accounts/{account}/workers/subdomain"),
    )
    .await
    .and_then(|b| public_surfaces::parse_workers_subdomain(&b))
    {
        live.subdomain = sub;
    }

    if let Ok(names) = cf_get(
        &token,
        &format!("{CF_API}/accounts/{account}/workers/scripts"),
    )
    .await
    .and_then(|b| free_tiers::parse_workers_list(&b))
    {
        for name in &names {
            let url = format!("{CF_API}/accounts/{account}/workers/scripts/{name}/subdomain");
            if let Ok(w) = cf_get(&token, &url)
                .await
                .and_then(|b| public_surfaces::parse_worker_subdomain(name, &b))
            {
                live.workers.push(w);
            }
        }
    }

    for page in 1..=25u32 {
        let url = format!("{CF_API}/accounts/{account}/pages/projects?per_page=10&page={page}");
        match cf_get(&token, &url)
            .await
            .and_then(|b| public_surfaces::parse_pages_projects_page(&b))
        {
            Ok(batch) => {
                let count = batch.len();
                live.pages.extend(batch);
                if count < 10 {
                    break;
                }
            }
            Err(_) => break,
        }
    }

    if let Ok(apps) = cf_get(&token, &format!("{CF_API}/accounts/{account}/access/apps"))
        .await
        .and_then(|b| public_surfaces::parse_access_apps(&b))
    {
        live.access = Some(apps);
    }

    let ended = now_ms();
    let report = public_surfaces::evaluate_live_account(live, iso_utc_from_ms(ended));
    let verdict = if report.errors > 0 {
        Verdict::Failed
    } else {
        Verdict::Ok
    };
    let summary = report.summary();
    let payload = serde_json::to_string(&report).ok();
    (
        RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: ended,
            verdict,
            changed: false,
            summary,
        },
        payload,
    )
}

async fn cf_delete(token: &str, url: &str) -> std::result::Result<(), String> {
    let h = Headers::new();
    h.set("Authorization", &format!("Bearer {token}"))
        .map_err(|e| e.to_string())?;
    let mut init = RequestInit::new();
    init.with_method(Method::Delete).with_headers(h);
    let req = Request::new_with_init(url, &init).map_err(|e| e.to_string())?;
    let resp = Fetch::Request(req)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status_code();
    if !(200..300).contains(&status) {
        return Err(format!("DELETE {url}: HTTP {status}"));
    }
    Ok(())
}

async fn run_retire_resources(
    env: &Env,
    def: &JobDef,
    started_at_ms: i64,
) -> (RunRecord, Option<String>) {
    let token = env
        .secret("CLOUDFLARE_API_TOKEN")
        .ok()
        .map(|v| v.to_string());
    let account = env.var("CLOUDFLARE_ACCOUNT_ID").ok().map(|v| v.to_string());
    let (Some(token), Some(account)) = (token, account) else {
        return (
            RunRecord {
                job: def.name.clone(),
                started_at_ms,
                ended_at_ms: now_ms(),
                verdict: Verdict::Failed,
                changed: false,
                summary: "CLOUDFLARE_API_TOKEN or CLOUDFLARE_ACCOUNT_ID not configured".to_string(),
            },
            None,
        );
    };

    let mut projects = Vec::new();
    for page in 1..=25u32 {
        let url = format!("{CF_API}/accounts/{account}/pages/projects?per_page=10&page={page}");
        match cf_get(&token, &url)
            .await
            .and_then(|b| retire::parse_pages_projects_page(&b))
        {
            Ok(batch) => {
                let count = batch.len();
                for (name, canonical) in batch {
                    let mut deployments = Vec::new();
                    for dp in 1..=20u32 {
                        let durl = format!(
                            "{CF_API}/accounts/{account}/pages/projects/{name}/deployments?per_page=25&page={dp}"
                        );
                        match cf_get(&token, &durl)
                            .await
                            .and_then(|b| retire::parse_deployments_page(&b))
                        {
                            Ok(dbatch) => {
                                let dcount = dbatch.len();
                                deployments.extend(dbatch);
                                if dcount < 25 {
                                    break;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    projects.push(PagesProject {
                        name,
                        canonical,
                        deployments,
                    });
                }
                if count < 10 {
                    break;
                }
            }
            Err(_) => break,
        }
    }

    let iso_now = iso_utc_from_ms(started_at_ms);
    let today = iso_now.get(..10).unwrap_or("1970-01-01").to_string();
    let open_branches = BTreeSet::new();
    let (planned, kept, unreadable) =
        retire::plan_pages_deletions(&projects, &open_branches, &today);

    let mut deleted = 0u32;
    let mut failed = 0u32;
    for dep in &planned {
        let url = format!(
            "{CF_API}/accounts/{account}/pages/projects/{}/deployments/{}?force=true",
            dep.project, dep.id
        );
        match cf_delete(&token, &url).await {
            Ok(()) => deleted = deleted.saturating_add(1),
            Err(_) => failed = failed.saturating_add(1),
        }
    }

    let ended = now_ms();
    let report = RetireReport {
        version: 1,
        taken_at: iso_utc_from_ms(ended),
        today,
        planned,
        deleted,
        failed,
        kept,
        unreadable,
    };
    let verdict = if failed > 0 {
        Verdict::Failed
    } else if deleted > 0 {
        Verdict::Changed
    } else {
        Verdict::Ok
    };
    let summary = report.summary();
    let payload = serde_json::to_string(&report).ok();
    (
        RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: ended,
            verdict,
            changed: deleted > 0,
            summary,
        },
        payload,
    )
}

async fn run_dependency_audit(def: &JobDef, started_at_ms: i64) -> (RunRecord, Option<String>) {
    let packages = osv::embedded_packages();
    let mut advisories = Vec::new();
    let mut errors = Vec::new();

    for chunk in packages.chunks(osv::OSV_BATCH_SIZE) {
        let body = osv::build_querybatch(chunk);
        match post_json(osv::OSV_QUERYBATCH_URL, None, body)
            .await
            .and_then(|resp| osv::parse_querybatch_response(chunk, &resp))
        {
            Ok(found) => advisories.extend(found),
            Err(e) => errors.push(e),
        }
    }

    let ended = now_ms();
    let report = DependencyAuditReport {
        version: 1,
        taken_at: iso_utc_from_ms(ended),
        packages_checked: packages.len(),
        advisories,
        errors,
    };
    let verdict = if !report.errors.is_empty() {
        Verdict::Failed
    } else if !report.advisories.is_empty() {
        Verdict::Changed
    } else {
        Verdict::Ok
    };
    let changed = !report.advisories.is_empty();
    let summary = report.summary();
    let payload = serde_json::to_string(&report).ok();
    (
        RunRecord {
            job: def.name.clone(),
            started_at_ms,
            ended_at_ms: ended,
            verdict,
            changed,
            summary,
        },
        payload,
    )
}

async fn execute_job(env: &Env, def: &JobDef, started_at_ms: i64) -> (RunRecord, Option<String>) {
    if is_dry_run(env) {
        return (runner::dry_run(def, started_at_ms, now_ms()), None);
    }
    match runner::CommandKind::parse(&def.command) {
        Some(runner::CommandKind::HealthPing) => (
            RunRecord {
                job: def.name.clone(),
                started_at_ms,
                ended_at_ms: now_ms(),
                verdict: Verdict::Ok,
                changed: false,
                summary: "health-ping ok".to_string(),
            },
            None,
        ),
        Some(runner::CommandKind::FreeTierUsage) => {
            run_free_tier_usage(env, def, started_at_ms).await
        }
        Some(runner::CommandKind::BillingCheck) => run_billing_check(env, def, started_at_ms).await,
        Some(runner::CommandKind::PublicSurfaces) => {
            run_public_surfaces(env, def, started_at_ms).await
        }
        Some(runner::CommandKind::RetireResources) => {
            run_retire_resources(env, def, started_at_ms).await
        }
        Some(runner::CommandKind::DependencyAudit) => {
            run_dependency_audit(def, started_at_ms).await
        }
        None => (
            RunRecord {
                job: def.name.clone(),
                started_at_ms,
                ended_at_ms: now_ms(),
                verdict: Verdict::Failed,
                changed: false,
                summary: format!("unknown job command `{}`", def.command),
            },
            None,
        ),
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
        (Method::Get, "/v1/alerts") => call_scheduler(&env, Method::Get, "/alerts", None).await,
        (Method::Get, p) if p.starts_with("/v1/records/") => {
            let job = p.trim_start_matches("/v1/records/");
            call_scheduler(&env, Method::Get, &format!("/record/{job}"), None).await
        }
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
