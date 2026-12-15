//! Auth0's email provider: Cloudflare Email Service over SMTP (Jim,
//! 2026-12-15, after Gmail flagged the verification email from Auth0's
//! built-in test sender as suspicious).
//!
//! Cloudflare's SMTP server takes the literal user `api_token` and a
//! Cloudflare API token holding Email Sending Write as the password. The
//! mint makes that token (named the credential's `vendor_name`, holding
//! only its declared `scopes`) and writes it straight from Cloudflare's
//! answer into Auth0's email provider, so it is never in git, state or a
//! GitHub secret. `OpenTofu`'s `auth0_email_provider` would keep the
//! password in state (IAC-002), so the provider's settings live here.
//!
//! A run sets the provider when the token is due (its `generation` went
//! up, or the quarterly run) or when Auth0's provider isn't this one;
//! otherwise it only keeps the token's permissions at the declared ones.

use super::{Minter, auth0, cloudflare};
use crate::declared::Credential;
use anyhow::Context;
use serde_json::{Value, json};

/// Cloudflare Email Service's SMTP submission host: implicit TLS on 465.
pub const SMTP_HOST: &str = "smtp.mx.cloudflare.net";
pub const SMTP_PORT: u16 = 465;
/// The fixed SMTP user Cloudflare expects with an API token.
pub const SMTP_USER: &str = "api_token";
/// The address sign-in email comes from: on `jimhillr.com`, the sending
/// domain the `cloudflare` stack onboards (`stacks/email_sending.rs`).
pub const FROM: &str = "sign-in@jimhillr.com";

/// The Management API scopes the mint's own app needs for the provider.
/// Its grant gets them here, as `scripts/tofu.sh` does for the stacks.
const OWN_SCOPES: [&str; 3] = [
    "read:email_provider",
    "create:email_provider",
    "update:email_provider",
];

/// Whether Auth0's provider already sends through Cloudflare from [`FROM`].
fn is_ours(provider: &Value) -> bool {
    provider["name"] == json!("smtp")
        && provider["enabled"] == json!(true)
        && provider["default_from_address"] == json!(FROM)
        && provider["credentials"]["smtp_host"] == json!(SMTP_HOST)
        && provider["credentials"]["smtp_user"] == json!(SMTP_USER)
}

/// Give the mint's own app the email provider scopes it lacks, then sign
/// in again so the next token carries them.
fn grant_own_scopes(m: &mut Minter) -> anyhow::Result<()> {
    let me = m.settings.auth0_client_id.clone();
    let g = auth0::grant(m, &me)?.context("the mint's own Auth0 app has no grant")?;
    let mut scopes: Vec<String> = g["scope"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(String::from))
        .collect();
    let missing: Vec<&str> = OWN_SCOPES
        .iter()
        .copied()
        .filter(|s| !scopes.iter().any(|h| h == s))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    scopes.extend(missing.iter().map(|s| (*s).to_string()));
    let id = g["id"].as_str().context("a grant without an id")?;
    auth0::call(
        m,
        "PATCH",
        &format!("/client-grants/{id}"),
        Some(&json!({"scope": scopes})),
    )?;
    m.say(&format!("gave the mint's Auth0 app {}", missing.join(", ")))?;
    m.auth0_token = None;
    Ok(())
}

/// Auth0's email provider, if one is set.
fn current(m: &mut Minter) -> anyhow::Result<Option<Value>> {
    let path =
        "/emails/provider?fields=name,enabled,default_from_address,credentials&include_fields=true";
    let (status, body) = auth0::request(m, "GET", path, None)?;
    match status {
        404 => Ok(None),
        200..=299 => Ok(Some(body)),
        _ => anyhow::bail!(
            "auth0 GET /emails/provider: HTTP {status} {}",
            json!({"error": body["error"], "message": body["message"]})
        ),
    }
}

/// Keep Auth0 sending sign-in email through Cloudflare Email Service.
pub fn provider(m: &mut Minter, c: &Credential) -> anyhow::Result<()> {
    grant_own_scopes(m)?;
    let existing = current(m)?;
    let ours = existing.as_ref().is_some_and(is_ours);
    let wanted = m.wanted(c) || !ours;
    let Some(password) = cloudflare::ensure(m, c, wanted, &c.id)? else {
        return Ok(());
    };
    m.mask(&password)?;
    let body = json!({
        "name": "smtp",
        "enabled": true,
        "default_from_address": FROM,
        "credentials": {
            "smtp_host": SMTP_HOST,
            "smtp_port": SMTP_PORT,
            "smtp_user": SMTP_USER,
            "smtp_pass": password,
        },
    });
    let method = if existing.is_some() { "PATCH" } else { "POST" };
    auth0::call(m, method, "/emails/provider", Some(&body))?;
    m.say(&format!(
        "set Auth0's email provider to Cloudflare Email Service, from {FROM}"
    ))?;
    let row = format!(
        "Auth0 email provider: Cloudflare SMTP from `{FROM}` (token `{}` only in Auth0)",
        c.vendor_name()
    );
    m.outcome.rows.push((c.id.clone(), row));
    Ok(())
}
