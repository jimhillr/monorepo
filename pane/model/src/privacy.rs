//! Requests sent to privacy@jimhillr.com, as pane shows them: human tasks
//! with a due date (design_system decision 0005). The privacy inbox Worker
//! keeps them; pane's Worker reads and closes them over Workers RPC and
//! serves them only to a signed-in person at [`REQUESTS_URL`]. Not part of
//! the read-only `/api/v1` API: the requests hold personal data, so
//! agents never read them.

use serde::{Deserialize, Serialize};

/// `GET` lists the open requests; `POST <REQUESTS_URL>/<id>/close` with
/// [`CloseBody`] closes one.
pub const REQUESTS_URL: &str = "/api/privacy/requests";

/// One open request, as the inbox's `open_requests()` writes it
/// (`design_system/privacy_inbox/src/store.rs` `OpenRequest`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacyRequest {
    pub id: String,
    /// `YYYY-MM-DD`, UTC.
    pub received: String,
    /// `YYYY-MM-DD`, UTC: 30 days after it came.
    pub due: String,
    /// Whole days until due; negative once late.
    pub days_left: i64,
    /// Who to answer: the envelope sender.
    pub reply_to: String,
    /// The `From` header, `Name <address>` or the address.
    pub from: String,
    pub subject: String,
    /// The start of the text, at most 2,000 characters.
    pub text: String,
    pub raw_size: u64,
    /// What the automatic answer did, in words.
    pub auto_answer: String,
}

/// How a request is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Close {
    /// Answered: kept two years, then erased.
    Answered,
    /// Spam or not a request: erased now.
    Spam,
}

impl Close {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Answered => "answered",
            Self::Spam => "spam",
        }
    }
}

/// The body of a close.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseBody {
    pub how: Close,
}

/// What a route under [`REQUESTS_URL`] asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target<'a> {
    /// The list.
    List,
    /// Close one, by its ID.
    Close(&'a str),
}

/// Whether `id` looks like an inbox request ID (`<hex>-<8 hex>`).
#[must_use]
pub fn valid_id(id: &str) -> bool {
    let mut parts = id.split('-');
    let (Some(a), Some(b), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    (1..=16).contains(&a.len())
        && b.len() == 8
        && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_hexdigit())
}

/// The route `path` names, or `None` when it isn't a privacy route.
#[must_use]
pub fn target(path: &str) -> Option<Target<'_>> {
    let rest = path.strip_prefix(REQUESTS_URL)?;
    if rest.is_empty() {
        return Some(Target::List);
    }
    let id = rest.strip_prefix('/')?.strip_suffix("/close")?;
    valid_id(id).then_some(Target::Close(id))
}

/// Whether the Access actor is a person (an email), not a service token
/// (whose actor is its client ID): only people read privacy requests.
#[must_use]
pub fn is_person(actor: &str) -> bool {
    let a = actor.trim();
    a.contains('@') && !a.starts_with('@') && !a.ends_with('@')
}

/// "Due in 29 days", "Due today", "1 day late".
#[must_use]
pub fn due_label(days_left: i64) -> String {
    match days_left {
        0 => "Due today".to_string(),
        1 => "Due tomorrow".to_string(),
        d if d > 1 => format!("Due in {d} days"),
        -1 => "1 day late".to_string(),
        d => format!("{} days late", -d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_are_the_list_or_one_close() {
        assert_eq!(target("/api/privacy/requests"), Some(Target::List));
        assert_eq!(
            target("/api/privacy/requests/19b49f0e2f8-1a2b3c4d/close"),
            Some(Target::Close("19b49f0e2f8-1a2b3c4d"))
        );
        for bad in [
            "/api/privacy/requests/",
            "/api/privacy/requests/x/close",
            "/api/privacy/requests/19b49f0e2f8-1a2b3c4d",
            "/api/privacy/requests/../close",
            "/api/privacy/requestsx",
            "/api/v1/checks",
        ] {
            assert_eq!(target(bad), None, "{bad}");
        }
    }

    #[test]
    fn only_people_read_requests() {
        assert!(is_person("jim@example.com"));
        for bad in ["", "abc123.access", "@", "a@"] {
            assert!(!is_person(bad), "{bad}");
        }
    }

    #[test]
    fn due_labels_count_down_then_up() {
        assert_eq!(due_label(29), "Due in 29 days");
        assert_eq!(due_label(1), "Due tomorrow");
        assert_eq!(due_label(0), "Due today");
        assert_eq!(due_label(-1), "1 day late");
        assert_eq!(due_label(-3), "3 days late");
    }

    #[test]
    fn requests_read_the_inbox_json() -> Result<(), serde_json::Error> {
        let json = r#"[{"id":"x-12345678","received":"2026-12-23","due":"2027-01-22","days_left":29,
            "reply_to":"ana@example.com","from":"Ana <ana@example.com>","subject":"Delete",
            "text":"please","raw_size":300,"auto_answer":"sent at once"}]"#;
        let list: Vec<PrivacyRequest> = serde_json::from_str(json)?;
        assert_eq!(list[0].days_left, 29);
        let body: CloseBody = serde_json::from_str(r#"{"how":"spam"}"#)?;
        assert_eq!(body.how, Close::Spam);
        assert!(serde_json::from_str::<CloseBody>(r#"{"how":"delete"}"#).is_err());
        Ok(())
    }
}
