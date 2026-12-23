//! Support requests (FDBK-010, option A in the
//! [plan](../../../standards/docs/plans/2026-11-user-feedback.md#support-requests-and-the-private-link)):
//! a person asks without giving contact details and reads the answer on a
//! private link only they hold.
//!
//! - [`check_ask`] and [`check_link`] decide what to do with a request to
//!   [`ASK_PATH`], [`READ_PATH`] or [`REPLY_PATH`], with no Workers types.
//! - [`SUPPORT_REQUESTS`] and [`SUPPORT_REPLIES`] are the tables, in the
//!   product's own database. A request keeps a SHA-256 hash of its random
//!   128-bit secret, never the secret ([`hash_secret`]).
//! - The private link reads and replies with the secret in the request
//!   body ([`LinkBody`]); a wrong secret and a missing request answer the
//!   same 404.
//! - [`staff_reply`], [`close`] and [`inbox`] are what the product's
//!   management app calls; [`close_stale`], [`expired`] and
//!   [`delete_request`] are the retention sweep.

use feedback_model::{
    CLOSE_AFTER_MS, DELETE_AFTER_MS, From, LinkBody, MAX_SUPPORT_BODY, State, SupportReply,
    SupportRequest, SupportThread, utc_from_ms,
};
use product_db::{Column, Delete, Index, Insert, Kind, Op, Order, Select, Table, Update, Write};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{front_door, is_synthetic};

/// Where a product mounts the route that keeps a new request.
pub const ASK_PATH: &str = "/api/support";

/// Reads a request and its replies from the private link.
pub const READ_PATH: &str = "/api/support/read";

/// Adds the person's reply from the private link.
pub const REPLY_PATH: &str = "/api/support/reply";

/// The most requests the inbox lists at once, and the most the sweep
/// deletes in one run.
pub const PAGE: u32 = 100;

/// What a product tells the support routes about itself.
#[derive(Debug, Clone, Copy)]
pub struct SupportConfig {
    /// The product's own name; a request naming another product is
    /// refused (FDBK-011).
    pub product: &'static str,
    /// The product's subjects for "What do you need help with?".
    pub subjects: &'static [&'static str],
    /// The name of the product's own rate-limit binding in its
    /// `wrangler.toml` (the feedback route's binding can be shared).
    pub limiter: &'static str,
}

/// Requests people sent, in the product's own database.
pub static SUPPORT_REQUESTS: Table = Table {
    name: "support_requests",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("secret_hash", Kind::Text),
        Column::new("build", Kind::Text),
        Column::new("page", Kind::Text),
        Column::new("subject", Kind::Text),
        Column::new("question", Kind::Text),
        Column::new("state", Kind::Text),
        Column::new("created_at", Kind::Integer),
        Column::new("updated_at", Kind::Integer),
        Column::optional("closed_at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[
        Index {
            name: "support_requests_by_state",
            columns: &["state", "updated_at"],
        },
        Index {
            name: "support_requests_by_closed",
            columns: &["closed_at"],
        },
    ],
};

/// Replies on requests, from staff or from the person.
pub static SUPPORT_REPLIES: Table = Table {
    name: "support_replies",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("request", Kind::Text),
        Column::new("author", Kind::Text),
        Column::new("text", Kind::Text),
        Column::new("created_at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "support_replies_by_request",
        columns: &["request", "created_at"],
    }],
};

/// The SQL a product commits as a D1 migration for both tables.
///
/// # Errors
/// Never for these tables; the type is `product_db`'s.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&SUPPORT_REQUESTS, &SUPPORT_REPLIES])
}

/// What to do with a request to one of the support routes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Support<T> {
    /// Answer with this status and short text, and keep nothing.
    Refuse { status: u16, message: String },
    /// Valid synthetic traffic: answer 202 and keep or read nothing.
    Drop,
    /// Rate-limit, then act on it.
    Act(T),
}

impl<T> Support<T> {
    fn refuse(status: u16, message: &str) -> Self {
        Support::Refuse {
            status,
            message: message.to_owned(),
        }
    }
}

/// Decides what to do with a request to [`ASK_PATH`]: a same-origin
/// `POST` of a [`SupportRequest`] for this product.
#[must_use]
pub fn check_ask(
    config: &SupportConfig,
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    body: &[u8],
) -> Support<SupportRequest> {
    let body = match front_door(method, origin, &header, body, MAX_SUPPORT_BODY) {
        Ok(body) => body,
        Err((status, message)) => return Support::refuse(status, message),
    };
    let request = match SupportRequest::parse(body, config.subjects) {
        Ok(request) => request,
        Err(error) => return Support::refuse(400, &error.to_string()),
    };
    if request.product != config.product {
        return Support::refuse(400, "the request is for another product");
    }
    if is_synthetic(&header) {
        return Support::Drop;
    }
    Support::Act(request)
}

/// Decides what to do with a request to [`READ_PATH`] (no `text`) or
/// [`REPLY_PATH`] (a `text`).
#[must_use]
pub fn check_link(
    path: &str,
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    body: &[u8],
) -> Support<LinkBody> {
    let body = match front_door(method, origin, &header, body, MAX_SUPPORT_BODY) {
        Ok(body) => body,
        Err((status, message)) => return Support::refuse(status, message),
    };
    let link = match LinkBody::parse(body) {
        Ok(link) => link,
        Err(error) => return Support::refuse(400, &error.to_string()),
    };
    match (path, link.text.is_some()) {
        (READ_PATH, false) | (REPLY_PATH, true) => {}
        (READ_PATH, true) => return Support::refuse(400, "reading sends no text"),
        (REPLY_PATH, false) => return Support::refuse(400, "a reply needs text"),
        _ => return Support::refuse(404, "no such route"),
    }
    if is_synthetic(&header) {
        return Support::Drop;
    }
    Support::Act(link)
}

/// The SHA-256 of a request's secret, as 64 lowercase hex characters: the
/// only form of the secret that is kept.
#[must_use]
pub fn hash_secret(secret: &str) -> String {
    use std::fmt::Write as _;
    Sha256::digest(secret.as_bytes())
        .iter()
        .fold(String::with_capacity(64), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

/// Whether `secret` is the one whose hash is `stored`, compared in time
/// that doesn't depend on where they differ.
#[must_use]
pub fn secret_matches(stored: &str, secret: &str) -> bool {
    let given = hash_secret(secret);
    stored.len() == given.len()
        && stored
            .bytes()
            .zip(given.bytes())
            .fold(0u8, |diff, (a, b)| diff | (a ^ b))
            == 0
}

/// The row a kept request becomes, with its random `id`, the hash of its
/// random secret and the time it arrived. No IP address, cookie or id of
/// the person is stored (FDBK-003).
#[must_use]
pub fn ask_insert(request: &SupportRequest, id: &str, secret_hash: &str, now_ms: i64) -> Insert {
    Insert::row(&SUPPORT_REQUESTS)
        .value("id", id)
        .value("secret_hash", secret_hash)
        .value("build", request.build.as_str())
        .value("page", request.page.as_str())
        .value("subject", request.subject.as_str())
        .value("question", request.question.as_str())
        .value("state", State::Open.as_str())
        .value("created_at", now_ms)
        .value("updated_at", now_ms)
}

/// A request as the database keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RequestRow {
    pub id: String,
    pub secret_hash: String,
    pub build: String,
    pub page: String,
    pub subject: String,
    pub question: String,
    pub state: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub closed_at: Option<i64>,
}

/// A reply as the database keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReplyRow {
    pub id: String,
    pub request: String,
    pub author: String,
    pub text: String,
    pub created_at: i64,
}

/// The request with `id`.
#[must_use]
pub fn find_request(id: &str) -> Select {
    Select::all(&SUPPORT_REQUESTS)
        .filter("id", Op::Eq, id)
        .limit(1)
}

/// The replies on request `id`, oldest first.
#[must_use]
pub fn replies_of(id: &str) -> Select {
    Select::all(&SUPPORT_REPLIES)
        .filter("request", Op::Eq, id)
        .order_by("created_at", Order::Asc)
}

/// The request and replies as the private link and the inbox show them.
#[must_use]
pub fn thread(request: &RequestRow, replies: &[ReplyRow]) -> SupportThread {
    SupportThread {
        id: request.id.clone(),
        subject: request.subject.clone(),
        page: request.page.clone(),
        question: request.question.clone(),
        asked_at: utc_from_ms(request.created_at),
        state: State::parse(&request.state).unwrap_or(State::Open),
        replies: replies
            .iter()
            .map(|reply| SupportReply {
                request: reply.request.clone(),
                at: utc_from_ms(reply.created_at),
                from: if reply.author == "staff" {
                    From::Staff
                } else {
                    From::User
                },
                text: reply.text.clone(),
            })
            .collect(),
    }
}

/// The writes for the person's reply on `request`: the reply, and the
/// request back to [`State::Open`] for staff to answer.
///
/// # Errors
/// `(409, words)` when the request is closed.
pub fn user_reply(
    request: &RequestRow,
    text: &str,
    reply_id: &str,
    now_ms: i64,
) -> Result<Vec<Write>, (u16, &'static str)> {
    if State::parse(&request.state) == Some(State::Closed) {
        return Err((409, "this request is closed; please ask a new question"));
    }
    Ok(reply_writes(
        &request.id,
        From::User,
        text,
        reply_id,
        now_ms,
    ))
}

/// The writes for a staff answer on request `id` from the management app:
/// the reply, and the request to [`State::Answered`]. A closed request is
/// left closed.
#[must_use]
pub fn staff_reply(id: &str, text: &str, reply_id: &str, now_ms: i64) -> Vec<Write> {
    reply_writes(id, From::Staff, text, reply_id, now_ms)
}

fn reply_writes(id: &str, from: From, text: &str, reply_id: &str, now_ms: i64) -> Vec<Write> {
    let (author, state) = match from {
        From::Staff => ("staff", State::Answered),
        From::User => ("user", State::Open),
    };
    vec![
        Insert::row(&SUPPORT_REPLIES)
            .value("id", reply_id)
            .value("request", id)
            .value("author", author)
            .value("text", text)
            .value("created_at", now_ms)
            .into(),
        Update::rows(&SUPPORT_REQUESTS)
            .set("state", state.as_str())
            .set("updated_at", now_ms)
            .filter("id", Op::Eq, id)
            .filter("state", Op::Ne, State::Closed.as_str())
            .into(),
    ]
}

/// Closes request `id` now, from the management app.
#[must_use]
pub fn close(id: &str, now_ms: i64) -> Update {
    Update::rows(&SUPPORT_REQUESTS)
        .set("state", State::Closed.as_str())
        .set("updated_at", now_ms)
        .set("closed_at", now_ms)
        .filter("id", Op::Eq, id)
        .filter("state", Op::Ne, State::Closed.as_str())
}

/// The management app's inbox: requests in `state` (every state when
/// `None`), most recently changed first, without their secret's hash.
#[must_use]
pub fn inbox(state: Option<State>) -> Select {
    let select = Select::all(&SUPPORT_REQUESTS).columns(&[
        "id",
        "build",
        "page",
        "subject",
        "question",
        "state",
        "created_at",
        "updated_at",
        "closed_at",
    ]);
    let select = match state {
        Some(state) => select.filter("state", Op::Eq, state.as_str()),
        None => select,
    };
    select.order_by("updated_at", Order::Desc).limit(PAGE)
}

/// Retention: closes every answered request with no reply from the person
/// for [`CLOSE_AFTER_MS`].
#[must_use]
pub fn close_stale(now_ms: i64) -> Update {
    Update::rows(&SUPPORT_REQUESTS)
        .set("state", State::Closed.as_str())
        .set("closed_at", now_ms)
        .filter("state", Op::Eq, State::Answered.as_str())
        .filter("updated_at", Op::Lt, now_ms - CLOSE_AFTER_MS)
}

/// Retention: up to [`PAGE`] requests closed more than
/// [`DELETE_AFTER_MS`] ago, by id.
#[must_use]
pub fn expired(now_ms: i64) -> Select {
    Select::all(&SUPPORT_REQUESTS)
        .columns(&["id"])
        .filter("state", Op::Eq, State::Closed.as_str())
        .filter("closed_at", Op::Lt, now_ms - DELETE_AFTER_MS)
        .limit(PAGE)
}

/// Retention: deletes request `id` and every reply on it.
#[must_use]
pub fn delete_request(id: &str) -> Vec<Write> {
    vec![
        Delete::rows(&SUPPORT_REPLIES)
            .filter("request", Op::Eq, id)
            .into(),
        Delete::rows(&SUPPORT_REQUESTS)
            .filter("id", Op::Eq, id)
            .into(),
    ]
}

/// A request id, from [`expired`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct IdRow {
    pub id: String,
}

#[cfg(test)]
mod tests;
