//! Calls the reviewer's `POST /v1/sweep` over the `REVIEWER` service
//! binding (`crate::sweep`). Off, and silent, until both the binding and
//! the `SWEEP_SECRET` secret are set (runbook
//! standards/docs/runbooks/gate-webhook.md). Never logs the secret.

use worker::{Env, Headers, Method, RequestInit, console_log};

/// Asks the reviewer to sweep the open PRs; logs the outcome, never fails
/// the cron run.
pub async fn run(env: &Env) {
    let Ok(secret) = env.secret("SWEEP_SECRET") else {
        return;
    };
    let Ok(reviewer) = env.service("REVIEWER") else {
        return;
    };
    let headers = Headers::new();
    if headers
        .set("Authorization", &format!("Bearer {secret}"))
        .is_err()
    {
        return;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Post).with_headers(headers);
    match reviewer
        .fetch("https://reviewer/v1/sweep", Some(init))
        .await
    {
        Ok(r) => console_log!("reviewer sweep: {}", r.status_code()),
        Err(e) => console_log!("reviewer sweep failed: {e}"),
    }
}
