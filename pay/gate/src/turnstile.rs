//! Cloudflare Turnstile's `siteverify`: the request body the Worker posts
//! to [`SITEVERIFY_URL`] and the checks on the answer. A token is good only
//! if Turnstile says so, for the product's own site, with the `api-pass`
//! action; anything else mints no pass.

use serde::Deserialize;

/// Where the Worker posts the token (Turnstile's server-side validation).
pub const SITEVERIFY_URL: &str = "https://challenges.cloudflare.com/turnstile/v0/siteverify";
/// The action the page's widget runs, so a token made for something else on
/// the same site never mints a pass.
pub const ACTION: &str = "api-pass";
/// Turnstile tokens are at most 2048 characters.
const MAX_TOKEN_LEN: usize = 2048;

/// The JSON body for `siteverify`. No `remoteip`: the person's address is
/// never sent or kept.
#[must_use]
pub fn request_body(secret: &str, token: &str) -> String {
    serde_json::json!({ "secret": secret, "response": token }).to_string()
}

/// Whether a token from the page is worth sending to `siteverify` at all.
#[must_use]
pub fn plausible_token(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= MAX_TOKEN_LEN
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// The parts of the answer we read; others are ignored.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Answer {
    pub success: bool,
    #[serde(default)]
    pub hostname: String,
    #[serde(default)]
    pub action: String,
    #[serde(default, rename = "error-codes")]
    pub error_codes: Vec<String>,
}

/// Why a Turnstile answer mints no pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The answer wasn't JSON in Turnstile's shape.
    Unreadable,
    /// Turnstile said no, with its error codes.
    Failed(Vec<String>),
    /// Solved on another site.
    WrongHostname,
    /// Made for another action.
    WrongAction,
}

/// Reads a `siteverify` answer and checks it was solved on `site_host` for
/// the [`ACTION`].
///
/// # Errors
///
/// A [`Refusal`] saying why no pass may be minted.
pub fn check(answer: &str, site_host: &str) -> Result<(), Refusal> {
    let a: Answer = serde_json::from_str(answer).map_err(|_| Refusal::Unreadable)?;
    if !a.success {
        return Err(Refusal::Failed(a.error_codes));
    }
    if site_host.is_empty() || a.hostname != site_host {
        return Err(Refusal::WrongHostname);
    }
    if a.action != ACTION {
        return Err(Refusal::WrongAction);
    }
    Ok(())
}

/// A `siteverify` answer, shaped like Turnstile's, for tests.
#[must_use]
pub fn fake_answer(success: bool, hostname: &str, action: &str) -> String {
    let codes: &[&str] = if success {
        &[]
    } else {
        &["invalid-input-response"]
    };
    serde_json::json!({
        "success": success,
        "challenge_ts": "2026-12-13T19:42:10.000Z",
        "hostname": hostname,
        "error-codes": codes,
        "action": action,
        "cdata": "",
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SITE: &str = "bear-down.jimhillr.com";

    #[test]
    fn a_good_answer_for_the_site_and_action_passes() {
        assert_eq!(check(&fake_answer(true, SITE, ACTION), SITE), Ok(()));
    }

    #[test]
    fn a_failed_answer_keeps_its_codes() {
        assert_eq!(
            check(&fake_answer(false, SITE, ACTION), SITE),
            Err(Refusal::Failed(vec!["invalid-input-response".into()]))
        );
    }

    #[test]
    fn another_site_or_action_is_refused() {
        assert_eq!(
            check(&fake_answer(true, "evil.example", ACTION), SITE),
            Err(Refusal::WrongHostname)
        );
        assert_eq!(
            check(&fake_answer(true, SITE, "login"), SITE),
            Err(Refusal::WrongAction)
        );
        assert_eq!(
            check(&fake_answer(true, "", ACTION), ""),
            Err(Refusal::WrongHostname)
        );
    }

    #[test]
    fn junk_is_unreadable() {
        assert_eq!(check("<html>", SITE), Err(Refusal::Unreadable));
        assert_eq!(check("{}", SITE), Err(Refusal::Unreadable));
    }

    #[test]
    fn the_request_sends_no_address() -> Result<(), serde_json::Error> {
        let body: serde_json::Value = serde_json::from_str(&request_body("s", "t"))?;
        assert_eq!(body["secret"], "s");
        assert_eq!(body["response"], "t");
        assert!(body.get("remoteip").is_none());
        Ok(())
    }

    #[test]
    fn only_plausible_tokens_are_sent() {
        assert!(plausible_token("0.abc_DEF-123"));
        assert!(!plausible_token(""));
        assert!(!plausible_token("a b"));
        assert!(!plausible_token(&"a".repeat(2049)));
    }
}
