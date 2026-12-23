//! Secrets of a Cloudflare Worker, for a `worker:<name>` target: a job's
//! token goes straight into the job engine Worker that runs the job, never
//! into a GitHub secret or a deploy (operate plan
//! 2026-12-off-github-actions, "How a job moves", point 3).
//!
//! The bootstrap token can only make tokens, so the first call in a run
//! makes one short-lived token holding Workers Scripts Write, expiring in a
//! day, and the run deletes it when it ends, success or not. Cloudflare
//! can't grant a Workers role on one named Worker through its token API
//! yet (`cloudflare::unscopable`), so the token is account-wide for the
//! minute it lives; the bootstrap token that makes it can already make any
//! token, so the run holds no more than it did.

use super::{Minter, cloudflare, local};
use anyhow::Context;
use serde_json::{Value, json};

/// The short-lived token's permission group and name.
const GROUP: &str = "Workers Scripts Write";
const NAME: &str = "jimhillr-mint-worker-secrets";

/// The short-lived token, made on first use.
fn token(m: &mut Minter) -> anyhow::Result<String> {
    if let Some((_, value)) = &m.worker_token {
        return Ok(value.clone());
    }
    let policies = cloudflare::account_policies(m, &[GROUP.to_string()])?;
    let body = json!({"name": NAME, "policies": policies, "expires_on": local::days_from_now(1)});
    let made = cloudflare::call(m, "POST", "/tokens", Some(&body))?;
    let id = made["result"]["id"]
        .as_str()
        .context("the short-lived token has no id")?
        .to_string();
    let value = made["result"]["value"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    m.worker_token = Some((id, value.clone()));
    m.mask(&value)?;
    if value.is_empty() {
        anyhow::bail!("the short-lived token {NAME} has no value");
    }
    m.say(&format!("made the short-lived token {NAME}"))?;
    Ok(value)
}

/// Delete the short-lived token, if this run made one.
pub fn finish(m: &mut Minter) -> anyhow::Result<()> {
    if let Some((id, _)) = m.worker_token.take() {
        cloudflare::call(m, "DELETE", &format!("/tokens/{id}"), None)?;
        m.say(&format!("deleted the short-lived token {NAME}"))?;
    }
    Ok(())
}

/// One call on a Worker's secrets with the short-lived token, retried
/// while Cloudflare hasn't activated the new token yet (401 for a few
/// seconds).
fn call(
    m: &mut Minter,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> anyhow::Result<(u16, String)> {
    let token = token(m)?;
    let url = format!(
        "{}/accounts/{}{path}",
        m.settings.cf_api, m.settings.cf_account
    );
    let body = body.map(Value::to_string);
    let mut answer = (0, String::new());
    for attempt in 0..6 {
        if attempt > 0 {
            std::thread::sleep(m.backoff);
        }
        answer = m.http.call(method, &url, Some(&token), body.as_deref())?;
        if answer.0 != 401 {
            break;
        }
    }
    Ok(answer)
}

fn path(worker: &str) -> String {
    format!("/workers/scripts/{worker}/secrets")
}

/// The secret names a Worker has, or `None` when the Worker doesn't exist
/// yet (its first deploy makes it).
pub fn list(m: &mut Minter, worker: &str) -> anyhow::Result<Option<Vec<String>>> {
    let (status, body) = call(m, "GET", &path(worker), None)?;
    if status == 404 {
        return Ok(None);
    }
    let body = cloudflare::ok((status, body), &format!("GET {}", path(worker)))?;
    Ok(Some(
        body["result"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s["name"].as_str().map(String::from))
            .collect(),
    ))
}

/// Set one secret on a Worker. The value travels only in the request body.
pub fn set(m: &mut Minter, worker: &str, name: &str, value: &str) -> anyhow::Result<()> {
    let body = json!({"name": name, "text": value, "type": "secret_text"});
    let (status, answer) = call(m, "PUT", &path(worker), Some(&body))?;
    cloudflare::ok((status, answer), &format!("PUT {}", path(worker)))?;
    Ok(())
}

/// Delete one secret from a Worker.
pub fn delete(m: &mut Minter, worker: &str, name: &str) -> anyhow::Result<()> {
    let p = format!("{}/{name}", path(worker));
    let (status, answer) = call(m, "DELETE", &p, None)?;
    cloudflare::ok((status, answer), &format!("DELETE {p}"))?;
    Ok(())
}
