//! What the service asks of Auth0's Management API: block a user, and
//! delete them. The requests are built here so they are tested natively;
//! the Worker glue sends them.

/// Blocks and deletes sign-ins.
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
}

/// The address of one user in the tenant whose own domain is `domain`.
#[must_use]
pub fn user_url(domain: &str, sub: &str) -> String {
    use std::fmt::Write as _;
    let mut url = format!("{}/api/v2/users/", base(domain));
    for byte in sub.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_".contains(&byte) {
            url.push(char::from(byte));
        } else {
            let _ = write!(url, "%{byte:02X}");
        }
    }
    url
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
