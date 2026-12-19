//! Running an app as a persona (decision 0007 item 8): the same steps a
//! tester takes, through the app's own routes, so a test proves the
//! persona works the way a person would see it.
//!
//! 1. The persona's synthetic account asks for access
//!    ([`REQUEST_PATH`]).
//! 2. The app's synthetic admin gives it the `tester` level
//!    ([`ACCESS_PATH`]); skipped when it already has it, so a test can run
//!    twice against the same local D1.
//! 3. The account turns the persona on for itself ([`PERSONAS_PATH`]),
//!    which loads its sample set.
//! 4. `GET /v1/flags` must answer that persona as on, or the run fails.
//!
//! The route paths are `auth_sdk_access_ui::wire`'s, kept here as text so
//! this host-only helper doesn't build the management UI crate.

use serde_json::{Value, json};

use super::{Account, Error, TestTenant, http};

/// `auth_sdk_access_ui::wire::REQUEST_PATH`.
pub const REQUEST_PATH: &str = "/api/access/request";

/// `auth_sdk_access_ui::wire::PATH`.
pub const ACCESS_PATH: &str = "/api/access";

/// `auth_sdk_access_ui::wire::PERSONAS_PATH`.
pub const PERSONAS_PATH: &str = "/api/personas";

/// The level every app has beside `admin` that may only turn personas on
/// for themselves (`auth_sdk_authz::levels::TESTER`).
pub const TESTER: &str = "tester";

/// The header that marks a request synthetic, so it never counts in
/// product numbers or money (decision 0007 item 5).
pub const SYNTHETIC_HEADER: (&str, &str) = ("x-jimhillr-synthetic", "1");

/// The app under test, served by `wrangler dev`.
#[derive(Debug, Clone)]
pub struct App {
    /// Where its management routes are, such as `http://127.0.0.1:8787`.
    pub base: String,
    /// Where its `GET /v1/flags` is: the product API's `wrangler dev`, or
    /// `base` when one Worker serves both.
    pub api: String,
    /// The API identifier its tokens are for (the Worker's
    /// `AUTH0_AUDIENCE` under test).
    pub audience: String,
    /// The synthetic account the Worker's `AUTHZ_RELATIONSHIPS` names as
    /// admin ([`Account::admin_grant`]).
    pub admin: Account,
}

/// A persona that is on: what a test sends to run as it.
#[derive(Debug, Clone)]
pub struct PersonaSession {
    /// The persona's key.
    pub persona: String,
    /// The synthetic account it is on for.
    pub account: Account,
    /// Its access token.
    pub token: String,
    /// What `GET /v1/flags` answered once it was on.
    pub flags: Value,
}

impl PersonaSession {
    /// The headers every request as the persona carries: the token and
    /// the synthetic mark.
    #[must_use]
    pub fn headers(&self) -> Vec<(String, String)> {
        headers(&self.token)
    }

    /// The choice `/v1/flags` gave for `flag`, if any.
    #[must_use]
    pub fn choice(&self, flag: &str) -> Option<&str> {
        self.flags.get("flags")?.get(flag)?.as_str()
    }

    /// The sample set the persona loaded, if it has one.
    #[must_use]
    pub fn sample(&self) -> Option<&str> {
        self.flags.get("persona")?.get("sample")?.as_str()
    }
}

fn headers(token: &str) -> Vec<(String, String)> {
    vec![
        ("Authorization".to_owned(), format!("Bearer {token}")),
        (SYNTHETIC_HEADER.0.to_owned(), SYNTHETIC_HEADER.1.to_owned()),
    ]
}

/// One call that must answer 200; its body as JSON (`null` when empty).
fn call(method: &str, url: &str, token: &str, body: &str, step: &str) -> Result<Value, Error> {
    let answer = http::request(method, url, &headers(token), body)?;
    if answer.status != 200 {
        return Err(Error::new(format!(
            "{step}: {method} {url} answered {}: {}",
            answer.status, answer.body
        )));
    }
    if answer.body.trim().is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(&answer.body)?)
}

/// The persona `key`'s account name: `persona-<key>`.
fn account_name(key: &str) -> String {
    format!("persona-{}", key.replace('_', "-"))
}

/// Signs the persona `key`'s synthetic account in to `app`, makes it a
/// tester, turns the persona on and checks `GET /v1/flags` says so.
///
/// # Errors
///
/// The first step that fails, with the route and what it answered.
pub fn as_persona(tenant: &TestTenant, app: &App, key: &str) -> Result<PersonaSession, Error> {
    let account = Account::new(&account_name(key), &app.audience)?;
    let token = tenant.token(&account)?;
    let admin = tenant.token(&app.admin)?;
    let sub = account.sub();
    let base = app.base.trim_end_matches('/');

    let page = call(
        "GET",
        &format!("{base}{ACCESS_PATH}"),
        &admin,
        "",
        "read People and access as the admin",
    )?;
    let tester = page
        .get("people")
        .and_then(Value::as_array)
        .is_some_and(|people| {
            people.iter().any(|p| {
                p.get("sub").and_then(Value::as_str) == Some(sub.as_str())
                    && p.get("relation").and_then(Value::as_str) == Some(TESTER)
            })
        });
    if !tester {
        call(
            "POST",
            &format!("{base}{REQUEST_PATH}"),
            &token,
            "",
            "ask for access",
        )?;
        let approve = json!({"action": "approve", "sub": sub, "relation": TESTER}).to_string();
        call(
            "POST",
            &format!("{base}{ACCESS_PATH}"),
            &admin,
            &approve,
            "give the tester level",
        )?;
    }
    let start = json!({"action": "start", "persona": key}).to_string();
    call(
        "POST",
        &format!("{base}{PERSONAS_PATH}"),
        &token,
        &start,
        "turn the persona on",
    )?;

    let api = app.api.trim_end_matches('/');
    let flags = call(
        "GET",
        &format!("{api}/v1/flags"),
        &token,
        "",
        "read /v1/flags",
    )?;
    let on = flags
        .get("persona")
        .and_then(|p| p.get("key"))
        .and_then(Value::as_str);
    if on != Some(key) {
        return Err(Error::new(format!(
            "/v1/flags should say persona {key:?} is on, but answered {flags}"
        )));
    }
    Ok(PersonaSession {
        persona: key.to_owned(),
        account,
        token,
        flags,
    })
}
