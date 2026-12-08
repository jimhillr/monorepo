//! Cloudflare Workers `fetch` router for `jimhillr-forge-reviewer`.
//!
//! Routes:
//! - `GET /health`
//! - `GET /version.json`
//! - `POST /v1/webhooks/github`
//! - `POST /v1/sweep`

use ci_gate::policy::Policy;
use serde_json::{Value, json};
use worker::{Context, Env, Headers, Method, Request, Response, Result, console_log, event};

use crate::auth;
use crate::github_glue::GitHubClient;
use crate::rules::{Decision, already_approved, evaluate, is_generator};
use crate::webhook::{WebhookTarget, parse_event};

/// Minimum subrequests needed to evaluate and optionally approve one PR.
// One more than the PR reads, for one GraphQL read of its projects' planes from main.
const CALLS_PER_PR: u32 = 10;

fn json_response(status: u16, value: &Value) -> Result<Response> {
    let mut resp = Response::from_json(value)?;
    resp = resp.with_status(status);
    resp.headers_mut().set("Cache-Control", "no-store")?;
    Ok(resp)
}

fn secret_non_empty(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|s| s.to_string())
        .filter(|s| !s.trim().is_empty())
}

fn is_dry_run(env: &Env) -> bool {
    env.var("DRY_RUN")
        .map(|v| v.to_string().trim() != "0")
        .unwrap_or(true)
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let path = req.path();
    match (req.method(), path.as_str()) {
        (Method::Get, "/health") => json_response(200, &json!({"status": "ok"})),
        (Method::Get, "/version.json") => {
            let body = crate::version_json(|n| env.var(n).ok().map(|v| v.to_string()));
            let headers = Headers::new();
            headers.set("Content-Type", "application/json")?;
            headers.set("Cache-Control", "no-store")?;
            Ok(Response::ok(body)?.with_headers(headers))
        }
        (Method::Post, "/v1/webhooks/github") => handle_webhook(req, &env).await,
        (Method::Post, "/v1/sweep") => handle_sweep(req, &env).await,
        _ => json_response(404, &json!({"error": "not found"})),
    }
}

async fn handle_webhook(mut req: Request, env: &Env) -> Result<Response> {
    let Some(app_key) = secret_non_empty(env, "GITHUB_APP_KEY") else {
        return json_response(
            503,
            &json!({"error": "reviewer not configured: GITHUB_APP_KEY secret is missing"}),
        );
    };
    let Some(webhook_secret) = secret_non_empty(env, "GITHUB_WEBHOOK_SECRET") else {
        return json_response(
            503,
            &json!({"error": "reviewer not configured: GITHUB_WEBHOOK_SECRET secret is missing"}),
        );
    };

    let sig = req.headers().get("X-Hub-Signature-256")?;
    let event_name = req.headers().get("X-GitHub-Event")?.unwrap_or_default();
    let raw_body = req.bytes().await?;

    if !auth::verify_github_signature(&webhook_secret, &raw_body, sig.as_deref()) {
        return json_response(401, &json!({"error": "invalid webhook signature"}));
    }

    let payload: Value = match serde_json::from_slice(&raw_body) {
        Ok(v) => v,
        Err(_) => return json_response(400, &json!({"error": "invalid JSON payload"})),
    };

    let target = parse_event(&event_name, &payload);
    match target {
        WebhookTarget::Ping => json_response(200, &json!({"status": "pong"})),
        WebhookTarget::Ignore(reason) => {
            json_response(200, &json!({"status": "ignored", "reason": reason}))
        }
        WebhookTarget::PullRequests(numbers) => {
            evaluate_targets(env, &app_key, Some(numbers), None).await
        }
        WebhookTarget::HeadSha(sha) => evaluate_targets(env, &app_key, None, Some(sha)).await,
    }
}

async fn handle_sweep(req: Request, env: &Env) -> Result<Response> {
    let Some(app_key) = secret_non_empty(env, "GITHUB_APP_KEY") else {
        return json_response(
            503,
            &json!({"error": "reviewer not configured: GITHUB_APP_KEY secret is missing"}),
        );
    };
    let expected = secret_non_empty(env, "SWEEP_SECRET")
        .or_else(|| secret_non_empty(env, "GITHUB_WEBHOOK_SECRET"));
    let Some(expected) = expected else {
        return json_response(
            503,
            &json!({"error": "sweep not configured: SWEEP_SECRET or GITHUB_WEBHOOK_SECRET is missing"}),
        );
    };

    let auth_header = req.headers().get("Authorization")?;
    if !auth::verify_bearer(&expected, auth_header.as_deref()) {
        return json_response(401, &json!({"error": "missing or invalid bearer token"}));
    }

    evaluate_targets(env, &app_key, None, None).await
}

async fn evaluate_targets(
    env: &Env,
    app_key: &str,
    direct_numbers: Option<Vec<u64>>,
    head_sha_filter: Option<String>,
) -> Result<Response> {
    let dry_run = is_dry_run(env);
    let mut client = match GitHubClient::sign_in(env, app_key).await {
        Ok(c) => c,
        Err(e) => {
            console_log!("GitHub App sign-in failed: {e}");
            return json_response(
                502,
                &json!({"error": format!("GitHub sign-in failed: {e}")}),
            );
        }
    };

    let mut policy = match client.fetch_policy_from_main().await {
        Ok(p) => p,
        Err(e) => {
            console_log!("Failed to load standards/reviewers.toml from main: {e}");
            return json_response(502, &json!({"error": format!("policy load failed: {e}")}));
        }
    };

    let pr_numbers: Vec<u64> = match direct_numbers {
        Some(nums) => nums,
        None => match client.list_open_prs().await {
            Ok(open_prs) => open_prs
                .iter()
                .filter(|pr| pr.get("draft").and_then(Value::as_bool) != Some(true))
                .filter(|pr| match &head_sha_filter {
                    Some(sha) => pr.pointer("/head/sha").and_then(Value::as_str) == Some(sha),
                    None => true,
                })
                .filter_map(|pr| pr.get("number").and_then(Value::as_u64))
                .collect(),
            Err(e) => {
                console_log!("Failed to list open PRs: {e}");
                return json_response(502, &json!({"error": format!("list PRs failed: {e}")}));
            }
        },
    };

    let mut results = Vec::new();
    for number in pr_numbers {
        if client.remaining_calls() < CALLS_PER_PR {
            console_log!("subrequest budget low; deferring remaining PRs");
            results.push(json!({
                "pr": number,
                "action": "deferred",
                "reason": "subrequest budget reached for this invocation"
            }));
            break;
        }
        let outcome = evaluate_one(&mut client, &mut policy, number, dry_run).await;
        results.push(outcome);
    }

    json_response(
        200,
        &json!({
            "status": "ok",
            "dry_run": dry_run,
            "results": results,
        }),
    )
}

async fn evaluate_one(
    client: &mut GitHubClient,
    policy: &mut Policy,
    number: u64,
    dry_run: bool,
) -> Value {
    let pr = match client.fetch_pr(number).await {
        Ok(p) => p,
        Err(e) => {
            console_log!("PR #{number}: fetch failed: {e}");
            return json!({"pr": number, "action": "error", "reason": e.to_string()});
        }
    };
    let files = match client.fetch_pr_files(number).await {
        Ok(f) => f,
        Err(e) => {
            console_log!("PR #{number}: fetch files failed: {e}");
            return json!({"pr": number, "action": "error", "reason": e.to_string()});
        }
    };
    if let Err(e) = client.load_planes(policy, &files).await {
        console_log!("PR #{number}: reading project planes from main failed: {e}");
        return json!({"pr": number, "action": "error", "reason": e.to_string()});
    }
    let check_runs = match client.fetch_check_runs(&pr.head_sha).await {
        Ok(c) => c,
        Err(e) => {
            console_log!("PR #{number}: fetch check-runs failed: {e}");
            return json!({"pr": number, "action": "error", "reason": e.to_string()});
        }
    };
    let combined_status = match client.fetch_combined_status(&pr.head_sha).await {
        Ok(s) => s,
        Err(e) => {
            console_log!("PR #{number}: fetch status failed: {e}");
            return json!({"pr": number, "action": "error", "reason": e.to_string()});
        }
    };
    let reviews = match client.fetch_reviews(number).await {
        Ok(r) => r,
        Err(e) => {
            console_log!("PR #{number}: fetch reviews failed: {e}");
            return json!({"pr": number, "action": "error", "reason": e.to_string()});
        }
    };

    // One more call, only for a declared generator (forge decision 0010).
    let commits = if is_generator(policy, &pr.author) {
        match client.fetch_pr_commits(number).await {
            Ok(c) => c,
            Err(e) => {
                console_log!("PR #{number}: fetch commits failed: {e}");
                return json!({"pr": number, "action": "error", "reason": e.to_string()});
            }
        }
    } else {
        Vec::new()
    };

    let decision = evaluate(
        policy,
        &crate::rules::ReviewContext {
            pr: &pr,
            files: &files,
            check_runs: &check_runs,
            combined_status: &combined_status,
            reviews: &reviews,
            commits: &commits,
        },
    );
    match decision {
        Decision::Skip(reason) => {
            console_log!("PR #{number}: skip ({reason})");
            json!({"pr": number, "action": "skip", "reason": reason})
        }
        Decision::Approve { rule, body } => {
            if dry_run {
                console_log!("PR #{number}: DRY_RUN would approve ({rule})");
                json!({
                    "pr": number,
                    "action": "dry_run_approve",
                    "rule": rule,
                    "commit_id": pr.head_sha,
                })
            } else if !still_unapproved(client, number, &pr.head_sha).await {
                console_log!("PR #{number}: skip (already approved at {})", pr.head_sha);
                json!({"pr": number, "action": "skip", "reason": "already approved"})
            } else {
                match client.approve_pr(number, &pr.head_sha, &body).await {
                    Ok(()) => {
                        console_log!("PR #{number}: approved ({rule}) on {}", pr.head_sha);
                        json!({
                            "pr": number,
                            "action": "approved",
                            "rule": rule,
                            "commit_id": pr.head_sha,
                        })
                    }
                    Err(e) => {
                        console_log!("PR #{number}: approve API failed: {e}");
                        json!({"pr": number, "action": "error", "reason": e.to_string()})
                    }
                }
            }
        }
    }
}

/// Waits a random 0.5 to 3 seconds, then re-reads the PR's reviews, so that of
/// two webhooks racing on the same commit only the first one approves. Fails
/// open to "unapproved" on an API error: a duplicate approval is harmless,
/// a missed one leaves the PR waiting.
async fn still_unapproved(client: &mut GitHubClient, number: u64, head_sha: &str) -> bool {
    let jitter_ms = 500.0 + worker::js_sys::Math::random() * 2500.0;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    worker::Delay::from(std::time::Duration::from_millis(jitter_ms as u64)).await;
    match client.fetch_reviews(number).await {
        Ok(reviews) => !already_approved(&reviews, head_sha),
        Err(_) => true,
    }
}
