//! Cloudflare Workers `#[event(scheduled)]` glue for `jimhillr-operate-jobs`.
//!
//! No public HTTP surface (`workers_dev = false`), no Durable Object: each
//! native Cloudflare Cron Trigger runs its pure-Rust job module and writes the
//! JSON report to R2 (`ARTIFACTS` bucket -> `reports/<job>.json`). The `fetch`
//! handler is reached only over a service binding and starts one of the jobs
//! in `run::STARTABLE` (pane decision 0006).

use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

use risk_model::{LivePages, Probe, Target};
use worker::{
    AbortController, Context, Delay, Env, Fetch, Headers, Method, Request, RequestInit,
    RequestRedirect, Response, ScheduleContext, ScheduledEvent, console_error, console_log, event,
};

use crate::backup::export::{self, Rows, Source};
use crate::backup::{self, BackupReport, Database, DatabaseResult, Manifest};
use crate::billing::{self, BillingReport, VendorBudget};
use crate::free_tiers::{self, CloudflareSnapshot, Limits, UsageReport};
use crate::osv::{self, DependencyAuditReport};
use crate::public_surfaces::{self, PublicSurfacesReport, Reads};
use crate::retire::{self, Deployment, PagesProject, RetireReport};
use crate::run::{self, Answer, Ask, Stored};

const CF_API: &str = "https://api.cloudflare.com/client/v4";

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
    let iso = iso_utc_from_ms(ms - days * 86_400_000);
    iso.get(..10).unwrap_or("1970-01-01").to_string()
}

async fn cf_get(token: &str, url: &str) -> Result<String, String> {
    bearer_get(token, url).await
}

async fn bearer_get(token: &str, url: &str) -> Result<String, String> {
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

async fn post_json(url: &str, bearer: Option<&str>, body: String) -> Result<String, String> {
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

async fn cf_delete(token: &str, url: &str) -> Result<(), String> {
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

/// A job's own Cloudflare token (its slot in `crate::cloudflare_token_slot`)
/// and the account it reaches: `CLOUDFLARE_ACCOUNT_ID` when the Worker has
/// one, else the one account `GET /accounts` lists for the token.
async fn job_cloudflare(env: &Env, job: &str) -> Result<(String, String), String> {
    let slot = crate::cloudflare_token_slot(job).ok_or("no token slot for this job")?;
    let token = env
        .secret(slot)
        .map(|v| v.to_string())
        .map_err(|_| format!("{slot} unset (Infra Mint writes it)"))?;
    if let Some(account) = env
        .var("CLOUDFLARE_ACCOUNT_ID")
        .ok()
        .map(|v| v.to_string())
        .filter(|v| !v.is_empty())
    {
        return Ok((token, account));
    }
    let body = cf_get(&token, &format!("{CF_API}/accounts?per_page=2")).await?;
    let account = crate::parse_single_account(&body)?;
    Ok((token, account))
}

async fn write_report(env: &Env, job: &str, json_body: String) {
    let Ok(bucket) = env.bucket("ARTIFACTS") else {
        console_error!("operate-jobs [{job}]: ARTIFACTS R2 binding missing");
        return;
    };
    let key = format!("reports/{job}.json");
    if let Err(e) = bucket.put(&key, json_body).execute().await {
        console_error!("operate-jobs [{job}]: failed writing R2 {key}: {e}");
    }
}

async fn run_dependency_audit(env: &Env) {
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
    let report = DependencyAuditReport {
        version: 1,
        taken_at: iso_utc_from_ms(now_ms()),
        packages_checked: packages.len(),
        advisories,
        errors,
    };
    console_log!("{}", report.summary());
    if let Ok(json) = serde_json::to_string(&report) {
        write_report(env, "dependency-audit", json).await;
    }
}

/// The account's Pages projects, counted page by page.
async fn count_pages_projects(token: &str, base: &str) -> Result<u64, String> {
    let mut total = 0u64;
    for page in 1..=25u32 {
        let url = format!("{base}/pages/projects?per_page=10&page={page}");
        let n = free_tiers::parse_pages_projects_page(&cf_get(token, &url).await?)?;
        total += n as u64;
        if n < 10 {
            break;
        }
    }
    Ok(total)
}

/// Cron Triggers over every Worker in `names`.
async fn count_cron_triggers(token: &str, base: &str, names: &[String]) -> Result<u64, String> {
    let mut crons = 0u64;
    for name in names {
        let url = format!("{base}/workers/scripts/{name}/schedules");
        crons += free_tiers::parse_worker_schedules(&cf_get(token, &url).await?)?;
    }
    Ok(crons)
}

/// Every count the usage report rates. A read that fails leaves its value
/// out and its reason in `errors`; the others still run.
async fn read_usage(token: &str, account: &str) -> CloudflareSnapshot {
    let base = format!("{CF_API}/accounts/{account}");
    let mut snap = CloudflareSnapshot::default();
    let pages = count_pages_projects(token, &base).await;
    snap.pages_projects = snap.keep("Pages projects", pages);
    let workers = cf_get(token, &format!("{base}/workers/scripts"))
        .await
        .and_then(|b| free_tiers::parse_workers_list(&b));
    if let Some(names) = snap.keep("Workers", workers) {
        snap.workers = Some(names.len() as u64);
        let crons = count_cron_triggers(token, &base, &names).await;
        snap.cron_triggers = snap.keep("Cron Triggers", crons);
    }
    let d1 = cf_get(token, &format!("{base}/d1/database?per_page=100"))
        .await
        .and_then(|b| free_tiers::parse_d1_databases(&b));
    if let Some((count, bytes)) = snap.keep("D1 databases", d1) {
        snap.d1_databases = Some(count);
        snap.d1_storage_bytes = Some(bytes);
    }
    let r2 = cf_get(token, &format!("{base}/r2/buckets"))
        .await
        .and_then(|b| free_tiers::parse_r2_buckets(&b));
    snap.r2_buckets = snap.keep("R2 buckets", r2);
    let since = ymd_days_ago(now_ms(), 7);
    let gql = free_tiers::busiest_day_graphql_payload(account, &since);
    let busiest = post_json(&format!("{CF_API}/graphql"), Some(token), gql)
        .await
        .and_then(|b| free_tiers::parse_busiest_day_graphql(&b));
    if let Some((reqs, reads, writes)) = snap.keep("analytics", busiest) {
        snap.busiest_workers_requests = Some(reqs);
        snap.busiest_d1_rows_read = Some(reads);
        snap.busiest_d1_rows_written = Some(writes);
    }
    for e in &mut snap.errors {
        *e = crate::hide_account(e, account);
    }
    snap
}

async fn run_free_tier_usage(env: &Env) {
    let taken_at = iso_utc_from_ms(now_ms());
    let report = match job_cloudflare(env, "free-tier-usage").await {
        Ok((token, account)) => {
            let snap = read_usage(&token, &account).await;
            free_tiers::evaluate_usage(&Limits::embedded(), &snap, taken_at)
        }
        Err(e) => UsageReport::failed(taken_at, e),
    };
    for e in &report.errors {
        console_error!("free-tier-usage: {e}");
    }
    console_log!("{}", report.summary());
    if let Ok(json) = serde_json::to_string(&report) {
        write_report(env, "free-tier-usage", json).await;
    }
}

async fn run_billing_check(env: &Env) {
    let mut items = Vec::new();
    let iso_now = iso_utc_from_ms(now_ms());
    let year_str = iso_now.get(..4).unwrap_or("2026");
    let month_str = iso_now.get(5..7).unwrap_or("01");

    let cf_budget = VendorBudget::parse(billing::CLOUDFLARE_BUDGET_TOML, "Cloudflare");
    match job_cloudflare(env, "billing-check").await {
        Ok((tok, acct)) => {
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
            let mut rows = billing::evaluate_cloudflare(
                &cf_budget,
                pm.as_deref().map_err(String::as_str),
                subs.as_deref().map_err(String::as_str),
                hist.as_ref().map(|r| r.as_deref().map_err(String::as_str)),
                &prefix,
            );
            for row in &mut rows {
                row.detail = crate::hide_account(&row.detail, &acct);
            }
            items.extend(rows);
        }
        Err(e) => items.push(billing::skipped_item(&cf_budget, &e)),
    }

    let report = BillingReport::from_items(iso_utc_from_ms(now_ms()), items);
    console_log!("{}", report.summary());
    if let Ok(json) = serde_json::to_string(&report) {
        write_report(env, "billing-check", json).await;
    }
}

/// Every Worker's `workers.dev` and preview URL settings.
async fn live_workers(token: &str, base: &str, reads: &mut Reads) {
    let names = cf_get(token, &format!("{base}/workers/scripts"))
        .await
        .and_then(|b| free_tiers::parse_workers_list(&b));
    for name in reads.keep("Workers", names).unwrap_or_default() {
        let url = format!("{base}/workers/scripts/{name}/subdomain");
        let worker = cf_get(token, &url)
            .await
            .and_then(|b| public_surfaces::parse_worker_subdomain(&name, &b));
        let worker = reads.keep(&format!("Worker {name}"), worker);
        reads.live.workers.extend(worker);
    }
}

/// Every Pages project and its domains.
async fn live_pages(token: &str, base: &str) -> Result<Vec<LivePages>, String> {
    let mut projects = Vec::new();
    for page in 1..=25u32 {
        let url = format!("{base}/pages/projects?per_page=10&page={page}");
        let batch = public_surfaces::parse_pages_projects_page(&cf_get(token, &url).await?)?;
        let last = batch.len() < 10;
        projects.extend(batch);
        if last {
            break;
        }
    }
    Ok(projects)
}

/// What is live on the account. A read that fails leaves its part out and
/// its reason in `errors`; the others still run.
async fn read_surfaces(token: &str, account: &str) -> Reads {
    let base = format!("{CF_API}/accounts/{account}");
    let mut reads = Reads::default();
    let subdomain = cf_get(token, &format!("{base}/workers/subdomain"))
        .await
        .and_then(|b| public_surfaces::parse_workers_subdomain(&b));
    reads.live.subdomain = reads.keep("workers.dev subdomain", subdomain).flatten();
    live_workers(token, &base, &mut reads).await;
    let pages = live_pages(token, &base).await;
    reads.live.pages = reads.keep("Pages projects", pages).unwrap_or_default();
    let access = cf_get(token, &format!("{base}/access/apps"))
        .await
        .and_then(|b| public_surfaces::parse_access_apps(&b));
    reads.live.access = reads.keep("Access applications", access);
    let names: Vec<String> = reads.live.pages.iter().map(|p| p.name.clone()).collect();
    for name in names {
        let url = format!("{base}/pages/projects/{name}/deployments?env=preview&per_page=1");
        let preview = cf_get(token, &url)
            .await
            .and_then(|b| public_surfaces::parse_newest_preview(&b));
        if let Some(Some(preview)) = reads.keep(&format!("{name} previews"), preview) {
            reads.previews.insert(name, preview);
        }
    }
    for e in &mut reads.errors {
        *e = crate::hide_account(e, account);
    }
    reads
}

/// How long an address has to answer, and how many times it is asked.
const ANSWER_WITHIN: Duration = Duration::from_secs(10);
const ASKS: u32 = 2;

/// What one address answers to somebody who isn't signed in. No credential
/// goes with it, and a redirect is an answer, not followed.
async fn ask(target: &Target) -> worker::Result<Probe> {
    let headers = Headers::new();
    headers.set("User-Agent", "jimhillr-threat-live")?;
    headers.set("x-jimhillr-synthetic", "1")?;
    let mut init = RequestInit::new();
    init.with_method(Method::Get)
        .with_headers(headers)
        .with_redirect(RequestRedirect::Manual);
    let request = Request::new_with_init(&target.url, &init)?;
    let abort = AbortController::default();
    let signal = abort.signal();
    let answer = async {
        let mut response = Fetch::Request(request).send_with_signal(&signal).await?;
        // Always read: an answer left unread holds one of the few connections.
        let body = response.bytes().await?;
        let body = target
            .security_txt
            .then(|| String::from_utf8_lossy(&body).into_owned());
        Ok(public_surfaces::probe(
            target.url.clone(),
            response.status_code(),
            response.headers().entries(),
            body.as_deref(),
        ))
    };
    let mut answer = pin!(answer);
    let mut late = pin!(Delay::from(ANSWER_WITHIN));
    let answered = poll_fn(|cx| {
        if let Poll::Ready(answered) = answer.as_mut().poll(cx) {
            return Poll::Ready(Some(answered));
        }
        late.as_mut().poll(cx).map(|()| None)
    })
    .await;
    // A late one lets go of its connection too.
    answered.unwrap_or_else(|| {
        abort.abort();
        Err("no answer in time".into())
    })
}

/// Asks each address once, and one that doesn't answer once more. Status 0
/// says it never did.
async fn ask_all(targets: &[Target]) -> Vec<Probe> {
    let mut probes = Vec::new();
    for target in targets {
        let mut answered = None;
        for _ in 0..ASKS {
            match ask(target).await {
                Ok(probe) => {
                    answered = Some(probe);
                    break;
                }
                Err(e) => console_log!("public-surfaces: {}: {e}", target.url),
            }
        }
        probes.push(answered.unwrap_or_else(|| {
            public_surfaces::probe(target.url.clone(), 0, std::iter::empty(), None)
        }));
    }
    probes
}

async fn run_public_surfaces(env: &Env) {
    let taken_at = iso_utc_from_ms(now_ms());
    let report = match job_cloudflare(env, "public-surfaces").await {
        Ok((token, account)) => {
            let mut reads = read_surfaces(&token, &account).await;
            reads.probes = ask_all(&reads.live_check().targets()).await;
            PublicSurfacesReport::new(taken_at, reads)
        }
        Err(e) => PublicSurfacesReport::failed(taken_at, e),
    };
    for e in &report.errors {
        console_error!("public-surfaces: {e}");
    }
    console_log!("{}", report.summary());
    if let Ok(json) = serde_json::to_string(&report) {
        write_report(env, "public-surfaces", json).await;
    }
}

/// Every deployment of one Pages project.
async fn pages_deployments(token: &str, project_url: &str) -> Result<Vec<Deployment>, String> {
    let mut found = Vec::new();
    for page in 1..=retire::DEPLOYMENT_PAGES {
        let url = format!("{project_url}/deployments?per_page=25&page={page}");
        let batch = cf_get(token, &url)
            .await
            .and_then(|b| retire::parse_deployments_page(&b))?;
        let last = batch.len() < 25;
        found.extend(batch);
        if last {
            return Ok(found);
        }
    }
    Err(format!("more than {} deployments", found.len()))
}

/// Every Pages project's name and current deployment.
async fn pages_projects(token: &str, projects_url: &str) -> Result<Vec<(String, String)>, String> {
    let mut found = Vec::new();
    for page in 1..=25u32 {
        // Cloudflare lists at most 10 a page; more is a 400.
        let url = format!("{projects_url}?per_page=10&page={page}");
        let batch = cf_get(token, &url)
            .await
            .and_then(|b| retire::parse_pages_projects_page(&b))?;
        let last = batch.len() < 10;
        found.extend(batch);
        if last {
            return Ok(found);
        }
    }
    Err(format!("more than {} Pages projects", found.len()))
}

/// Reads every project, then deletes what the rules say. A project that
/// can't be read whole is left alone, and the report says so.
async fn retire_deployments(
    token: &str,
    projects_url: &str,
    taken_at: String,
) -> Result<RetireReport, String> {
    let mut projects = Vec::new();
    let mut errors = Vec::new();
    for (name, canonical) in pages_projects(token, projects_url).await? {
        match pages_deployments(token, &format!("{projects_url}/{name}")).await {
            Ok(deployments) => projects.push(PagesProject {
                name,
                canonical,
                deployments,
            }),
            Err(e) => errors.push(format!("{name}: not read: {}", retire::cause(&e))),
        }
    }
    let today = taken_at.get(..10).unwrap_or_default();
    let plan = retire::plan(&projects, today);
    errors.extend(plan.errors);
    let mut deleted = Vec::new();
    for old in plan.delete {
        // force=true also removes a closed branch's alias address.
        let url = format!(
            "{projects_url}/{}/deployments/{}?force=true",
            old.project, old.id
        );
        match cf_delete(token, &url).await {
            Ok(()) => deleted.push(old),
            Err(e) => errors.push(format!(
                "{}: deployment {} not deleted: {}",
                old.project,
                old.id,
                retire::cause(&e)
            )),
        }
    }
    Ok(RetireReport {
        version: 2,
        taken_at,
        projects: projects.len(),
        deleted,
        kept: plan.kept,
        errors,
    })
}

async fn run_retire_resources(env: &Env) {
    let taken_at = iso_utc_from_ms(now_ms());
    let report = match job_cloudflare(env, "retire-resources").await {
        Ok((token, account)) => {
            let url = format!("{CF_API}/accounts/{account}/pages/projects");
            let mut report = retire_deployments(&token, &url, taken_at.clone())
                .await
                .unwrap_or_else(|e| RetireReport::failed(taken_at, e));
            for e in &mut report.errors {
                *e = crate::hide_account(e, &account);
            }
            report
        }
        Err(e) => RetireReport::failed(taken_at, e),
    };
    for e in &report.errors {
        console_error!("retire-resources: {e}");
    }
    console_log!("{}", report.summary());
    if let Ok(json) = serde_json::to_string(&report) {
        write_report(env, "retire-resources", json).await;
    }
}

/// One live D1 database, read over Cloudflare's API with a token that holds
/// D1 Read and nothing that writes.
struct LiveDatabase<'a> {
    token: &'a str,
    url: String,
}

impl Source for LiveDatabase<'_> {
    async fn read(&self, statements: &[String]) -> Result<Vec<Rows>, String> {
        let body = export::raw_body(statements);
        let answer = post_json(&self.url, Some(self.token), body).await?;
        export::parse_raw(&answer, statements.len())
    }
}

/// Writes one object to the backup bucket. R2 checks the bytes it stored
/// against the SHA-256 and refuses the write when they differ.
async fn keep(env: &Env, key: &str, bytes: Vec<u8>, sha256: [u8; 32]) -> Result<(), String> {
    let bucket = env.bucket("BACKUPS").map_err(|e| e.to_string())?;
    bucket
        .put(key, bytes)
        .sha256(sha256.to_vec())
        .execute()
        .await
        .map_err(|e| format!("writing {key}: {e}"))?;
    Ok(())
}

async fn backup_one(
    env: &Env,
    (token, account): (&str, &str),
    database: &Database,
) -> Result<DatabaseResult, String> {
    let now = now_ms();
    let taken_at = iso_utc_from_ms(now);
    let source = LiveDatabase {
        token,
        url: format!(
            "{CF_API}/accounts/{account}/d1/database/{}/raw",
            database.uuid
        ),
    };
    let title = format!("{} at {taken_at}", database.name);
    let export = export::export(&source, &title).await?;
    let manifest = Manifest::new(&database.name, &taken_at, &export);
    let record = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    let record_sha256 = export::digest(&record);
    let mut keys = Vec::new();
    for stem in backup::object_stems(&database.name, &taken_at, backup::is_sunday(now)) {
        let key = format!("{stem}.sql.gz");
        keep(env, &key, export.gzip.clone(), export.sha256).await?;
        keep(env, &format!("{stem}.json"), record.clone(), record_sha256).await?;
        keys.push(key);
    }
    Ok(DatabaseResult::done(&manifest, keys))
}

async fn run_database_backup(env: &Env) {
    let taken_at = iso_utc_from_ms(now_ms());
    let report = match job_cloudflare(env, backup::JOB).await {
        Ok((token, account)) => back_up_all(env, &token, &account, taken_at).await,
        Err(e) => BackupReport::failed(taken_at, e),
    };
    if !report.error.is_empty() {
        console_error!("database-backup: {}", report.error);
    }
    for d in report.databases.iter().filter(|d| !d.error.is_empty()) {
        console_error!("database-backup: {}: {}", d.database, d.error);
    }
    console_log!("{}", report.summary());
    if let Ok(json) = serde_json::to_string(&report) {
        write_report(env, backup::JOB, json).await;
    }
}

/// Each database on its own: one that fails is tried once more, then
/// reported, and never stops the others.
async fn back_up_all(env: &Env, token: &str, account: &str, taken_at: String) -> BackupReport {
    let url = format!("{CF_API}/accounts/{account}/d1/database?per_page=100");
    let live = match cf_get(token, &url)
        .await
        .and_then(|b| backup::parse_databases(&b))
    {
        Ok(live) => live,
        Err(e) => return BackupReport::failed(taken_at, crate::hide_account(&e, account)),
    };
    let (ours, others): (Vec<_>, Vec<_>) = live
        .into_iter()
        .partition(|d| backup::is_production(&d.name));
    let mut results = Vec::new();
    for database in &ours {
        let mut result = backup_one(env, (token, account), database).await;
        if result.is_err() {
            result = backup_one(env, (token, account), database).await;
        }
        results.push(result.unwrap_or_else(|e| {
            DatabaseResult::failed(&database.name, crate::hide_account(&e, account))
        }));
    }
    let others = others.into_iter().map(|d| d.name).collect();
    BackupReport::new(taken_at, results, others)
}

/// Runs a job to its end. `false` when no job has that name.
async fn run_job(env: &Env, job: Option<&str>) -> bool {
    match job {
        Some("dependency-audit") => run_dependency_audit(env).await,
        Some("free-tier-usage") => run_free_tier_usage(env).await,
        Some("billing-check") => run_billing_check(env).await,
        Some("public-surfaces") => run_public_surfaces(env).await,
        Some("retire-resources") => run_retire_resources(env).await,
        Some(backup::JOB) => run_database_backup(env).await,
        _ => return false,
    }
    true
}

/// The public surfaces check's last report and when it was written, in
/// milliseconds; `None` before its first.
async fn last_surfaces(env: &Env) -> worker::Result<Option<(String, u64)>> {
    let bucket = env.bucket("ARTIFACTS")?;
    let found = bucket.get("reports/public-surfaces.json").execute().await?;
    let Some(object) = found else {
        return Ok(None);
    };
    let text = match object.body() {
        Some(body) => body.text().await?,
        None => String::new(),
    };
    Ok(Some((text, object.uploaded().as_millis())))
}

/// Whether the public surfaces check should run today. It should when its
/// last report can't be read.
async fn public_surfaces_due(env: &Env) -> bool {
    let last = last_surfaces(env).await.unwrap_or_default();
    let last = last.as_ref().map(|(text, at_ms)| (text.as_str(), *at_ms));
    public_surfaces::due(last, worker::Date::now().as_millis())
}

#[event(scheduled)]
pub async fn scheduled(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    let job = crate::job_for_cron(&event.cron());
    if job == Some("public-surfaces") && !public_surfaces_due(&env).await {
        console_log!("public-surfaces: not due");
        return;
    }
    if !run_job(&env, job).await {
        console_error!("operate-jobs: unmapped cron `{}`", event.cron());
    }
}

/// The job's report as R2 holds it now, without reading it.
async fn stored_report(env: &Env, job: &str) -> worker::Result<Option<Stored>> {
    let head = env
        .bucket("ARTIFACTS")?
        .head(format!("reports/{job}.json"))
        .await?;
    Ok(head.map(|object| Stored {
        version: object.version(),
        at_ms: object.uploaded().as_millis(),
    }))
}

fn answer(status: u16, answer: &Answer) -> worker::Result<Response> {
    Ok(Response::from_json(answer)?.with_status(status))
}

fn refuse(status: u16, job: &str, error: &str) -> worker::Result<Response> {
    answer(
        status,
        &Answer {
            job: job.to_owned(),
            error: Some(error.to_owned()),
        },
    )
}

/// `POST /run/<job>` from a bound Worker: runs the job as its cron would and
/// answers when its report is written.
#[event(fetch)]
pub async fn fetch(req: Request, env: Env, _ctx: Context) -> worker::Result<Response> {
    let job = match run::ask(req.method().as_ref(), &req.path()) {
        Ask::Run(job) => job,
        Ask::WrongMethod => return refuse(405, "", "use POST"),
        Ask::NotFound => return refuse(404, "", "no job by that name can be started by hand"),
    };
    let before = stored_report(&env, job).await?;
    let now = worker::Date::now().as_millis();
    if let Some(wait) = run::wait_secs(before.as_ref(), now) {
        let why = format!("it ran less than a minute ago; try again in {wait} seconds");
        return refuse(429, job, &why);
    }
    console_log!("operate-jobs [{job}]: started by hand");
    run_job(&env, Some(job)).await;
    let after = stored_report(&env, job).await?;
    let (status, body) = run::finished(job, before.as_ref(), after.as_ref());
    answer(status, &body)
}
