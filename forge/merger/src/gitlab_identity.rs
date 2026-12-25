//! The gate's own GitLab account as the holder of its commit signing key
//! (forge decision 0022): GitLab shows a landing as Verified only when the
//! committer's address is confirmed on the account that holds the key.
//!
//! The gate does it, because it already holds that account's only token. It
//! adds what is missing and never deletes: an old key still verifies older
//! commits. [`crate::gitlab_identity_glue`] looks once an hour, with
//! [`crate::gitlab_settings`]. A person clicks the link GitLab mails to the
//! address. GitLab drops an address nobody confirms after a few days, and
//! the next look adds it again.

use serde_json::{Value, json};

use crate::coord::{COMMITTER_EMAIL, COMMITTER_NAME};

/// The key's title on GitLab, as on GitHub.
const TITLE: &str = "jimhillr-forge-merger";

/// What GitLab's account lacks.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Missing {
    /// The body that adds the public key, for signing only.
    pub key: Option<Value>,
    /// The body that adds the committer's address.
    pub email: Option<Value>,
    /// The address is there and nobody has clicked its link yet.
    pub unconfirmed: bool,
}

/// What `user` (GitLab's `GET /user`) lacks of `public_key` and the
/// committer's address, given its `keys` and `emails`.
///
/// # Errors
///
/// The token is another account's, the key may also sign in, or an answer
/// isn't what GitLab documents, so nothing may be written.
pub fn missing(
    user: &Value,
    keys: &Value,
    emails: &Value,
    public_key: &str,
) -> Result<Missing, String> {
    // Never add the key or the address to a person's account.
    if user["username"] != COMMITTER_NAME {
        return Err(format!("the token's account isn't {COMMITTER_NAME}"));
    }
    let keys = keys.as_array().ok_or("GitLab's keys aren't a list")?;
    let emails = emails.as_array().ok_or("GitLab's emails aren't a list")?;
    let mut out = Missing::default();
    // Without the comment GitLab may add after the type and the key.
    let same = |k: &&Value| {
        k["key"]
            .as_str()
            .is_some_and(|k| k.split(' ').take(2).eq(public_key.split(' ').take(2)))
    };
    match keys.iter().find(same) {
        Some(k) if k["usage_type"] == "signing" => {}
        Some(_) => return Err("the signing key may also sign in on GitLab".into()),
        None => {
            out.key = Some(json!({ "title": TITLE, "key": public_key, "usage_type": "signing" }));
        }
    }
    if user["email"] != COMMITTER_EMAIL {
        match emails.iter().find(|e| e["email"] == COMMITTER_EMAIL) {
            Some(e) => out.unconfirmed = e["confirmed_at"].is_null(),
            None => out.email = Some(json!({ "email": COMMITTER_EMAIL })),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "ssh-ed25519 AAAAC3Nz";

    fn gate() -> Value {
        json!({ "username": "jimhillr-gate", "email": "noreply@example.com" })
    }

    #[test]
    fn a_bare_account_gets_the_key_for_signing_only_and_the_address() {
        let m = missing(&gate(), &json!([]), &json!([]), KEY).unwrap();
        let key = m.key.unwrap();
        assert_eq!(key["key"], KEY);
        assert_eq!(key["usage_type"], "signing");
        assert_eq!(m.email, Some(json!({ "email": COMMITTER_EMAIL })));
    }

    #[test]
    fn a_complete_account_is_left_alone() {
        let keys = json!([{ "key": format!("{KEY} gate (gitlab.com)"), "usage_type": "signing" }]);
        let emails = |at: Value| json!([{ "email": COMMITTER_EMAIL, "confirmed_at": at }]);
        let done = emails(json!("2026-12-25T00:00:00Z"));
        assert_eq!(missing(&gate(), &keys, &done, KEY), Ok(Missing::default()));
        let waiting = missing(&gate(), &keys, &emails(Value::Null), KEY).unwrap();
        assert!(waiting.unconfirmed && waiting.email.is_none());
        let primary = json!({ "username": "jimhillr-gate", "email": COMMITTER_EMAIL });
        assert_eq!(
            missing(&primary, &keys, &json!([]), KEY),
            Ok(Missing::default())
        );
    }

    #[test]
    fn another_account_or_a_key_that_signs_in_writes_nothing() {
        let person = json!({ "username": "someone" });
        assert!(missing(&person, &json!([]), &json!([]), KEY).is_err());
        let both = json!([{ "key": KEY, "usage_type": "auth_and_signing" }]);
        assert!(missing(&gate(), &both, &json!([]), KEY).is_err());
        assert!(missing(&gate(), &json!({}), &json!([]), KEY).is_err());
    }
}
