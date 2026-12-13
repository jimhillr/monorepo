//! Cloudflare account-owned API tokens: make, roll, or set the permissions
//! of each declared token with the bootstrap token (Account API Tokens:
//! Write).

use super::Minter;
use crate::declared::Credential;
use anyhow::{Context, bail};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const ACCOUNT: &str = "com.cloudflare.api.account";
const ZONE: &str = "com.cloudflare.api.account.zone";

/// Answers fetched once per run.
#[derive(Debug, Default)]
pub struct Cache {
    groups: Option<Value>,
    tokens: Option<Vec<Value>>,
}

/// The `result` of a Cloudflare answer, or an error naming its `errors`.
pub fn ok((status, text): (u16, String), what: &str) -> anyhow::Result<Value> {
    let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !(200..300).contains(&status) || body["success"] != json!(true) {
        let errors = if body.is_null() {
            text.chars().take(300).collect()
        } else {
            body.get("errors").unwrap_or(&body).to_string()
        };
        bail!("cloudflare {what}: HTTP {status}: {errors}");
    }
    Ok(body)
}

pub(super) fn call(
    m: &mut Minter,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> anyhow::Result<Value> {
    let url = format!(
        "{}/accounts/{}{path}",
        m.settings.cf_api, m.settings.cf_account
    );
    let body = body.map(Value::to_string);
    let token = m.settings.cf_token.clone();
    let what = format!("{method} {}", path.split('?').next().unwrap_or(path));
    ok(
        m.http.call(method, &url, Some(&token), body.as_deref())?,
        &what,
    )
}

/// Whether a permission group applies at `scope`. Cloudflare lists some
/// names twice, once per scope (such as "Access: Apps and Policies Read"),
/// and putting a group of the other scope on a policy fails with 403 1010.
/// A group with no scopes listed counts as account scope only.
fn in_scope(group: &Value, scope: &str) -> bool {
    match group["scopes"].as_array() {
        Some(scopes) if !scopes.is_empty() => scopes.iter().any(|s| s == scope),
        _ => scope == ACCOUNT,
    }
}

/// The ids of the named permission groups at `scope`. A missing name fails
/// the run and lists the close matches, since Cloudflare renames groups.
fn group_ids(m: &mut Minter, scope: &str, names: &[String]) -> anyhow::Result<Vec<String>> {
    if m.cf.groups.is_none() {
        m.cf.groups = Some(call(
            m,
            "GET",
            "/tokens/permission_groups?per_page=1000",
            None,
        )?);
    }
    let groups =
        m.cf.groups
            .as_ref()
            .and_then(|g| g["result"].as_array())
            .cloned()
            .unwrap_or_default();
    let mut ids = Vec::new();
    for name in names {
        let found = groups
            .iter()
            .find(|g| g["name"] == json!(name) && in_scope(g, scope))
            .and_then(|g| g["id"].as_str());
        let Some(id) = found else {
            let word = name.split(' ').next().unwrap_or(name).to_lowercase();
            let like: Vec<&str> = groups
                .iter()
                .filter_map(|g| g["name"].as_str())
                .filter(|n| n.to_lowercase().contains(&word))
                .collect();
            let level = scope.rsplit('.').next().unwrap_or(scope);
            bail!(
                "no Cloudflare permission group '{name}' for {level} scope; groups like it: {}",
                like.join(", ")
            );
        };
        ids.push(id.to_string());
    }
    Ok(ids)
}

/// The policies a credential declares: one on the account, and with zone
/// permissions a second on every zone in it.
pub(super) fn policies(m: &mut Minter, c: &Credential) -> anyhow::Result<Value> {
    let acct = format!("{ACCOUNT}.{}", m.settings.cf_account);
    let ids = group_ids(m, ACCOUNT, &c.scopes.account)?;
    let mut out = vec![json!({
        "effect": "allow",
        "resources": {acct.clone(): "*"},
        "permission_groups": ids.iter().map(|id| json!({"id": id})).collect::<Vec<_>>(),
    })];
    if !c.scopes.zone.is_empty() {
        let ids = group_ids(m, ZONE, &c.scopes.zone)?;
        out.push(json!({
            "effect": "allow",
            "resources": {acct: {format!("{ZONE}.*"): "*"}},
            "permission_groups": ids.iter().map(|id| json!({"id": id})).collect::<Vec<_>>(),
        }));
    }
    Ok(Value::Array(out))
}

/// Permission group ids per policy kind (account or zone), for comparing a
/// live token with its declaration.
fn shape(policies: &Value) -> BTreeSet<(bool, String)> {
    let mut out = BTreeSet::new();
    for p in policies.as_array().into_iter().flatten() {
        let zone = p["resources"]
            .as_object()
            .is_some_and(|r| r.values().any(Value::is_object));
        for g in p["permission_groups"].as_array().into_iter().flatten() {
            if let Some(id) = g["id"].as_str() {
                out.insert((zone, id.to_string()));
            }
        }
    }
    out
}

fn existing(m: &mut Minter, name: &str) -> anyhow::Result<Option<Value>> {
    if m.cf.tokens.is_none() {
        let list = call(m, "GET", "/tokens?per_page=100", None)?;
        m.cf.tokens = Some(list["result"].as_array().cloned().unwrap_or_default());
    }
    Ok(m.cf
        .tokens
        .as_ref()
        .and_then(|t| t.iter().find(|t| t["name"] == json!(name)))
        .cloned())
}

/// Make or roll the token when it is wanted; otherwise make sure its live
/// permissions are exactly the declared ones, changed in place.
pub fn token(m: &mut Minter, c: &Credential) -> anyhow::Result<()> {
    let name = c.vendor_name().to_string();
    let secret = c.secrets[0].clone();
    let current = existing(m, &name)?;
    let policies = policies(m, c)?;
    if !m.wanted(c) && current.is_some() {
        let current = current.unwrap_or_default();
        if shape(&current["policies"]) == shape(&policies) {
            return Ok(());
        }
        let id = current["id"]
            .as_str()
            .context("a token without an id")?
            .to_string();
        let mut body = json!({"name": name, "policies": policies});
        if let Some(expires) = current["expires_on"].as_str() {
            // Keep its expiry: new permissions don't extend its life.
            body["expires_on"] = json!(expires);
        }
        call(m, "PUT", &format!("/tokens/{id}"), Some(&body))?;
        m.say(&format!(
            "set the permissions of {name} to its declared scopes"
        ))?;
        m.outcome.rerun_infra = true;
        m.outcome.rows.push((
            secret,
            format!("`{name}` permissions set to the declared scopes"),
        ));
        return Ok(());
    }
    let days = c.lifetime_days.unwrap_or(180);
    let body = json!({"name": name, "policies": policies, "expires_on": super::local::days_from_now(days)});
    let value = match current.as_ref().and_then(|t| t["id"].as_str()) {
        Some(id) => {
            let id = id.to_string();
            call(m, "PUT", &format!("/tokens/{id}"), Some(&body))?;
            call(m, "PUT", &format!("/tokens/{id}/value"), Some(&json!({})))?["result"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        }
        None => call(m, "POST", "/tokens", Some(&body))?["result"]["value"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    };
    m.put(c, &secret, &value)?;
    if secret == "CLOUDFLARE_API_TOKEN" {
        m.minted_deploy_token = Some(value);
    }
    Ok(())
}
