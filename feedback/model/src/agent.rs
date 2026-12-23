//! An agent's short-lived, read-only access to a product's feedback
//! ([feedback decision 0001](../../docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)
//! item 4): what the agent sends to ask for it and to poll, and what the
//! product's Worker answers. The admin decides in the product's app.

use serde::{Deserialize, Serialize};

use crate::{Error, check, is_key};

/// The largest body either agent access route accepts, in bytes.
pub const MAX_ACCESS_BODY: usize = 1024;

/// The most characters in an agent's reason.
pub const MAX_REASON: usize = 200;

/// How long a code waits for the admin: 10 minutes, in milliseconds.
pub const CODE_TTL_MS: i64 = 10 * 60 * 1000;

/// How long a grant lasts from the admin's Approve: 1 hour, in
/// milliseconds.
pub const GRANT_TTL_MS: i64 = 60 * 60 * 1000;

/// How long codes and ended grants are kept: 1 day, in milliseconds.
pub const ACCESS_KEPT_MS: i64 = 24 * 60 * 60 * 1000;

/// How many seconds an agent waits between polls.
pub const POLL_SECONDS: u32 = 15;

/// Letters in a code, without its dash.
const CODE_LETTERS: usize = 8;

/// A code's alphabet: 32 letters and digits, without I, L, O and U, so
/// none is mistaken for another and each random byte picks one evenly.
const ALPHABET: &[u8; 32] = b"ABCDEFGHJKMNPQRSTVWXYZ0123456789";

const MAX_PRODUCT: usize = 32;

/// A short code, such as `K7QM-2XWD`, from random bytes. It names a
/// request; it isn't a secret, and nothing is granted for knowing it.
#[must_use]
pub fn access_code(random: &[u8; CODE_LETTERS]) -> String {
    let mut code = String::with_capacity(CODE_LETTERS + 1);
    for (n, byte) in random.iter().enumerate() {
        if n == CODE_LETTERS / 2 {
            code.push('-');
        }
        code.push(char::from(ALPHABET[usize::from(byte % 32)]));
    }
    code
}

/// Whether `value` is shaped like an [`access_code`].
#[must_use]
pub fn is_access_code(value: &str) -> bool {
    value.len() == CODE_LETTERS + 1
        && value.bytes().enumerate().all(|(n, byte)| {
            if n == CODE_LETTERS / 2 {
                byte == b'-'
            } else {
                ALPHABET.contains(&byte)
            }
        })
}

/// What an agent sends to ask for access.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessAsk {
    pub product: String,
    /// Why it needs to read, for the admin to judge.
    pub reason: String,
}

impl AccessAsk {
    /// Parses and checks a body. The reason is scrubbed, and refused
    /// rather than cut when it is over [`MAX_REASON`] characters, so the
    /// admin never judges half a sentence.
    ///
    /// # Errors
    /// When the body is too big, has any other field, or breaks a rule.
    pub fn parse(body: &str) -> Result<Self, Error> {
        let ask: Self = check::json(body, MAX_ACCESS_BODY)?;
        if ask.reason.chars().count() > MAX_REASON {
            return Err(Error::field(
                "reason",
                format!("1 to {MAX_REASON} characters"),
            ));
        }
        Ok(Self {
            product: check::name("product", &ask.product, MAX_PRODUCT)?,
            reason: check::text("reason", &ask.reason, MAX_REASON)?,
        })
    }
}

/// What the Worker answers an [`AccessAsk`]. Only a hash of the secret is
/// kept, so this is the only time anyone sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessStarted {
    pub code: String,
    /// The page in the product's app where its admin decides.
    pub approve_link: String,
    /// The poll secret. It stays with the agent and is never in the link.
    pub secret: String,
    /// UTC: when the code stops waiting for the admin.
    pub expires_at: String,
    /// Seconds to wait between polls.
    pub poll_seconds: u32,
}

/// What an agent sends to learn whether the admin decided.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessPoll {
    pub code: String,
    pub secret: String,
}

impl AccessPoll {
    /// Parses and checks a body.
    ///
    /// # Errors
    /// When the body is too big, has any other field, or breaks a rule.
    pub fn parse(body: &str) -> Result<Self, Error> {
        let poll: Self = check::json(body, MAX_ACCESS_BODY)?;
        if !is_access_code(&poll.code) {
            return Err(Error::field("code", "an access code"));
        }
        if !is_key(&poll.secret) {
            return Err(Error::field("secret", "the poll secret"));
        }
        Ok(poll)
    }
}

/// What the Worker answers an [`AccessPoll`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum AccessState {
    /// The admin hasn't decided yet.
    Pending,
    /// The admin said no, or took the approval back.
    Denied,
    /// Nobody decided in time, the hour is over, or the token was already
    /// handed out. Ask again.
    Expired,
    /// The token, handed out once: a bearer token that only reads, only in
    /// this product, until `expires_at` (UTC) or until the admin revokes
    /// it.
    Granted { token: String, expires_at: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_easy_to_read_and_checked() {
        assert_eq!(access_code(&[0, 1, 2, 3, 4, 5, 6, 7]), "ABCD-EFGH");
        assert_eq!(access_code(&[255; 8]), "9999-9999");
        assert!(is_access_code(&access_code(&[
            9, 80, 171, 7, 31, 32, 64, 200
        ])));
        for bad in [
            "",
            "ABCDEFGH",
            "ABCD-EFGI",
            "abcd-efgh",
            "ABCD-EFGHJ",
            "ABCDE-FGH",
        ] {
            assert!(!is_access_code(bad), "{bad}");
        }
    }

    #[test]
    fn an_ask_is_a_product_and_a_short_scrubbed_reason() {
        let ask =
            AccessAsk::parse(r#"{"product":"blue-eel","reason":"Triage for jim@example.com"}"#)
                .unwrap();
        assert_eq!(ask.reason, "Triage for [email]");
        let long = |n: usize| format!(r#"{{"product":"a","reason":"{}"}}"#, "é".repeat(n));
        assert!(AccessAsk::parse(&long(MAX_REASON)).is_ok());
        for bad in [
            long(MAX_REASON + 1),
            r#"{"product":"a","reason":" "}"#.to_owned(),
            r#"{"product":"a"}"#.to_owned(),
            r#"{"product":"a","reason":"b","hours":24}"#.to_owned(),
        ] {
            assert!(AccessAsk::parse(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_poll_is_a_code_and_its_secret() {
        let body = |code: &str, secret: &str| {
            serde_json::to_string(&AccessPoll {
                code: code.into(),
                secret: secret.into(),
            })
            .unwrap()
        };
        let secret = "0f".repeat(16);
        assert!(AccessPoll::parse(&body("ABCD-EFGH", &secret)).is_ok());
        assert!(AccessPoll::parse(&body("ABCD", &secret)).is_err());
        assert!(AccessPoll::parse(&body("ABCD-EFGH", "nope")).is_err());
    }

    #[test]
    fn an_answer_names_its_state() {
        let json = |state: &AccessState| serde_json::to_string(state).unwrap();
        assert_eq!(json(&AccessState::Pending), r#"{"state":"pending"}"#);
        assert_eq!(json(&AccessState::Denied), r#"{"state":"denied"}"#);
        assert_eq!(json(&AccessState::Expired), r#"{"state":"expired"}"#);
        let granted = AccessState::Granted {
            token: "t".into(),
            expires_at: "2026-12-23T10:00:00Z".into(),
        };
        assert_eq!(
            json(&granted),
            r#"{"state":"granted","token":"t","expires_at":"2026-12-23T10:00:00Z"}"#
        );
    }
}
