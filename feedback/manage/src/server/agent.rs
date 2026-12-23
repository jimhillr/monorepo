//! What each request from the **Agent access** page means. The queries and
//! writes are `feedback_worker::agent`'s.

use feedback_model::{MAX_ACCESS_BODY, is_access_code, utc_from_ms};
use feedback_worker::agent::{self, Decision, RequestRow};
use serde::Deserialize;

use super::json_body;
use crate::wire::agent::{
    AGENT_PATH, AccessAction, AccessGrant, AccessRequest, Standing, parse_code,
};

/// The words for anyone the product didn't say is its admin.
pub const NOT_ADMIN: &str = "only the admin can see this";

/// The words for a request nobody can decide any more.
pub const DECIDED: (u16, &str) = (409, "that request was decided or ran out of time");

/// What a request from the page asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Admin {
    /// The page, with the request for this code.
    Read(Option<String>),
    /// Approve, Deny or Revoke.
    Act(AccessAction),
}

/// Reads a request from the page. `admin` is the product's own answer to
/// "is this signed-in person the admin?"; without it the answer is 403
/// whatever else the request says.
///
/// # Errors
/// The status and words to answer with.
pub fn route(
    admin: bool,
    method: &str,
    path: &str,
    query: &str,
    content_type: Option<&str>,
    body: &[u8],
) -> Result<Admin, (u16, &'static str)> {
    if !admin {
        return Err((403, NOT_ADMIN));
    }
    if path != AGENT_PATH {
        return Err((404, "no such page"));
    }
    match method {
        "GET" => parse_code(query).map(Admin::Read),
        "POST" => {
            let body = json_body(query, content_type, body, MAX_ACCESS_BODY)?;
            let action: AccessAction =
                serde_json::from_str(body).map_err(|_| (400, "that isn't an action"))?;
            if is_access_code(action.code()) {
                Ok(Admin::Act(action))
            } else {
                Err((400, "that isn't a code"))
            }
        }
        _ => Err((405, "use GET or POST")),
    }
}

/// Whether the admin can still decide `request`, read first with
/// `agent::find_request`.
///
/// # Errors
/// `(404, ..)` when there is none, [`DECIDED`] when it is too late.
pub fn decidable(request: Option<&RequestRow>, now_ms: i64) -> Result<(), (u16, &'static str)> {
    match request {
        None => Err((404, "no such request")),
        Some(request) if request.is_waiting(now_ms) => Ok(()),
        Some(_) => Err(DECIDED),
    }
}

/// A request as the page shows it.
#[must_use]
pub fn shown(request: &RequestRow, now_ms: i64) -> AccessRequest {
    let standing = if request.is(Decision::Approved) {
        Standing::Approved
    } else if request.is(Decision::Denied) {
        Standing::Denied
    } else if request.is_waiting(now_ms) {
        Standing::Waiting
    } else {
        Standing::Expired
    };
    AccessRequest {
        code: request.code.clone(),
        reason: request.reason.clone(),
        kinds: agent::kinds_of(&request.kinds),
        since: utc_from_ms(request.since),
        standing,
        expires_at: utc_from_ms(request.expires_at),
    }
}

/// A grant as `agent::live_grants` reads it: never its token's hash.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LiveRow {
    pub code: String,
    pub reason: String,
    pub kinds: String,
    pub since: i64,
    pub approved_at: i64,
    pub expires_at: i64,
}

impl LiveRow {
    /// As the page lists it.
    #[must_use]
    pub fn item(&self) -> AccessGrant {
        AccessGrant {
            code: self.code.clone(),
            reason: self.reason.clone(),
            kinds: agent::kinds_of(&self.kinds),
            since: utc_from_ms(self.since),
            expires_at: utc_from_ms(self.expires_at),
        }
    }
}

#[cfg(test)]
mod tests;
