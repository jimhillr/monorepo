//! `mint = "owner-email"`: the email of the person who owns the Cloudflare
//! account, saved as who becomes the first admin of every app (`auth_sdk`
//! decision 0006), so nobody types it and it is never in git. The billing
//! alert reads it from the same place (`stacks/billing_alert.rs`).
//!
//! It is saved once, where it is missing. With no member or more than one it
//! can't tell who the owner is, so it saves nothing and says to do it by
//! hand (standards/docs/runbooks/bootstrap-first-admin.md): a second member
//! must never become everyone's admin by being first in a list.

use super::{Minter, cloudflare};
use crate::declared::Credential;
use serde_json::{Value, json};

/// Saves the owner's email when it is missing from a target.
pub fn save(m: &mut Minter, c: &Credential) -> anyhow::Result<()> {
    if !m.wanted(c) {
        return Ok(());
    }
    cloudflare::with_short_lived_token(m, c, |m, c, token| {
        let list = members(m, token)?;
        // Masked before anything can fail and quote one.
        for email in emails(&list) {
            m.mask(&email)?;
        }
        let Some(owner) = only_member(&list) else {
            let why = "the Cloudflare account doesn't have exactly one member";
            m.say(&format!("skipped {}: {why}; see {}", c.id, c.runbook))?;
            m.outcome
                .rows
                .push((c.id.clone(), format!("skipped: {why}")));
            return Ok(());
        };
        let name = c.plain[0].clone();
        m.put(c, &name, &owner)
    })
}

/// The account's members, retried while Cloudflare hasn't activated the new
/// token yet (401 for a few seconds).
fn members(m: &mut Minter, token: &str) -> anyhow::Result<Value> {
    let url = format!(
        "{}/accounts/{}/members?per_page=50",
        m.settings.cf_api, m.settings.cf_account
    );
    let mut answer = m.http.call("GET", &url, Some(token), None)?;
    for _ in 0..5 {
        if answer.0 != 401 {
            break;
        }
        std::thread::sleep(m.backoff);
        answer = m.http.call("GET", &url, Some(token), None)?;
    }
    cloudflare::ok(answer, "GET /members")
}

fn email(member: &Value) -> Option<String> {
    let email = member["email"]
        .as_str()
        .or(member["user"]["email"].as_str())?;
    email.contains('@').then(|| email.to_string())
}

fn emails(list: &Value) -> Vec<String> {
    let members = list["result"].as_array().into_iter().flatten();
    members.filter_map(email).collect()
}

/// The email of the account's one accepted member, if there is one only.
fn only_member(list: &Value) -> Option<String> {
    let members = list["result"].as_array()?;
    let mut accepted = members.iter().filter(|m| m["status"] == json!("accepted"));
    let owner = email(accepted.next()?)?;
    accepted.next().is_none().then_some(owner)
}
