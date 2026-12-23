//! What each staff request means and the `product_db` queries and writes
//! it makes, with no Workers types, so `cargo test` runs it natively.
//!
//! - [`route`] reads a request: a 403 for anyone the product didn't say
//!   is staff, then a [`Query`] for a `GET` or a checked [`Action`] for a
//!   `POST`.
//! - [`feedback_list`] and [`inbox`] are the lists; [`FeedbackRow`] and
//!   [`InboxRow`] are their rows, which never hold a request's secret hash.
//! - [`act`] is the writes for an action on a request the Worker read
//!   first: an answer through `support::staff_reply`, a close through
//!   `support::close`.
//! - [`agent`] is the admin's Agent access page.

use feedback_model::{MAX_SUPPORT_BODY, State, utc_from_ms};
use feedback_worker::FEEDBACK;
use feedback_worker::support::{self, PAGE, RequestRow};
use product_db::{Op, Order, Select, Write};
use serde::Deserialize;

use crate::wire::{Action, FEEDBACK_PATH, FeedbackItem, Query, RequestItem, SUPPORT_PATH};

pub use feedback_worker::support::{ReplyRow, find_request, replies_of, thread};

pub mod agent;

/// What a staff request asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Staff {
    /// A list or one request.
    Read(Query),
    /// An answer or a close.
    Act(Action),
}

/// The words for anyone the product didn't say is staff. They name
/// nobody and say nothing about what is there.
pub const NOT_STAFF: &str = "only the people who answer support can see this";

/// Reads a staff request. `allowed` is the product's own answer to "is
/// this signed-in person staff?"; without it the answer is 403 whatever
/// else the request says. `query` is the URL's query without the `?`;
/// `content_type` the request's header.
///
/// # Errors
/// The status and words to answer with.
pub fn route(
    allowed: bool,
    method: &str,
    path: &str,
    query: &str,
    content_type: Option<&str>,
    body: &[u8],
) -> Result<Staff, (u16, &'static str)> {
    if !allowed {
        return Err((403, NOT_STAFF));
    }
    match (method, path) {
        ("GET", _) => Query::parse(path, query).map(Staff::Read),
        ("POST", SUPPORT_PATH) => {
            let body = json_body(query, content_type, body, MAX_SUPPORT_BODY)?;
            let action: Action =
                serde_json::from_str(body).map_err(|_| (400, "that isn't an action"))?;
            action
                .checked()
                .map(Staff::Act)
                .map_err(|words| (400, words))
        }
        (_, FEEDBACK_PATH) => Err((405, "use GET")),
        (_, SUPPORT_PATH) => Err((405, "use GET or POST")),
        _ => Err((404, "no such page")),
    }
}

/// The text of a `POST` that carries one JSON action of at most `max`
/// bytes and no query.
fn json_body<'a>(
    query: &str,
    content_type: Option<&str>,
    body: &'a [u8],
    max: usize,
) -> Result<&'a str, (u16, &'static str)> {
    if !query.is_empty() {
        return Err((400, "send the action in the body"));
    }
    let json = content_type.is_some_and(|t| {
        t.trim()
            .to_ascii_lowercase()
            .starts_with("application/json")
    });
    if !json {
        return Err((415, "send JSON"));
    }
    if body.len() > max {
        return Err((413, "it is too long"));
    }
    std::str::from_utf8(body).map_err(|_| (400, "it isn't text"))
}

/// Feedback, newest first, about `topic` only when given; at most
/// [`PAGE`] at once.
#[must_use]
pub fn feedback_list(topic: Option<&str>) -> Select {
    let select = Select::all(&FEEDBACK);
    let select = match topic {
        Some(topic) => select.filter("topic", Op::Eq, topic),
        None => select,
    };
    select.order_by("created_at", Order::Desc).limit(PAGE)
}

/// A piece of feedback as the database keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FeedbackRow {
    pub id: String,
    pub build: String,
    pub page: String,
    pub topic: String,
    pub rating: Option<i64>,
    pub note: Option<String>,
    pub created_at: i64,
}

impl FeedbackRow {
    /// As the inbox shows it.
    #[must_use]
    pub fn item(&self) -> FeedbackItem {
        FeedbackItem {
            id: self.id.clone(),
            at: utc_from_ms(self.created_at),
            build: self.build.clone(),
            page: self.page.clone(),
            topic: self.topic.clone(),
            rating: self.rating.and_then(|r| u8::try_from(r).ok()),
            note: self.note.clone(),
        }
    }
}

/// Requests in `state` (every state when `None`), most recently changed
/// first, without their secret's hash: `support::inbox`.
#[must_use]
pub fn inbox(state: Option<State>) -> Select {
    support::inbox(state)
}

/// A request as [`inbox`] reads it: every column but the secret's hash.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct InboxRow {
    pub id: String,
    pub build: String,
    pub page: String,
    pub subject: String,
    pub question: String,
    pub state: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub closed_at: Option<i64>,
}

impl InboxRow {
    /// As the inbox lists it.
    #[must_use]
    pub fn item(&self) -> RequestItem {
        RequestItem {
            id: self.id.clone(),
            subject: self.subject.clone(),
            page: self.page.clone(),
            question: self.question.clone(),
            state: State::parse(&self.state).unwrap_or(State::Open),
            asked_at: utc_from_ms(self.created_at),
            updated_at: utc_from_ms(self.updated_at),
        }
    }
}

/// The writes for `action` on `request`, which the Worker read first with
/// [`find_request`]. `reply_id` is a fresh random row id for an answer.
///
/// # Errors
/// `(404, ..)` when there is no such request, `(409, ..)` to answer a
/// closed one. Closing a closed request changes nothing and isn't an
/// error.
pub fn act(
    action: &Action,
    request: Option<&RequestRow>,
    reply_id: &str,
    now_ms: i64,
) -> Result<Vec<Write>, (u16, &'static str)> {
    let Some(request) = request else {
        return Err((404, "no such request"));
    };
    let closed = State::parse(&request.state) == Some(State::Closed);
    match action {
        Action::Answer { .. } if closed => Err((409, "that request is closed")),
        Action::Answer { id, text } => Ok(support::staff_reply(id, text, reply_id, now_ms)),
        Action::Close { .. } if closed => Ok(Vec::new()),
        Action::Close { id } => Ok(vec![support::close(id, now_ms).into()]),
    }
}

#[cfg(test)]
mod tests;
