//! Which `STRIPE_PORTAL_KEY` the portal will use
//! ([secrets audit](../docs/secrets-audit.md)).
//!
//! The portal takes only a Stripe **restricted** key (`rk_live_` or
//! `rk_test_`), the kind the keys runbook makes with Checkout Sessions write
//! and nothing else. A standard secret key (`sk_`) can refund, pay out and
//! read every customer, so if one is pasted by mistake the portal treats the
//! key as missing: the page says sponsorship opens soon and no request ever
//! carries it.
//!
//! A value starting `jimhillr-unset-` is the placeholder a deploy leaves until
//! a person pastes the key ([secrets decision 0003](../../secrets/docs/decisions/0003-declared-secrets-named-by-kind.md)),
//! so it counts as not set.
//!
//! Why a key can't be used goes only to the Worker's private logs. No public
//! answer names the secret or the reason (Jim, 2026-12-28).

/// How the placeholder of a secret nobody has set yet starts.
const UNSET_PREFIX: &str = "jimhillr-unset-";

/// Why the secret's value can't be used. Names no part of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyProblem {
    /// Missing or still the placeholder: nobody has set the key yet.
    Unset,
    /// Not a restricted key: a standard secret key, a publishable key or
    /// something else pasted into the secret.
    NotRestricted,
}

impl KeyProblem {
    /// A log line that says what to fix, without the key.
    #[must_use]
    pub fn log_line(self) -> &'static str {
        match self {
            Self::Unset => {
                "STRIPE_PORTAL_KEY is not set (missing or still its placeholder); payments stay off until the key is made and pasted (standards/docs/runbooks/make-stripe-restricted-keys.md)"
            }
            Self::NotRestricted => {
                "STRIPE_PORTAL_KEY is set but is not a Stripe restricted key (rk_); payments stay off until it is rolled and replaced (standards/docs/runbooks/make-stripe-restricted-keys.md)"
            }
        }
    }
}

/// The key the portal may send to Stripe. Any problem keeps payments off, and
/// the Worker logs it.
///
/// # Errors
///
/// [`KeyProblem::Unset`] when there is no value or only the placeholder, and
/// [`KeyProblem::NotRestricted`] when it is anything else that doesn't start
/// with `rk_live_` or `rk_test_`.
pub fn portal_key(raw: Option<String>) -> Result<String, KeyProblem> {
    let Some(raw) = raw else {
        return Err(KeyProblem::Unset);
    };
    let key = raw.trim();
    if key.starts_with(UNSET_PREFIX) {
        return Err(KeyProblem::Unset);
    }
    let restricted = ["rk_live_", "rk_test_"]
        .iter()
        .any(|prefix| key.len() > prefix.len() && key.starts_with(prefix));
    if restricted {
        Ok(key.to_owned())
    } else {
        Err(KeyProblem::NotRestricted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_key_is_unset() {
        assert_eq!(portal_key(None), Err(KeyProblem::Unset));
    }

    #[test]
    fn restricted_keys_pass_trimmed() {
        assert_eq!(
            portal_key(Some("rk_test_abc123\n".into())),
            Ok("rk_test_abc123".into())
        );
        assert_eq!(
            portal_key(Some("rk_live_abc123".into())),
            Ok("rk_live_abc123".into())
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
    fn the_placeholder_is_unset_not_a_wrong_key() {
        for raw in ["jimhillr-unset-STRIPE_PORTAL_KEY", " jimhillr-unset-\n"] {
            assert_eq!(
                portal_key(Some(raw.into())),
                Err(KeyProblem::Unset),
                "{raw}"
            );
        }
    }

    #[test]
    fn log_lines_name_the_secret_and_no_key() {
        for problem in [KeyProblem::Unset, KeyProblem::NotRestricted] {
            let line = problem.log_line();
            assert!(line.contains("STRIPE_PORTAL_KEY"));
            assert!(!line.contains("rk_live_") && !line.contains("sk_live_"));
        }
    }

    #[test]
    fn only_a_wrong_key_asks_for_a_roll() {
        assert!(!KeyProblem::Unset.log_line().contains("rolled"));
        assert!(KeyProblem::NotRestricted.log_line().contains("rolled"));
    }
}
