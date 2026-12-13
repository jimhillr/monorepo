//! A Cloudflare Turnstile widget (cost decision 0005, the site pass): its
//! secret key goes only into the credential's GitHub secret, from which a
//! product's deploy puts it into its API Worker; its sitekey is public and
//! goes to the job summary, to commit in the product's page by PR.
//!
//! The bootstrap token can only make tokens, so the mint makes one holding
//! exactly the credential's `scopes` (Turnstile Sites Write), expiring in a
//! day, uses it for the widget calls and deletes it, success or not.

use super::{Minter, cloudflare};
use crate::declared::Credential;
use anyhow::{Context, bail};
use serde_json::{Value, json};

/// The widget as declared: invisible, so fans see nothing unless
/// Cloudflare is unsure, and no ephemeral IDs (nothing to tie visits).
fn settings(c: &Credential) -> Value {
    json!({
        "name": c.vendor_name(),
        "domains": c.domains,
        "mode": "invisible",
        "ephemeral_id": false,
    })
}

/// One call with the short-lived token.
fn call(
    m: &mut Minter,
    token: &str,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> anyhow::Result<Value> {
    let url = format!(
        "{}/accounts/{}{path}",
        m.settings.cf_api, m.settings.cf_account
    );
    let body = body.map(Value::to_string);
    let what = format!("{method} {}", path.split('?').next().unwrap_or(path));
    cloudflare::ok(
        m.http.call(method, &url, Some(token), body.as_deref())?,
        &what,
    )
}

/// Makes the widget, or updates it and rolls its secret, when the
/// credential is wanted.
pub fn widget(m: &mut Minter, c: &Credential) -> anyhow::Result<()> {
    if !m.wanted(c) {
        return Ok(());
    }
    let policies = cloudflare::policies(m, c)?;
    let name = format!("{}-mint", c.vendor_name());
    let body =
        json!({"name": name, "policies": policies, "expires_on": super::local::days_from_now(1)});
    let made = cloudflare::call(m, "POST", "/tokens", Some(&body))?;
    let id = made["result"]["id"]
        .as_str()
        .context("the short-lived token has no id")?
        .to_string();
    let token = made["result"]["value"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    m.mask(&token)?;
    let result = if token.is_empty() {
        Err(anyhow::anyhow!("the short-lived token has no value"))
    } else {
        make(m, c, &token)
    };
    // Always delete the short-lived token, then report the widget's result.
    cloudflare::call(m, "DELETE", &format!("/tokens/{id}"), None)?;
    m.say(&format!("deleted the short-lived token {name}"))?;
    result
}

fn make(m: &mut Minter, c: &Credential, token: &str) -> anyhow::Result<()> {
    let list = call(m, token, "GET", "/challenges/widgets?per_page=100", None)?;
    let existing = list["result"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|w| w["name"] == json!(c.vendor_name()))
        .and_then(|w| w["sitekey"].as_str())
        .map(String::from);
    let (sitekey, secret) = match existing {
        Some(sitekey) => {
            call(
                m,
                token,
                "PUT",
                &format!("/challenges/widgets/{sitekey}"),
                Some(&settings(c)),
            )?;
            // The old secret keeps working for two hours, so the deploy that
            // takes the new one has time to run.
            let rolled = call(
                m,
                token,
                "POST",
                &format!("/challenges/widgets/{sitekey}/rotate_secret"),
                Some(&json!({"invalidate_immediately": false})),
            )?;
            let secret = rolled["result"]["secret"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            (sitekey, secret)
        }
        None => {
            let made = call(m, token, "POST", "/challenges/widgets", Some(&settings(c)))?;
            let sitekey = made["result"]["sitekey"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let secret = made["result"]["secret"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            (sitekey, secret)
        }
    };
    if sitekey.is_empty() {
        bail!("{}: Cloudflare answered no sitekey", c.vendor_name());
    }
    let name = c.secrets[0].clone();
    m.put(c, &name, &secret)?;
    m.say(&format!(
        "made the {} Turnstile widget; commit its public sitekey {sitekey}",
        c.vendor_name()
    ))?;
    m.outcome
        .sitekeys
        .push((c.vendor_name().to_string(), sitekey));
    Ok(())
}
