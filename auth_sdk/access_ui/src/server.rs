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
//! Only someone with `appoint` (an admin) gets anything but a 403, and
//! the 403 names nobody.

use auth_sdk_authz::access::{Access, AccessError, AccessStore};

use crate::wire::{
    ADMIN_RELATION, AccessPage, Action, Ask, CurrentEmail, EmailAsk, ErrorBody, HistoryLine,
    MyRequest, OwnerPage,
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
    if let Err(error) = access.may_appoint(actor).await {
        return Reply::refused(&error);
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
    match page::page(access, actor, now).await {
        Ok(page) => Reply::json(200, &page),
        // They took their own admin level away. It worked, so it is a 200
        // like any other change (an app may act on one), with nobody on it.
        Err(AccessError::Forbidden) => Reply::json(
            200,
            &AccessPage {
                no_longer_admin: true,
                ..AccessPage::default()
            },
        ),
        Err(error) => Reply::refused(&error),
    }
}

/// Answers one call to [`REQUEST_PATH`](crate::wire::REQUEST_PATH) for
/// `sub`, the signed-in person on the "no access" page. `GET` answers
/// their own [`MyRequest`]; `POST` with an [`Ask`] (or nothing) asks for
/// access and answers it after.
///
/// `email` is the verified email from their token (never from the
/// request), or `None` when the token has none; then nothing is recorded
/// and the page tells them to ask the admin directly, because the admin
/// approves people by that email. It is erased when the request is
/// answered.
pub async fn handle_request<S: AccessStore>(
    access: &Access<S>,
    sub: &str,
    email: Option<&str>,
    method: &str,
    body: &str,
    now: u64,
) -> Reply {
    match method {
        "GET" => {}
        "POST" => {
            let Some(email) = email else {
                return Reply::error(400, NO_EMAIL);
            };
            let ask = match body {
                "" => Ask::default(),
                _ => match serde_json::from_str::<Ask>(body) {
                    Ok(ask) => ask,
                    Err(_) => return Reply::error(400, "that isn't something this page can do"),
                },
            };
            match access.ask(sub, &ask.name, email, now).await {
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
        Ok(requested_at) => Reply::json(
            200,
            &MyRequest {
                requested_at,
                account_id: sub.to_owned(),
            },
        ),
        Err(error) => Reply::refused(&error),
    }
}

/// Answers one call to [`OWNER_PATH`](crate::wire::OWNER_PATH) for `sub`,
/// the signed-in person on the "no access" page: how the owner gets back in
/// when the app's admins can't (decision 0006 item 7). `GET` answers
/// whether they may; `POST` makes them an admin.
///
/// `owner` is the `AUTHZ_BOOTSTRAP_ADMIN` Worker secret and `email` the
/// verified email from their token, never from the request. Anyone else
/// hears only that they may not.
pub async fn handle_owner<S: AccessStore>(
    access: &Access<S>,
    owner: &str,
    sub: &str,
    email: Option<&str>,
    method: &str,
    now: u64,
) -> Reply {
    let may_become_admin = match method {
        "GET" => access.may_recover(owner, sub, email).await,
        "POST" => access.recover(owner, sub, email, now).await.map(|_| false),
        _ => return Reply::error(405, "use GET or POST"),
    };
    match may_become_admin {
        Ok(may_become_admin) => Reply::json(200, &OwnerPage { may_become_admin }),
        Err(error) => Reply::refused(&error),
    }
}

/// Answers one call to [`EMAIL_PATH`](crate::wire::EMAIL_PATH) for `actor`:
/// the email someone with a level signs in with now. `find` looks it up by
/// account ID (the account service's `Account::email_of`): `None` is no
/// confirmed one. It runs only for an admin, about someone on their page,
/// and nothing here keeps the answer.
pub async fn handle_email<S, E>(
    access: &Access<S>,
    actor: &str,
    method: &str,
    body: &str,
    find: impl AsyncFnOnce(&str) -> Result<Option<String>, E>,
) -> Reply
where
    S: AccessStore,
{
    let people = match access.appointments(actor).await {
        Ok(people) => people,
        Err(error) => return Reply::refused(&error),
    };
    if method != "POST" {
        return Reply::error(405, "use POST");
    }
    let Ok(ask) = serde_json::from_str::<EmailAsk>(body) else {
        return Reply::error(400, "that isn't something this page can do");
    };
    if !people.iter().any(|p| p.sub == ask.sub) {
        return Reply::error(400, "they no longer have access; reload the page");
    }
    match find(&ask.sub).await {
        Ok(email) => Reply::json(200, &CurrentEmail { email }),
        Err(_) => Reply::error(503, NO_LOOKUP),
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

/// Changes to who is an admin in the last 14 days, newest first, for the
/// notice every admin sees wherever they are in the app
/// (`ui::AdminChangesNotice`). Empty for
/// anyone who may not appoint, when the store can't be read, and in an app
/// whose admin is set in the repo. Put it in the app's own "who am I"
/// answer, beside [`waiting`].
pub async fn admin_changes<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    now: u64,
) -> Vec<HistoryLine> {
    page::admin_changes(access, actor, now)
        .await
        .unwrap_or_default()
}

/// What **Show current email** says when the lookup didn't work.
pub const NO_LOOKUP: &str = "their email couldn't be looked up; try again in a few minutes";

/// What the "no access" page says when the sign-in carried no verified
/// email to ask with.
pub const NO_EMAIL: &str = "your sign-in has no verified email, so the admin couldn't tell who is asking; ask the admin directly";

/// What it says to someone who has access already.
pub const HAS_ACCESS: &str = "you already have access; reload the page";

/// What the page says when there is no request to approve. Approving
/// needs one, so nobody is appointed by an ID typed or pasted in.
pub const NO_REQUEST: &str = "there's no request from them to approve; it may have been declined, approved already, or be more than 30 days old";

/// What the page says when `admin` is sent as an ordinary level: making
/// an admin has its own action, which the page always confirms first.
pub const USE_MAKE_ADMIN: &str =
    "making someone an admin has its own button, which asks you to confirm";

async fn act<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    action: &Action,
    now: u64,
) -> Result<(), Reply> {
    let reason = action.reason();
    let refused = |error: AccessError| Reply::refused(&error);
    if let Action::Approve { relation, .. } | Action::ChangeLevel { relation, .. } = action
        && relation == ADMIN_RELATION
    {
        return Err(Reply::error(400, USE_MAKE_ADMIN));
    }
    match action {
        Action::Approve {
            sub,
            relation,
            label,
        } => {
            has_asked(access, actor, sub).await?;
            access
                .appoint(actor, sub, relation, label, reason, now)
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
        Action::MakeAdmin { sub, label } => {
            make_admin(access, actor, sub, label, reason, now).await?;
        }
        Action::SetLabel { sub, label } => {
            access.set_label(actor, sub, label).await.map_err(refused)?;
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

/// Refuses unless `sub` has a request to approve.
async fn has_asked<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    sub: &str,
) -> Result<(), Reply> {
    let requests = access.requests(actor).await;
    let requests = requests.map_err(|error| Reply::refused(&error))?;
    if requests.iter().any(|r| r.sub == sub) {
        return Ok(());
    }
    Err(Reply::error(400, NO_REQUEST))
}

/// Makes someone with a level, or with a waiting request, an admin.
async fn make_admin<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    sub: &str,
    label: &str,
    reason: &str,
    now: u64,
) -> Result<(), Reply> {
    let refused = |error: AccessError| Reply::refused(&error);
    let people = access.appointments(actor).await.map_err(refused)?;
    let done = if people.iter().any(|p| p.sub == sub) {
        access
            .change_level(actor, sub, ADMIN_RELATION, reason, now)
            .await
    } else {
        has_asked(access, actor, sub).await?;
        access
            .appoint(actor, sub, ADMIN_RELATION, label, reason, now)
            .await
    };
    done.map(|_| ()).map_err(refused)
}

mod flags;
mod page;
pub use flags::{PICK_FROM_LIST, active_persona, handle_flags, handle_personas};

#[cfg(test)]
mod admin_tests;
#[cfg(test)]
mod tests;
