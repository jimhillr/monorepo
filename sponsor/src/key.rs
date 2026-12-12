//! Which `STRIPE_PORTAL_KEY` the portal will use
//! ([secrets audit](../docs/secrets-audit.md)).
//!
//! The portal takes only a Stripe **restricted** key (`rk_live_` or
//! `rk_test_`), the kind the keys runbook makes with Checkout Sessions write
//! and nothing else. A standard secret key (`sk_`) can refund, pay out and
//! read every customer, so if one is pasted by mistake the portal treats the
//! key as missing: the page says sponsorship opens soon and no request ever
//! carries it.

/// Why a key that is set can't be used. Names no part of the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyProblem {
    /// Not a restricted key: a standard secret key, a publishable key or
    /// something else pasted into the secret.
    NotRestricted,
}

impl KeyProblem {
    /// A log line that says what to fix, without the key.
    #[must_use]
    pub fn log_line(self) -> &'static str {
        match self {
            Self::NotRestricted => {
                "STRIPE_PORTAL_KEY is set but is not a Stripe restricted key (rk_); payments stay off until it is rolled and replaced (standards/docs/runbooks/make-stripe-restricted-keys.md)"
            }
        }
    }
}

/// The key the portal may send to Stripe, if any. `None` in means `Ok(None)`
/// (not set yet); a key that is set but not restricted is an error, so the
/// Worker can log the problem and keep payments off.
///
/// # Errors
///
/// [`KeyProblem::NotRestricted`] when the value doesn't start with
/// `rk_live_` or `rk_test_`.
pub fn portal_key(raw: Option<String>) -> Result<Option<String>, KeyProblem> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let key = raw.trim();
    let restricted = ["rk_live_", "rk_test_"]
        .iter()
        .any(|prefix| key.len() > prefix.len() && key.starts_with(prefix));
    if restricted {
        Ok(Some(key.to_owned()))
    } else {
        Err(KeyProblem::NotRestricted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_key_is_not_an_error() {
        assert_eq!(portal_key(None), Ok(None));
    }

    #[test]
    fn restricted_keys_pass_trimmed() {
        assert_eq!(
            portal_key(Some("rk_test_abc123\n".into())),
            Ok(Some("rk_test_abc123".into()))
        );
        assert_eq!(
            portal_key(Some("rk_live_abc123".into())),
            Ok(Some("rk_live_abc123".into()))
        );
    }

    #[test]
    fn standard_and_publishable_keys_are_refused() {
        for raw in [
            "sk_live_abc123",
            "sk_test_abc123",
            "pk_live_abc123",
            "rk_live_",
            "",
            "whsec_abc",
        ] {
            assert_eq!(
                portal_key(Some(raw.into())),
                Err(KeyProblem::NotRestricted),
                "{raw}"
            );
        }
    }

    #[test]
    fn the_log_line_names_no_key() {
        let line = KeyProblem::NotRestricted.log_line();
        assert!(line.contains("STRIPE_PORTAL_KEY"));
        assert!(!line.contains("rk_live_") && !line.contains("sk_live_"));
    }
}
