//! `GET /runs`, `/runs/<id>`, `/runs/<id>/log` and `/runs/<id>/plan`,
//! agent-authorized routes
//! (the `fetch` handler in `glue`): read-only CI runs on `main`, with each
//! failed job's failed steps and the tail of its log (pane decision 0003,
//! rules in `crate::runs`). Reads go through the relay's GitHub App token,
//! which never leaves the Worker, and stop the forge on a rate limit like
//! every relayed call. Built only for wasm.

use serde_json::{Value, json};
#[expect(
    clippy::disallowed_types,
    reason = "reads job logs from the forge; the call site has its own expect"
)]
use worker::Fetch;
use worker::{Env, Headers, Method, Request, RequestInit, RequestRedirect, Response, Result};

use crate::changes::Call;
use crate::glue::{forge_token, json_err};
use crate::glue_relay::send;
use crate::plan_lines;
use crate::routing::Forge;
use crate::runs::{self, Op};

const UA: &str = "jimhillr-secrets";

fn get(path: String) -> Call {
    Call {
        method: "GET",
        path,
        body: None,
    }
}

/// The caller is already authorized.
pub async fn handle(req: Request, env: &Env) -> Result<Response> {
    let method = req.method().to_string();
    let url = req.url()?;
    let op = match runs::parse(&method, url.path(), url.query()) {
        Ok(op) => op,
        Err(e) => return json_err(400, &e),
    };
    let token = match forge_token(env, Forge::GitHub).await {
        Ok(t) => t,
        Err(e) => return json_err(502, &e),
    };
    let answer = match op {
        Op::List {
            branch,
            workflow,
            limit,
            failed_only,
        } => send(
            env,
            Forge::GitHub,
            &token,
            &get(runs::list_path(
                &branch,
                workflow.as_deref(),
                limit,
                failed_only,
            )),
        )
        .await
        .map(|v| json!({ "branch": branch, "runs": runs::read_runs(&v, &branch) })),
        Op::Run(id) => run_and_jobs(env, &token, id)
            .await
            .map(|(run, jobs)| json!({ "run": run, "jobs": jobs })),
        Op::Log { run, lines } => log_tails(env, &token, run, lines).await,
        Op::Plan(run) => plan_summaries(env, &token, run).await,
    };
    match answer {
        Ok(v) => Response::from_json(&v),
        Err(e) => json_err(502, &e),
    }
}

async fn run_and_jobs(
    env: &Env,
    token: &str,
    id: u64,
) -> std::result::Result<(runs::Run, Vec<runs::Job>), String> {
    let run = send(env, Forge::GitHub, token, &get(runs::run_path(id))).await?;
    let Some(run) = runs::read_run(&run) else {
        return Err(format!("run {id} is not on main or a claude/* branch"));
    };
    let jobs = send(env, Forge::GitHub, token, &get(runs::jobs_path(id))).await?;
    Ok((run, runs::read_jobs(&jobs)))
}

async fn log_tails(
    env: &Env,
    token: &str,
    id: u64,
    lines: u32,
) -> std::result::Result<Value, String> {
    let (run, jobs) = run_and_jobs(env, token, id).await?;
    let mut logs = Vec::new();
    for job in runs::log_jobs(&jobs) {
        let tail = match job_log(token, job.id).await {
            Ok(text) => json!({ "lines": runs::tail(&text, lines) }),
            Err(e) => json!({ "error": e }),
        };
        logs.push(json!({
            "job": job.name,
            "url": job.url,
            "failed_steps": job.failed_steps,
            "tail": tail,
        }));
    }
    Ok(json!({ "run": run, "failed_jobs": logs }))
}

/// Each plan job's summary lines. The rest of the log holds values, so an
/// unreadable log is an error here and never a quote from it.
async fn plan_summaries(env: &Env, token: &str, id: u64) -> std::result::Result<Value, String> {
    let (run, jobs) = run_and_jobs(env, token, id).await?;
    let mut plans = Vec::new();
    for job in plan_lines::plan_jobs(&jobs) {
        let summary = match job_log(token, job.id).await {
            Ok(text) => json!(plan_lines::read(&text)),
            Err(e) => json!({ "error": e }),
        };
        plans.push(json!({
            "stack": plan_lines::stack(&job.name),
            "url": job.url,
            "conclusion": job.conclusion,
            "summary": summary,
        }));
    }
    Ok(json!({ "run": run, "plans": plans }))
}

/// One job's whole log. GitHub answers the API call with a redirect to a
/// short-lived download URL, which is fetched without the token.
#[expect(
    clippy::disallowed_methods,
    reason = "read only: one job log from the forge API and its signed download URL"
)]
async fn job_log(token: &str, job: u64) -> std::result::Result<String, String> {
    let run = async {
        let h = Headers::new();
        h.set("Authorization", &format!("Bearer {token}"))?;
        h.set("Accept", "application/vnd.github+json")?;
        h.set("X-GitHub-Api-Version", "2022-11-28")?;
        h.set("User-Agent", UA)?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get)
            .with_headers(h)
            .with_redirect(RequestRedirect::Manual);
        let url = format!("https://api.github.com{}", runs::job_log_path(job));
        let r = Fetch::Request(Request::new_with_init(&url, &init)?)
            .send()
            .await?;
        let status = r.status_code();
        let location = r.headers().get("location")?;
        Ok::<_, worker::Error>((status, location))
    };
    let (status, location) = run.await.map_err(|e| format!("github.com: {e}"))?;
    let Some(location) = location.filter(|_| (300..400).contains(&status)) else {
        return Err(format!("github.com answered {status} for the job log"));
    };
    let read = async {
        let h = Headers::new();
        h.set("User-Agent", UA)?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get).with_headers(h);
        let mut r = Fetch::Request(Request::new_with_init(&location, &init)?)
            .send()
            .await?;
        let status = r.status_code();
        let text = r.text().await.unwrap_or_default();
        Ok::<_, worker::Error>((status, text))
    };
    let (status, text) = read.await.map_err(|e| format!("log download: {e}"))?;
    if !(200..300).contains(&status) {
        return Err(format!("log download answered {status}"));
    }
    Ok(text)
}
