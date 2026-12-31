//! Auth0's Management API, with a key that can block, delete and read
//! users and nothing else (`infra/docs/secrets.toml`).

use std::cell::RefCell;
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use worker::{Delay, Env, Fetch, Headers, Method, Request, RequestInit, Response, console_error};

use super::var;
use crate::vendor::{User, Vendor, audience, done, email_url, token_url, user_url, users_with_url};

/// A token stops being reused this long before it expires.
const EARLY_MS: u64 = 60 * 1000;

thread_local! {
    /// This isolate's token and when to stop using it (unix ms), so a
    /// sweep asks Auth0 for one, not one per account.
    static TOKEN: RefCell<Option<(String, u64)>> = const { RefCell::new(None) };
}

/// The tenant and the service's own client in it.
pub struct Auth0 {
    domain: String,
    client: Option<(String, String)>,
}

#[derive(Deserialize)]
struct Granted {
    access_token: String,
    expires_in: u64,
}

impl Auth0 {
    pub fn open(env: &Env) -> Result<Self, String> {
        let secret = |name: &str| env.secret(name).ok().map(|s| s.to_string());
        Ok(Self {
            domain: var(env, "AUTH0_ACCOUNT_DOMAIN")?,
            client: secret("AUTH0_ACCOUNT_CLIENT_ID").zip(secret("AUTH0_ACCOUNT_CLIENT_SECRET")),
        })
    }

    /// Whether Infra Mint's key has been set yet.
    pub fn has_key(&self) -> bool {
        self.client.is_some()
    }

    async fn token(&self) -> Result<String, String> {
        if let Some(token) = cached() {
            return Ok(token);
        }
        let now = worker::Date::now().as_millis();
        let (id, secret) = self.client.as_ref().ok_or("Auth0: no key yet")?;
        let body = serde_json::json!({
            "grant_type": "client_credentials",
            "client_id": id,
            "client_secret": secret,
            "audience": audience(&self.domain),
        });
        let mut response = send(&token_url(&self.domain), Method::Post, None, Some(body)).await?;
        if response.status_code() != 200 {
            return Err(format!("Auth0 token: {}", response.status_code()));
        }
        let granted: Granted = response
            .json()
            .await
            .map_err(|_| "Auth0 token: not what was expected".to_owned())?;
        let until = now + (granted.expires_in * 1000).saturating_sub(EARLY_MS);
        TOKEN.with(|t| *t.borrow_mut() = Some((granted.access_token.clone(), until)));
        Ok(granted.access_token)
    }

    /// One call about one user. Logs what went wrong, never who for.
    async fn call(
        &self,
        what: &str,
        sub: &str,
        method: Method,
        body: Option<serde_json::Value>,
    ) -> Result<(), String> {
        let result = async {
            let token = self.token().await?;
            let url = user_url(&self.domain, sub);
            let status = send(&url, method, Some(&token), body).await?.status_code();
            forget_refused(status);
            if done(status) {
                Ok(())
            } else {
                Err(format!("Auth0 {what}: {status}"))
            }
        }
        .await;
        result.inspect_err(|e| console_error!("account service: {e}"))
    }

    /// Reads `url`; `None` when Auth0 has nothing there. What went wrong is
    /// logged without the address, which holds an account ID or an email.
    async fn read<T: DeserializeOwned>(&self, url: &str) -> Result<Option<T>, String> {
        let result = async {
            let token = self.token().await?;
            let mut response = send(url, Method::Get, Some(&token), None).await?;
            let status = response.status_code();
            forget_refused(status);
            match status {
                200 => match response.json().await {
                    Ok(answer) => Ok(Some(answer)),
                    Err(_) => Err("Auth0 lookup: not what was expected".to_owned()),
                },
                404 => Ok(None),
                _ => Err(format!("Auth0 lookup: {status}")),
            }
        }
        .await;
        result.inspect_err(|e| console_error!("account service: {e}"))
    }
}

/// This isolate's token, while it still works.
fn cached() -> Option<String> {
    let now = worker::Date::now().as_millis();
    let cached = TOKEN.with(|t| t.borrow().clone());
    cached
        .filter(|(_, until)| now < *until)
        .map(|(token, _)| token)
}

/// Drops a token that was rotated or revoked (401), or bought before the
/// key got a new permission (403), so the next call buys another.
fn forget_refused(status: u16) {
    if matches!(status, 401 | 403) {
        TOKEN.with(|t| *t.borrow_mut() = None);
    }
}

impl Vendor for Auth0 {
    async fn block(&self, sub: &str) -> Result<(), String> {
        let blocked = serde_json::json!({"blocked": true});
        self.call("block", sub, Method::Patch, Some(blocked)).await
    }

    async fn delete(&self, sub: &str) -> Result<(), String> {
        self.call("delete", sub, Method::Delete, None).await
    }

    async fn user(&self, sub: &str) -> Result<Option<User>, String> {
        self.read(&email_url(&self.domain, sub)).await
    }

    async fn users_with(&self, email: &str) -> Result<Vec<User>, String> {
        let users = self.read(&users_with_url(&self.domain, email)).await?;
        Ok(users.unwrap_or_default())
    }

    fn has_token(&self) -> bool {
        cached().is_some()
    }

    async fn wait(&self, ms: u64) {
        if ms > 0 {
            Delay::from(Duration::from_millis(ms)).await;
        }
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "calls the tenant's Management API at AUTH0_ACCOUNT_DOMAIN, this service's one vendor"
)]
async fn send(
    url: &str,
    method: Method,
    token: Option<&str>,
    body: Option<serde_json::Value>,
) -> Result<Response, String> {
    let failed = |_| "Auth0 didn't answer".to_owned();
    let headers = Headers::new();
    headers
        .set("Content-Type", "application/json")
        .map_err(failed)?;
    if let Some(token) = token {
        headers
            .set("Authorization", &format!("Bearer {token}"))
            .map_err(failed)?;
    }
    let mut init = RequestInit::new();
    init.with_method(method)
        .with_headers(headers)
        .with_body(body.map(|b| b.to_string().into()));
    let request = Request::new_with_init(url, &init).map_err(failed)?;
    Fetch::Request(request).send().await.map_err(failed)
}
