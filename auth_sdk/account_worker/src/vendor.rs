//! What the service asks of Auth0's Management API: block a user, delete
//! them, and look up an email or the account behind one. The requests are built here so they are tested natively;
//! the Worker glue sends them.

use serde::Deserialize;

/// What a lookup asks Auth0 for, and nothing more. It holds an address, so
/// it has no `Debug`.
#[derive(Clone, Deserialize)]
pub struct User {
    /// Asked for only when looking up by email.
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub email_verified: bool,
    /// Auth0 leaves it out until somebody has been blocked once.
    #[serde(default)]
    pub blocked: bool,
}

impl User {
    /// The email of somebody who confirmed it and can sign in.
    #[must_use]
    pub fn confirmed_email(self) -> Option<String> {
        self.email.filter(|_| self.email_verified && !self.blocked)
    }
}

/// Blocks, deletes and looks up sign-ins.
#[allow(async_fn_in_trait)] // Workers run on one thread.
pub trait Vendor {
    /// Stops `sub` signing in.
    ///
    /// # Errors
    ///
    /// Why it couldn't, with no account ID in it.
    async fn block(&self, sub: &str) -> Result<(), String>;

    /// Deletes `sub` for good.
    ///
    /// # Errors
    ///
    /// As [`Vendor::block`].
    async fn delete(&self, sub: &str) -> Result<(), String>;

    /// Looks `sub` up; `None` when there is no such user.
    ///
    /// # Errors
    ///
    /// As [`Vendor::block`].
    async fn user(&self, sub: &str) -> Result<Option<User>, String>;

    /// Everybody whose email is `email`, which is in lower case.
    ///
    /// # Errors
    ///
    /// Why it couldn't, with no address in it.
    async fn users_with(&self, email: &str) -> Result<Vec<User>, String>;

    /// Whether the next call needs no new token.
    fn has_token(&self) -> bool;

    /// Waits `ms`, to space the calls.
    async fn wait(&self, ms: u64);
}

/// The address of one user in the tenant whose own domain is `domain`.
#[must_use]
pub fn user_url(domain: &str, sub: &str) -> String {
    format!("{}/api/v2/users/{}", base(domain), escaped(sub))
}

/// Where one user's email is, asking only for what a lookup needs.
#[must_use]
pub fn email_url(domain: &str, sub: &str) -> String {
    let user = user_url(domain, sub);
    format!("{user}?fields=email,email_verified,blocked&include_fields=true")
}

/// Where the users with an email are, asking only for what a lookup needs.
#[must_use]
pub fn users_with_url(domain: &str, email: &str) -> String {
    let base = base(domain);
    let fields = "fields=user_id,email,email_verified,blocked&include_fields=true";
    let email = escaped(email);
    format!("{base}/api/v2/users-by-email?{fields}&email={email}")
}

/// `text` with everything but letters, digits, `-` and `_` escaped.
fn escaped(text: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// Where the service gets its Management API token.
#[must_use]
pub fn token_url(domain: &str) -> String {
    format!("{}/oauth/token", base(domain))
}

/// The Management API's own audience, always on the tenant's own domain,
/// not `account.jimhillr.com`.
#[must_use]
pub fn audience(domain: &str) -> String {
    format!("{}/api/v2/", base(domain))
}

/// Tests serve a stand-in on `http://127.0.0.1`; a bare domain is HTTPS.
fn base(domain: &str) -> String {
    let domain = domain.trim_end_matches('/');
    if domain.starts_with("http://127.0.0.1:") {
        domain.to_owned()
    } else {
        format!("https://{domain}")
    }
}

/// Whether Auth0's answer means it is done. A user who is already gone
/// can't sign in, which is all either call is for.
#[must_use]
pub fn done(status: u16) -> bool {
    (200..300).contains(&status) || status == 404
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_user_id_can_never_leave_its_place_in_the_address() {
        assert_eq!(
            user_url("t.auth0.com", "auth0|a1"),
            "https://t.auth0.com/api/v2/users/auth0%7Ca1"
        );
        assert_eq!(
            user_url("t.auth0.com", "../x?y#z"),
            "https://t.auth0.com/api/v2/users/%2E%2E%2Fx%3Fy%23z"
        );
    }

    #[test]
    fn lookups_ask_only_for_what_they_use() {
        assert_eq!(
            email_url("t.auth0.com", "auth0|a1"),
            "https://t.auth0.com/api/v2/users/auth0%7Ca1\
             ?fields=email,email_verified,blocked&include_fields=true"
        );
        assert_eq!(
            users_with_url("t.auth0.com", "a+b&c@example.com"),
            "https://t.auth0.com/api/v2/users-by-email\
             ?fields=user_id,email,email_verified,blocked&include_fields=true\
             &email=a%2Bb%26c%40example%2Ecom"
        );
    }

    #[test]
    fn addresses_are_https_except_on_this_machine() {
        assert_eq!(token_url("t.auth0.com"), "https://t.auth0.com/oauth/token");
        assert_eq!(audience("t.auth0.com"), "https://t.auth0.com/api/v2/");
        assert_eq!(
            audience("http://127.0.0.1:9/"),
            "http://127.0.0.1:9/api/v2/"
        );
    }

    #[test]
    fn a_user_already_gone_counts_as_done() {
        for (status, want) in [
            (200, true),
            (204, true),
            (404, true),
            (429, false),
            (500, false),
        ] {
            assert_eq!(done(status), want, "{status}");
        }
    }
}
