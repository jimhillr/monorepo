//! The stand-in tenant's sign-in, for an app that signs in through a real
//! browser of its own (a native app, RFC 8252): discovery, a sign-in page
//! that lets [`TestTenant::signs_in`]'s account straight through, the token
//! request with PKCE, and signing the browser out. It checks what Auth0
//! would, so an app that gets it wrong isn't signed in here either.

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};

use super::key::sha256;
use super::tenant::now;
use super::{Account, Error, SigningKey};

/// One answer: its status line, its body or where it sends the browser.
pub enum Answer {
    Json(&'static str, String),
    Redirect(String),
}

fn refused(error: &str, why: &str) -> Answer {
    let body = json!({ "error": error, "error_description": why });
    Answer::Json("400 Bad Request", body.to_string())
}

/// A sign-in between its page and its token request.
struct Started {
    account: String,
    asked: BTreeMap<String, String>,
}

/// The tenant's sign-ins. A code is used once.
pub struct SignIns {
    issuer: String,
    key: SigningKey,
    started: BTreeMap<String, Started>,
    count: usize,
}

impl SignIns {
    pub fn new(issuer: &str, key: SigningKey) -> Self {
        Self {
            issuer: issuer.to_owned(),
            key,
            started: BTreeMap::new(),
            count: 0,
        }
    }

    /// Answers `method` for `target` with the form `body`; `account` is who
    /// signs in. `None` for a page there isn't.
    pub fn answer(
        &mut self,
        method: &str,
        target: &str,
        body: &str,
        account: Option<String>,
    ) -> Option<Answer> {
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        Some(match (method, path) {
            ("GET", "/.well-known/openid-configuration") => {
                Answer::Json("200 OK", self.discovery())
            }
            ("GET", "/authorize") => self.authorize(pairs(query), account),
            ("POST", "/oauth/token") => self
                .token(&pairs(body))
                .unwrap_or_else(|e| refused("server_error", &e.0)),
            ("GET", "/v2/logout") => match pairs(query).remove("returnTo") {
                Some(to) if on_this_device(&to) => Answer::Redirect(to),
                _ => refused("invalid_request", "returnTo is not on this device"),
            },
            _ => return None,
        })
    }

    fn discovery(&self) -> String {
        let issuer = &self.issuer;
        json!({
            "issuer": issuer,
            "authorization_endpoint": format!("{issuer}authorize"),
            "token_endpoint": format!("{issuer}oauth/token"),
            "jwks_uri": format!("{issuer}.well-known/jwks.json"),
            "id_token_signing_alg_values_supported": ["RS256"],
        })
        .to_string()
    }

    /// The sign-in page: back to the app at once, with a code.
    fn authorize(&mut self, asked: BTreeMap<String, String>, account: Option<String>) -> Answer {
        let get = |name: &str| asked.get(name).map_or("", String::as_str);
        let to = get("redirect_uri").to_owned();
        if !on_this_device(&to) {
            return refused("invalid_request", "redirect_uri is not on this device");
        }
        let state = encode(get("state"));
        let whole = get("response_type") == "code"
            && get("code_challenge_method") == "S256"
            && get("scope").split(' ').any(|s| s == "openid");
        let Some(account) = account.filter(|_| whole) else {
            return Answer::Redirect(format!("{to}?error=access_denied&state={state}"));
        };
        self.count += 1;
        let code = format!("code-{}", self.count);
        self.started
            .insert(code.clone(), Started { account, asked });
        Answer::Redirect(format!("{to}?code={code}&state={state}"))
    }

    /// Swaps a code for the account's tokens, once, for whoever started it.
    fn token(&mut self, form: &BTreeMap<String, String>) -> Result<Answer, Error> {
        let get = |name: &str| form.get(name).map_or("", String::as_str);
        let Some(Started { account, asked }) = self.started.remove(get("code")) else {
            return Ok(refused("invalid_grant", "no such code"));
        };
        let same = |name: &str| form.get(name) == asked.get(name);
        let challenge = URL_SAFE_NO_PAD.encode(sha256(get("code_verifier").as_bytes())?);
        if get("grant_type") != "authorization_code"
            || !same("client_id")
            || !same("redirect_uri")
            || asked.get("code_challenge") != Some(&challenge)
        {
            return Ok(refused("invalid_grant", "not the app that started it"));
        }
        let audience = asked.get("audience").map_or("", String::as_str);
        let claims = Account::new(&account, audience)?.claims(&self.issuer, now());
        let mut who = claims.clone();
        who["aud"] = json!(asked.get("client_id"));
        who["nonce"] = json!(asked.get("nonce"));
        who["auth_time"] = json!(now());
        let tokens = json!({
            "access_token": self.key.sign(&claims)?,
            "id_token": self.key.sign(&who)?,
            "token_type": "Bearer",
            "expires_in": 3600,
        });
        Ok(Answer::Json("200 OK", Value::to_string(&tokens)))
    }
}

/// Whether `url` is a native app's own: its listener on `127.0.0.1`, or a
/// scheme named after a domain, as RFC 8252 asks of a tablet's app.
fn on_this_device(url: &str) -> bool {
    let scheme = url.split_once("://").map_or("", |(scheme, _)| scheme);
    let own = scheme.split('.').count() > 2
        && scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.');
    own || url
        .strip_prefix("http://127.0.0.1:")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// The `name=value` pairs of a query or a form.
fn pairs(text: &str) -> BTreeMap<String, String> {
    text.split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (decode(name), decode(value)))
        .collect()
}

fn decode(text: &str) -> String {
    let mut out = Vec::new();
    let mut bytes = text.bytes();
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'+' => b' ',
            b'%' => {
                let hex: String = bytes.by_ref().take(2).map(char::from).collect();
                u8::from_str_radix(&hex, 16).unwrap_or(b'?')
            }
            b => b,
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(b).to_string()
            }
            b => format!("%{b:02X}"),
        })
        .collect()
}
