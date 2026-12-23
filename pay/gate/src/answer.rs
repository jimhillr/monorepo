//! The JSON bodies a gated API answers with.

use crate::pass::Pass;

/// The `403` body for a `site-only` endpoint called without a valid pass. The
/// same for every reason, so a caller learns nothing from it but where the
/// docs are.
#[must_use]
pub fn site_only(docs: &str) -> String {
    serde_json::json!({
        "error": "site_only",
        "message": "This endpoint answers only the product's own site.",
        "docs": docs,
    })
    .to_string()
}

/// The `503` body when the API can't mint passes (no Turnstile secret yet,
/// or Turnstile unreachable). The page then shows what it can without them.
#[must_use]
pub fn pass_unavailable() -> String {
    serde_json::json!({ "error": "pass_unavailable" }).to_string()
}

/// The body of a minted pass: the token and when it expires, so the page
/// asks for a new one about a minute before.
#[must_use]
pub fn pass(token: &str, pass: &Pass) -> String {
    serde_json::json!({ "pass": token, "expires_at": pass.exp }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_only_says_why_and_where() -> Result<(), serde_json::Error> {
        let v: serde_json::Value =
            serde_json::from_str(&site_only("https://bear-down.jimhillr.com/api"))?;
        assert_eq!(v["error"], "site_only");
        assert_eq!(v["docs"], "https://bear-down.jimhillr.com/api");
        Ok(())
    }

    #[test]
    fn a_pass_body_has_the_token_and_expiry() -> Result<(), serde_json::Error> {
        let p = Pass {
            v: 1,
            aud: "a".into(),
            scope: "site".into(),
            exp: 5,
            id: "0".repeat(32),
            cb: String::new(),
        };
        let v: serde_json::Value = serde_json::from_str(&pass("v1.x.y", &p))?;
        assert_eq!(v["pass"], "v1.x.y");
        assert_eq!(v["expires_at"], 5);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&pass_unavailable())?["error"],
            "pass_unavailable"
        );
        Ok(())
    }
}
