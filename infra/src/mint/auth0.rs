//! Auth0 Machine to Machine apps for the Management API: make each
//! declared app (or rotate its secret), and keep its grant at exactly the
//! declared scopes.

use super::Minter;
use super::local::query;
use crate::declared::Credential;
use anyhow::{Context, bail};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Retries after a rate limit: with the 2 s first wait, up to about a minute.
const RETRIES: u32 = 5;

/// One Management API call: its status and body, after retrying rate
/// limits.
pub(super) fn request(
    m: &mut Minter,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> anyhow::Result<(u16, Value)> {
    let token = login(m)?;
    let url = format!(
        "{}://{}/api/v2{path}",
        m.settings.auth0_scheme, m.settings.auth0_domain
    );
    let body = body.map(Value::to_string);
    // Auth0's Management API has a tenant-wide rate limit (HTTP 429,
    // "Global limit has been reached"): wait and retry, doubling each time.
    let mut wait = m.backoff;
    let mut answer = m.http.call(method, &url, Some(&token), body.as_deref())?;
    for _ in 0..RETRIES {
        if answer.0 != 429 {
            break;
        }
        std::thread::sleep(wait);
        wait *= 2;
        answer = m.http.call(method, &url, Some(&token), body.as_deref())?;
    }
    let (status, text) = answer;
    Ok((status, serde_json::from_str(&text).unwrap_or(Value::Null)))
}

/// A Management API call that must succeed: its body.
pub(super) fn call(
    m: &mut Minter,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> anyhow::Result<Value> {
    let (status, detail) = request(m, method, path, body)?;
    if !(200..300).contains(&status) {
        let what = path.split('?').next().unwrap_or(path);
        bail!(
            "auth0 {method} {what}: HTTP {status} {}",
            json!({"error": detail["error"], "message": detail["message"]})
        );
    }
    Ok(detail)
}

/// A Management API token for the bootstrap app, made once per run.
fn login(m: &mut Minter) -> anyhow::Result<String> {
    if let Some(token) = &m.auth0_token {
        return Ok(token.clone());
    }
    let s = &m.settings;
    let body = json!({
        "grant_type": "client_credentials",
        "client_id": s.auth0_client_id,
        "client_secret": s.auth0_client_secret,
        "audience": audience(m),
    });
    let url = format!("{}://{}/oauth/token", s.auth0_scheme, s.auth0_domain);
    let (_, text) = m.http.call("POST", &url, None, Some(&body.to_string()))?;
    let answer: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let Some(token) = answer["access_token"].as_str().filter(|t| !t.is_empty()) else {
        bail!(
            "auth0 sign-in: {}",
            json!({"error": answer["error"], "error_description": answer["error_description"]})
        );
    };
    let token = token.to_string();
    m.mask(&token)?;
    m.auth0_token = Some(token.clone());
    Ok(token)
}

pub(super) fn audience(m: &Minter) -> String {
    format!("https://{}/api/v2/", m.settings.auth0_domain)
}

pub(super) fn grant(m: &mut Minter, client: &str) -> anyhow::Result<Option<Value>> {
    let path = format!(
        "/client-grants?client_id={}&audience={}",
        query(client),
        query(&audience(m))
    );
    Ok(call(m, "GET", &path, None)?
        .as_array()
        .and_then(|g| g.first())
        .cloned())
}

/// Set the app's grant on the Management API to exactly the declared
/// scopes. Answers whether it changed.
fn set_grant(m: &mut Minter, client: &str, scopes: &[String]) -> anyhow::Result<bool> {
    let Some(g) = grant(m, client)? else {
        let body = json!({"client_id": client, "audience": audience(m), "scope": scopes});
        call(m, "POST", "/client-grants", Some(&body))?;
        return Ok(true);
    };
    let have: BTreeSet<&str> = g["scope"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let want: BTreeSet<&str> = scopes.iter().map(String::as_str).collect();
    if have == want {
        return Ok(false);
    }
    let id = g["id"].as_str().context("a grant without an id")?;
    let path = format!("/client-grants/{id}");
    call(m, "PATCH", &path, Some(&json!({"scope": scopes})))?;
    Ok(true)
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_string()
}

/// The client id of the app named `name`, if it exists.
fn find(m: &mut Minter, name: &str) -> anyhow::Result<Option<String>> {
    let path = "/clients?fields=client_id,name&include_fields=true&per_page=100";
    let clients = call(m, "GET", path, None)?;
    Ok(clients
        .as_array()
        .into_iter()
        .flatten()
        .find(|cl| cl["name"] == json!(name))
        .map(|cl| text(cl, "client_id")))
}

/// Rotate an existing app's secret, or make the app: its id and secret.
fn new_secret(
    m: &mut Minter,
    name: &str,
    found: Option<String>,
) -> anyhow::Result<(String, String)> {
    if let Some(id) = found {
        let rotated = call(m, "POST", &format!("/clients/{id}/rotate-secret"), None)?;
        return Ok((id, text(&rotated, "client_secret")));
    }
    let body = json!({
        "name": name,
        "app_type": "non_interactive",
        "grant_types": ["client_credentials"],
        "token_endpoint_auth_method": "client_secret_post",
    });
    let made = call(m, "POST", "/clients", Some(&body))?;
    Ok((text(&made, "client_id"), text(&made, "client_secret")))
}

/// Make the app or rotate its secret when it is wanted, and keep its grant
/// at the declared scopes either way.
pub fn app(m: &mut Minter, c: &Credential) -> anyhow::Result<()> {
    let name = c.vendor_name().to_string();
    let found = find(m, &name)?;
    if !m.wanted(c)
        && let Some(id) = found
    {
        if set_grant(m, &id, &c.scopes.auth0)? {
            m.say(&format!(
                "set the grant of Auth0 app {name} to its declared scopes"
            ))?;
            m.outcome.rerun_infra = true;
            let row = format!("`{name}` grant set to the declared scopes");
            m.outcome.rows.push((c.secrets[0].clone(), row));
        }
        return Ok(());
    }
    let (id, secret) = new_secret(m, &name, found)?;
    set_grant(m, &id, &c.scopes.auth0)?;
    let domain = m.settings.auth0_domain.clone();
    for plain in c.plain.clone() {
        let value = if plain.ends_with("_DOMAIN") {
            &domain
        } else {
            &id
        };
        m.put(c, &plain, value)?;
    }
    m.put(c, &c.secrets[0].clone(), &secret)
}

/// Delete the application named `name`, with its secret and its grants, if
/// Auth0 still has it.
pub fn retire(m: &mut Minter, name: &str) -> anyhow::Result<()> {
    let Some(id) = find(m, name)? else {
        return Ok(());
    };
    if id.is_empty() {
        bail!("auth0 gave no id for the retired app {name}; not deleting anything");
    }
    call(m, "DELETE", &format!("/clients/{}", query(&id)), None)?;
    m.say(&format!("deleted the retired Auth0 app {name}"))?;
    let row = "deleted the retired Auth0 app".to_string();
    m.outcome.rows.push((name.to_string(), row));
    Ok(())
}
