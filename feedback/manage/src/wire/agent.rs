//! What the **Agent access** page and its route exchange (feedback
//! decision 0001 item 4), with the admin's access token as a bearer token.
//!
//! | Request | Answer |
//! | --- | --- |
//! | `GET` [`AGENT_PATH`], `?code=<code>` optional | an [`AccessPage`] |
//! | `POST` [`AGENT_PATH`], one [`AccessAction`] | [`Done`] |

use feedback_model::is_access_code;
use serde::{Deserialize, Serialize};

use super::Answer;

/// Agents' access to the feedback, for the product's admin only.
pub const AGENT_PATH: &str = "/api/manage/agent-access";

/// Where a request stands, as the admin sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// Waiting for Approve or Deny.
    Waiting,
    Approved,
    Denied,
    /// Nobody decided within 10 minutes.
    Expired,
}

/// What an agent asked for, and exactly what Approve would unlock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessRequest {
    pub code: String,
    /// The agent's own words: anyone can write them.
    pub reason: String,
    /// The kinds of feedback, as the product's ids.
    pub kinds: Vec<String>,
    /// UTC: it reads feedback sent since then.
    pub since: String,
    pub standing: Standing,
    /// UTC: when the code stops waiting.
    pub expires_at: String,
}

/// Access an agent has now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessGrant {
    pub code: String,
    pub reason: String,
    pub kinds: Vec<String>,
    /// UTC: it reads feedback sent since then.
    pub since: String,
    /// UTC: when it ends by itself.
    pub expires_at: String,
}

/// Everything the page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessPage {
    /// The request with the code asked for, if there is one.
    pub request: Option<AccessRequest>,
    /// Every live grant, newest first.
    pub grants: Vec<AccessGrant>,
}

/// What the admin does. Each names a request by its code; a grant has its
/// request's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum AccessAction {
    Approve { code: String },
    Deny { code: String },
    Revoke { code: String },
}

impl AccessAction {
    /// The request this acts on.
    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            AccessAction::Approve { code }
            | AccessAction::Deny { code }
            | AccessAction::Revoke { code } => code,
        }
    }

    /// The exact JSON to send.
    #[must_use]
    pub fn body(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// The action is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Done {
    pub code: String,
}

/// The path that reads the page, with the request for `code` when that is
/// shaped like one.
#[must_use]
pub fn agent_path(code: Option<&str>) -> String {
    match code.filter(|code| is_access_code(code)) {
        Some(code) => format!("{AGENT_PATH}?code={code}"),
        None => AGENT_PATH.to_owned(),
    }
}

/// Reads the code in a `GET`'s query (without the `?`).
///
/// # Errors
/// The status and words for any other key or value.
pub fn parse_code(query: &str) -> Result<Option<String>, (u16, &'static str)> {
    if query.is_empty() {
        return Ok(None);
    }
    match query.strip_prefix("code=") {
        Some(code) if is_access_code(code) => Ok(Some(code.to_owned())),
        _ => Err((400, "that isn't a code")),
    }
}

/// The sentence the admin reads when a request to [`AGENT_PATH`] didn't
/// work, or `None` when it did.
#[must_use]
pub fn access_problem<T>(answer: &Answer<T>) -> Option<String> {
    let words = match answer {
        Answer::Refused { status: 403, .. } => "Only this app's admin can see this.",
        Answer::Refused { status: 404, .. } => "That request is gone. Ask the agent for a new one.",
        Answer::Refused { status: 409, .. } => {
            "That request was already decided or ran out of time."
        }
        other => return other.problem(),
    };
    Some(words.to_owned())
}
