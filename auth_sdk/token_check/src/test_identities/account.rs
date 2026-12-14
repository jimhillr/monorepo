//! Synthetic accounts: who a test signs in as.

use serde_json::{Value, json};

use super::Error;
use crate::EMAIL_CLAIM;

/// Every synthetic account's `sub` starts with this, so no test account
/// can be mistaken for an Auth0 one (`auth0|...`, `google-oauth2|...`).
pub const SUB_PREFIX: &str = "test|";

/// Their emails are at this domain, reserved by RFC 2606 so mail to it
/// goes nowhere.
pub const EMAIL_DOMAIN: &str = "test.invalid";

/// The claim every synthetic token carries, set to `true`, beside the
/// `x-jimhillr-synthetic: 1` header the persona flow sends, so nothing a
/// test does counts in product numbers.
pub const SYNTHETIC_CLAIM: &str = "https://jimhillr.com/synthetic";

/// One synthetic account and what its token says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    name: String,
    audience: String,
    permissions: Vec<String>,
    email: bool,
    lifetime_secs: u64,
}

impl Account {
    /// The account `name` (lowercase letters, digits, `_` and `-`), with a
    /// token for the API `audience`, a verified email, no permissions and
    /// an hour to live.
    ///
    /// # Errors
    ///
    /// A name that is empty, longer than 64 characters or has anything
    /// else in it.
    pub fn new(name: &str, audience: &str) -> Result<Self, Error> {
        let plain = !name.is_empty()
            && name.len() <= 64
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
        if !plain {
            return Err(Error::new(format!(
                "a synthetic account name is lowercase letters, digits, `_` and `-`, not {name:?}"
            )));
        }
        Ok(Self {
            name: name.to_owned(),
            audience: audience.to_owned(),
            permissions: Vec::new(),
            email: true,
            lifetime_secs: 3600,
        })
    }

    /// The same account holding the Auth0 permission `permission` too.
    #[must_use]
    pub fn with_permission(mut self, permission: &str) -> Self {
        self.permissions.push(permission.to_owned());
        self
    }

    /// The same account with no email claim, as for an API that isn't a
    /// management API.
    #[must_use]
    pub fn without_email(mut self) -> Self {
        self.email = false;
        self
    }

    /// The same account with a token that lives `secs` seconds; 0 makes
    /// one that has already expired (past the 60 seconds of leeway).
    #[must_use]
    pub fn lifetime(mut self, secs: u64) -> Self {
        self.lifetime_secs = secs;
        self
    }

    /// Its name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its user ID: `test|<name>`.
    #[must_use]
    pub fn sub(&self) -> String {
        format!("{SUB_PREFIX}{}", self.name)
    }

    /// Its email: `<name>@test.invalid`.
    #[must_use]
    pub fn email(&self) -> String {
        format!("{}@{EMAIL_DOMAIN}", self.name)
    }

    /// The sealed-grant relationship that makes it the admin of an app
    /// whose main type is `resource_type`, for the Worker's
    /// `AUTHZ_RELATIONSHIPS` under test (`auth_sdk` decision 0001).
    #[must_use]
    pub fn admin_grant(&self, resource_type: &str) -> String {
        format!("{resource_type}:main#admin@user:{}", self.sub())
    }

    /// The claims of its token from `issuer` at `now` (seconds since the
    /// Unix epoch).
    #[must_use]
    pub fn claims(&self, issuer: &str, now: u64) -> Value {
        let exp = if self.lifetime_secs == 0 {
            now.saturating_sub(crate::LEEWAY_SECONDS + 60)
        } else {
            now + self.lifetime_secs
        };
        let mut claims = json!({
            "iss": issuer,
            "sub": self.sub(),
            "aud": [self.audience],
            "iat": now.min(exp),
            "exp": exp,
            "permissions": self.permissions,
            SYNTHETIC_CLAIM: true,
        });
        if self.email {
            claims[EMAIL_CLAIM] = Value::String(self.email());
        }
        claims
    }
}
