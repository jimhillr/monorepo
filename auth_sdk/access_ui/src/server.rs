//! The management Worker's half: [`handle`] answers [`PATH`](crate::wire::PATH)
//! from `auth_sdk_authz`'s appointments logic, behind the `server` feature.
//! It has no Workers code, so `cargo test` runs it on the memory store, and
//! a Worker only passes in the method, the body and who is asking:
//!
//! ```ignore
//! // After auth_sdk_token_check verified the access token:
//! let reply = auth_sdk_access_ui::server::handle(&access, &user.sub, method, &body, now).await;
//! Response::from_body(reply.body)?.with_status(reply.status)
//! ```
//!
//! Only someone with `appoint` (the admin) gets anything but a 403, and
//! the 403 names nobody.

use std::collections::HashMap;

use auth_sdk_authz::access::{Access, AccessError, AccessStore, HistoryEntry};
use auth_sdk_authz::levels::APPOINT;

use crate::wire::{
    ADMIN, AccessPage, Action, ErrorBody, GONE, HistoryLine, LevelView, MyRequest, PersonView,
    RequestView, history_text,
};

/// An answer, before the Worker turns it into a response. The body is
/// always JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub body: String,
}

impl Reply {
    pub(crate) fn json<T: serde::Serialize>(status: u16, value: &T) -> Self {
        match serde_json::to_string(value) {
            Ok(body) => Self { status, body },
            Err(_) => Self::error(500, "the answer couldn't be written"),
        }
    }

    pub(crate) fn error(status: u16, message: &str) -> Self {
        let body = ErrorBody {
            error: message.to_owned(),
        };
        Self {
            status,
            body: serde_json::to_string(&body).unwrap_or_else(|_| "{}".to_owned()),
        }
    }

    fn refused(error: &AccessError) -> Self {
        let status = match error {
            AccessError::Forbidden => 403,
            AccessError::Store(_) => 503,
            _ => 400,
        };
        match error {
            // The store's own message can name a table; the admin only
            // needs to know to try again.
            AccessError::Store(_) => Self::error(
                status,
                "the access list couldn't be read or changed; nothing was changed, try again in a minute",
            ),
            _ => Self::error(status, &error.to_string()),
        }
    }
}

/// Answers one call to the access route for `actor` (the `sub` of a token
/// the Worker already verified). `GET` lists; `POST` with an [`Action`]
/// changes one thing and lists again. `now` is seconds since the Unix
/// epoch.
pub async fn handle<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    method: &str,
    body: &str,
    now: u64,
) -> Reply {
    // Nothing is read, parsed or changed for someone who may not appoint.
    if !matches!(access.check(actor, APPOINT).await, Ok(true)) {
        return Reply::refused(&AccessError::Forbidden);
    }
    let done = match method {
        "GET" => Ok(()),
        "POST" => match serde_json::from_str::<Action>(body) {
            Ok(action) => act(access, actor, &action, now).await,
            Err(_) => return Reply::error(400, "that isn't something this page can do"),
        },
        _ => return Reply::error(405, "use GET or POST"),
    };
    if let Err(reply) = done {
        return reply;
    }
    match page(access, actor, now).await {
        Ok(page) => Reply::json(200, &page),
        Err(error) => Reply::refused(&error),
    }
}

/// Records that `sub` opened the management app, so an appointee's row
/// keeps their current email. It records no request: someone without
/// access asks by pressing "Request access" ([`handle_request`]).
///
/// `email` must come from a token the Worker verified, never from a
/// request body or query.
///
/// # Errors
///
/// [`AccessError::Store`].
pub async fn signed_in<S: AccessStore>(
    access: &Access<S>,
    sub: &str,
    email: &str,
) -> Result<(), AccessError> {
    access.signed_in(sub, email).await
}

/// Answers one call to [`REQUEST_PATH`](crate::wire::REQUEST_PATH) for
/// `sub`, the signed-in person on the "no access" page. `GET` answers
/// their own [`MyRequest`]; `POST` asks for access and answers it after.
///
/// `email` is the verified email from their token (never from the
/// request), or `None` when the token has none; then nothing is recorded
/// and the page tells them to ask the admin directly, because the admin
/// approves people by that email.
pub async fn handle_request<S: AccessStore>(
    access: &Access<S>,
    sub: &str,
    email: Option<&str>,
    method: &str,
    now: u64,
) -> Reply {
    match method {
        "GET" => {}
        "POST" => {
            let Some(email) = email else {
                return Reply::error(400, NO_EMAIL);
            };
            match access.ask(sub, email, now).await {
                Ok(()) => {}
                Err(AccessError::IsAdmin | AccessError::AlreadyAppointed) => {
                    return Reply::error(409, HAS_ACCESS);
                }
                Err(error) => return Reply::refused(&error),
            }
        }
        _ => return Reply::error(405, "use GET or POST"),
    }
    match access.my_request(sub, now).await {
        Ok(requested_at) => Reply::json(200, &MyRequest { requested_at }),
        Err(error) => Reply::refused(&error),
    }
}

/// How many people are asking for access, for the admin's notice and tab
/// ([`people_tab`](crate::wire::people_tab),
/// [`waiting_text`](crate::wire::waiting_text)); `None` for anyone who may
/// not appoint, or when the store can't be read (the notice just doesn't
/// show). Put it in the app's own "who am I" answer, for the admin only.
pub async fn waiting<S: AccessStore>(access: &Access<S>, actor: &str, now: u64) -> Option<usize> {
    access.waiting(actor, now).await.ok()
}

/// What the "no access" page says when the sign-in carried no verified
/// email to ask with.
pub const NO_EMAIL: &str = "your sign-in has no verified email, so the admin couldn't tell who is asking; ask the admin directly";

/// What it says to someone who has access already.
pub const HAS_ACCESS: &str = "you already have access; reload the page";

/// What the page says when there is no request to approve. Approving
/// needs one, so nobody is appointed by an ID typed or pasted in.
pub const NO_REQUEST: &str = "there's no request from them to approve; it may have been declined, approved already, or be more than 30 days old";

async fn act<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    action: &Action,
    now: u64,
) -> Result<(), Reply> {
    let reason = action.reason();
    let refused = |error: AccessError| Reply::refused(&error);
    match action {
        Action::Approve { sub, relation } => {
            let requests = access.requests(actor).await.map_err(refused)?;
            let Some(request) = requests.iter().find(|r| &r.sub == sub) else {
                return Err(Reply::error(400, NO_REQUEST));
            };
            access
                .appoint(actor, sub, relation, &request.email, reason, now)
                .await
                .map_err(refused)?;
        }
        Action::Decline { sub } => access.decline(actor, sub).await.map_err(refused)?,
        Action::ChangeLevel { sub, relation } => {
            access
                .change_level(actor, sub, relation, reason, now)
                .await
                .map_err(refused)?;
        }
        Action::Remove { sub } => {
            access
                .remove(actor, sub, reason, now)
                .await
                .map_err(refused)?;
        }
    }
    Ok(())
}

async fn page<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    now: u64,
) -> Result<AccessPage, AccessError> {
    access.prune_requests(now).await?;
    let requests = access.requests(actor).await?;
    let people = access.appointments(actor).await?;
    let history = access.history(actor).await?;

    let levels: Vec<LevelView> = access
        .levels()
        .appointable()
        .iter()
        .map(|l| LevelView {
            relation: l.relation.clone(),
            name: l.name.clone(),
            description: l.description.clone(),
        })
        .collect();
    let level_name = |relation: &str| {
        levels
            .iter()
            .find(|l| l.relation == relation)
            .map_or_else(|| relation.to_owned(), |l| l.name.clone())
    };
    let emails: HashMap<&str, &str> = people
        .iter()
        .map(|p| (p.sub.as_str(), p.email.as_str()))
        .chain(requests.iter().map(|r| (r.sub.as_str(), r.email.as_str())))
        .collect();
    let name = |sub: &str| {
        if access.is_admin(sub) {
            ADMIN.to_owned()
        } else {
            emails
                .get(sub)
                .map_or_else(|| GONE.to_owned(), |e| (*e).to_owned())
        }
    };
    let line = |entry: &HistoryEntry| HistoryLine {
        id: entry.id,
        at: entry.at,
        text: history_text(
            &name(&entry.actor_sub),
            &name(&entry.sub),
            entry.level_before.as_deref().map(level_name).as_deref(),
            entry.level_after.as_deref().map(level_name).as_deref(),
        ),
    };

    Ok(AccessPage {
        requests: requests
            .iter()
            .map(|r| RequestView {
                sub: r.sub.clone(),
                email: r.email.clone(),
                requested_at: r.requested_at,
                note: String::new(),
            })
            .collect(),
        people: people
            .iter()
            .map(|p| PersonView {
                sub: p.sub.clone(),
                email: p.email.clone(),
                relation: p.relation.clone(),
                appointed_at: p.appointed_at,
            })
            .collect(),
        history: history.iter().rev().map(line).collect(),
        levels,
    })
}

mod flags;
pub use flags::{PICK_FROM_LIST, active_persona, handle_flags, handle_personas};

#[cfg(test)]
mod tests;
