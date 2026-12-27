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

/// The scope Cloudflare lists on a permission group that can be granted
/// on one Worker (the Workers roles, such as "Workers Editor"): the one of
/// its `scopes` that names Workers, or `None` while Cloudflare's API offers
/// no such scope (December 2026: account, zone, user and R2 bucket only).
fn worker_scope(m: &mut Minter, name: &str) -> anyhow::Result<Option<String>> {
    group_ids(m, ACCOUNT, &[])?;
    let groups = m.cf.groups.as_ref().and_then(|g| g["result"].as_array());
    Ok(groups
        .into_iter()
        .flatten()
        .filter(|g| g["name"] == json!(name))
        .flat_map(|g| g["scopes"].as_array().cloned().unwrap_or_default())
        .filter_map(|s| s.as_str().map(String::from))
        .find(|s| s.contains("worker")))
}

/// The first Workers role a credential names that Cloudflare can't grant
/// on one Worker yet. The mint skips such a token rather than widen it to
/// every Worker in the account (iam decision 0002), so the run still makes
/// every other credential.
///
/// # Errors
///
/// Fails when Cloudflare's permission groups can't be read.
pub fn unscopable(m: &mut Minter, c: &Credential) -> anyhow::Result<Option<String>> {
    if c.workers.is_empty() {
        return Ok(None);
    }
    for group in &c.scopes.worker {
        if worker_scope(m, group)?.is_none() {
            return Ok(Some(group.clone()));
        }
    }
    Ok(None)
}

/// The resource key of one Worker for a token policy, from the scope its
/// Workers role lists. Cloudflare's API reference doesn't spell this key
/// out, so the mint checks every token it makes with it (`check`) and
/// throws the token away when it reaches more, or less, than its Workers.
pub fn worker_resource(scope: &str, account: &str, worker: &str) -> String {
    format!("{scope}.{account}_{worker}")
}

/// The policies a credential declares: one on the account, with zone
/// permissions a second on every zone in it, and with named Workers one
/// on each of them.
pub(super) fn policies(m: &mut Minter, c: &Credential) -> anyhow::Result<Value> {
    let acct = format!("{ACCOUNT}.{}", m.settings.cf_account);
    let mut out = Vec::new();
    if !c.scopes.account.is_empty() {
        let ids = group_ids(m, ACCOUNT, &c.scopes.account)?;
        out.push(json!({
            "effect": "allow",
            "resources": {acct.clone(): "*"},
            "permission_groups": ids.iter().map(|id| json!({"id": id})).collect::<Vec<_>>(),
        }));
    }
    for group in &c.scopes.worker {
        let scope = worker_scope(m, group)?.with_context(|| {
            format!("Cloudflare permission group '{group}' can't be granted on a named Worker")
        })?;
        let ids = group_ids(m, &scope, std::slice::from_ref(group))?;
        for worker in &c.workers {
            let key = worker_resource(&scope, &m.settings.cf_account, worker);
            out.push(json!({
                "effect": "allow",
                "resources": {key: "*"},
                "permission_groups": ids.iter().map(|id| json!({"id": id})).collect::<Vec<_>>(),
            }));
        }
    }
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

/// One policy granting the named account-scope groups on the account, for
/// a short-lived token the mint makes for itself.
pub(super) fn account_policies(m: &mut Minter, names: &[String]) -> anyhow::Result<Value> {
    let acct = format!("{ACCOUNT}.{}", m.settings.cf_account);
    let ids = group_ids(m, ACCOUNT, names)?;
    Ok(json!([{
        "effect": "allow",
        "resources": {acct: "*"},
        "permission_groups": ids.iter().map(|id| json!({"id": id})).collect::<Vec<_>>(),
    }]))
}

/// Runs `work` with a token holding exactly the credential's `scopes`: the
/// bootstrap token can only make tokens. It expires in a day and is deleted
/// after `work`, which may have failed.
pub(super) fn with_short_lived_token(
    m: &mut Minter,
    c: &Credential,
    work: impl FnOnce(&mut Minter, &Credential, &str) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let policies = policies(m, c)?;
    let name = format!("{}-mint", c.vendor_name());
    let body =
        json!({"name": name, "policies": policies, "expires_on": super::local::days_from_now(1)});
    let made = call(m, "POST", "/tokens", Some(&body))?;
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
        work(m, c, &token)
    };
    // Always delete the short-lived token, then report the result.
    call(m, "DELETE", &format!("/tokens/{id}"), None)?;
    m.say(&format!("deleted the short-lived token {name}"))?;
    result
}

/// Permission group ids per resource (the account, every zone, or one
/// Worker), for comparing a live token with its declaration.
fn shape(policies: &Value) -> BTreeSet<(String, String)> {
    let mut out = BTreeSet::new();
    for p in policies.as_array().into_iter().flatten() {
        let resources = p["resources"].as_object().cloned().unwrap_or_default();
        let place: Vec<String> = resources
            .iter()
            .map(|(k, v)| {
                if v.is_object() {
                    format!("{k} zones")
                } else {
                    k.clone()
                }
            })
            .collect();
        let place = place.join(",");
        for g in p["permission_groups"].as_array().into_iter().flatten() {
            if let Some(id) = g["id"].as_str() {
                out.insert((place.clone(), id.to_string()));
            }
        }
    }
    out
}

/// One GET with a newly made token, retried while Cloudflare hasn't
/// activated it yet (401 for a few seconds).
fn probe(m: &mut Minter, token: &str, path: &str) -> anyhow::Result<u16> {
    let url = format!(
        "{}/accounts/{}{path}",
        m.settings.cf_api, m.settings.cf_account
    );
    let mut status = 0;
    for attempt in 0..6 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
        status = m.http.call("GET", &url, Some(token), None)?.0;
        if status != 401 {
            break;
        }
    }
    Ok(status)
}

/// A project deploy token reaches what it deploys and nothing else: each
/// of its Workers and Pages projects answers, and a Worker another project
/// deploys refuses it. Answers what was wrong, if anything.
fn check(m: &mut Minter, c: &Credential, token: &str) -> anyhow::Result<Option<String>> {
    for worker in &c.workers {
        let status = probe(m, token, &format!("/workers/scripts/{worker}/settings"))?;
        if !(200..300).contains(&status) {
            return Ok(Some(format!(
                "its own Worker {worker} answered HTTP {status}"
            )));
        }
    }
    for pages in &c.pages {
        let status = probe(m, token, &format!("/pages/projects/{pages}"))?;
        if !(200..300).contains(&status) {
            return Ok(Some(format!(
                "its own Pages project {pages} answered HTTP {status}"
            )));
        }
    }
    let outsider = m.workers_of_others(c);
    if let Some(other) = outsider {
        let status = probe(m, token, &format!("/workers/scripts/{other}/settings"))?;
        if (200..300).contains(&status) {
            return Ok(Some(format!(
                "it can read {other}, a Worker another project deploys"
            )));
        }
    }
    Ok(None)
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
    let wanted = m.wanted(c);
    let Some(value) = ensure(m, c, wanted, &c.secrets[0].clone())? else {
        return Ok(());
    };
    let secret = c.secrets[0].clone();
    m.put(c, &secret, &value)?;
    if c.project.is_none() && secret == "CLOUDFLARE_API_TOKEN" {
        m.minted_deploy_token = Some(value);
    }
    Ok(())
}

/// Make or roll the token when `wanted` or missing, and answer its new
/// value; otherwise set its live permissions to the declared ones in place
/// and answer `None`. `row` names it in the job summary.
pub(super) fn ensure(
    m: &mut Minter,
    c: &Credential,
    wanted: bool,
    row: &str,
) -> anyhow::Result<Option<String>> {
    let name = c.vendor_name().to_string();
    let secret = row.to_string();
    let current = existing(m, &name)?;
    let policies = policies(m, c)?;
    if !wanted && current.is_some() {
        let current = current.unwrap_or_default();
        if shape(&current["policies"]) == shape(&policies) {
            return Ok(None);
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
        return Ok(None);
    }
    let days = c.lifetime_days.unwrap_or(180);
    let body = json!({"name": name, "policies": policies, "expires_on": super::local::days_from_now(days)});
    let rolled = current.is_some();
    let (id, value) = match current.as_ref().and_then(|t| t["id"].as_str()) {
        Some(id) => {
            let id = id.to_string();
            call(m, "PUT", &format!("/tokens/{id}"), Some(&body))?;
            let value = call(m, "PUT", &format!("/tokens/{id}/value"), Some(&json!({})))?["result"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            (id, value)
        }
        None => {
            let made = call(m, "POST", "/tokens", Some(&body))?;
            let id = made["result"]["id"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            let value = made["result"]["value"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            (id, value)
        }
    };
    // A new project token is checked before it is stored. A rolled one
    // keeps the policies its first mint checked; deleting it would stop
    // that project's deploys.
    if c.project.is_some() && !rolled {
        m.mask(&value)?;
        if let Some(wrong) = check(m, c, &value)? {
            // Never store a token whose reach isn't what was declared.
            call(m, "DELETE", &format!("/tokens/{id}"), None)?;
            bail!(
                "{name}: deleted it again, because {wrong}. Nothing was stored (iam decision 0002)"
            );
        }
    }
    if value.is_empty() {
        bail!("cloudflare gave no value for {name}");
    }
    Ok(Some(value))
}
