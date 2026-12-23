//! `GET /api/agent/feedback`: the only way an agent reads a product's
//! feedback ([feedback decision 0001](../../../docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)
//! items 3 and 5, FDBK-012). It never writes.
//!
//! - [`check_read`] reads a request, and [`window`] what its token's grant
//!   unlocks: the kinds and the start the admin saw, never more.
//! - [`Found`] gathers the items: [`Found::form`] and [`Found::support`]
//!   from this crate's own tables, whose queries name only the columns the
//!   views need, and [`Found::add`] the product's own kinds.
//! - [`Found::page`] is the last door: whatever was gathered, only what
//!   the grant unlocks goes in an answer.
//! - What an item may say is `feedback_model::agent_view`'s.

use feedback_model::agent_view::{
    AgentFeedback, AgentItem, AgentView, UNTRUSTED, page_without_ids,
};
use feedback_model::{ms_from_utc, utc_from_ms};
use product_db::{Op, Order, Select};
use serde::{Deserialize, Serialize};

use super::{AgentConfig, GrantRow, bearer, kinds_of};
use crate::FEEDBACK;
use crate::support::{ReplyRow, SUPPORT_REPLIES, SUPPORT_REQUESTS};

/// Where a product mounts the route an agent reads on.
pub const READ_PATH: &str = "/api/agent/feedback";

/// The most rows of one table a read goes through, newest first.
pub const MAX_ROWS: u32 = 1000;

/// How many items a page has unless the request says.
pub const PAGE: usize = 100;

/// The most items a page can have.
pub const MAX_PAGE: usize = 200;

/// The rank of a role the product doesn't rank: after every one it does.
pub const LAST_RANK: u32 = 99;

/// What a read asks for, all optional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadAsk {
    /// Only what was sent since then.
    pub since: Option<i64>,
    /// Only this kind.
    pub kind: Option<String>,
    pub limit: usize,
    /// The last page's `next`.
    pub after: Option<String>,
}

/// Reads a request to [`READ_PATH`]: its token and what it asks for.
/// `query` is the URL's query without the `?`. A key or value it doesn't
/// know is refused, not ignored, so a filter with a typo can't answer more
/// than was asked.
///
/// # Errors
/// The status and words to answer with.
pub fn check_read(
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    query: &str,
) -> Result<(String, ReadAsk), (u16, &'static str)> {
    if method != "GET" {
        return Err((405, "use GET"));
    }
    // An agent isn't a browser; a page on another site has no business here.
    if header("origin").is_some_and(|o| o.trim() != origin) {
        return Err((403, "read from this site"));
    }
    let token = bearer(&header).ok_or(NO_ACCESS)?;
    Ok((token, parse_query(query)?))
}

/// The answer without a live token, whatever is wrong with it.
pub const NO_ACCESS: (u16, &str) = (401, "ask the admin for access first");

fn parse_query(query: &str) -> Result<ReadAsk, (u16, &'static str)> {
    let mut ask = ReadAsk {
        since: None,
        kind: None,
        limit: PAGE,
        after: None,
    };
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        // The one character of ours that clients escape.
        let value = value.replace("%3A", ":").replace("%3a", ":");
        match key {
            "since" => {
                let since = ms_from_utc(&value)
                    .ok_or((400, "since is a UTC date or time, like 2026-12-01"))?;
                ask.since = Some(since);
            }
            "kind" if !value.is_empty() => ask.kind = Some(value),
            "limit" => {
                ask.limit = value
                    .parse()
                    .ok()
                    .filter(|limit| (1..=MAX_PAGE).contains(limit))
                    .ok_or((400, "limit is 1 to 200"))?;
            }
            "after" if !value.is_empty() => ask.after = Some(value),
            _ => return Err((400, "ask with since, kind, limit and after only")),
        }
    }
    Ok(ask)
}

/// What a live grant unlocks for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    /// The kinds the admin approved.
    pub kinds: Vec<String>,
    /// When what the admin approved starts, in milliseconds. A product
    /// reads its own kinds from here whatever the request filters by, so
    /// `Labels` come out the same on every page.
    pub since: i64,
    /// The one kind the request asks for, if it does.
    pub only: Option<String>,
}

impl Window {
    /// Whether this request's answer can have items of `kind`.
    #[must_use]
    pub fn wants(&self, kind: &str) -> bool {
        self.kinds.iter().any(|unlocked| unlocked == kind)
            && self.only.as_deref().is_none_or(|only| only == kind)
    }
}

/// What `grant`, found by the request's token, unlocks for `ask`.
///
/// # Errors
/// [`NO_ACCESS`] when there is no grant or it ended, and a 403 for a kind
/// the admin didn't approve.
pub fn window(
    grant: Option<&GrantRow>,
    ask: &ReadAsk,
    now_ms: i64,
) -> Result<Window, (u16, &'static str)> {
    let grant = grant
        .filter(|grant| grant.is_live(now_ms))
        .ok_or(NO_ACCESS)?;
    let window = Window {
        kinds: kinds_of(&grant.kinds),
        since: grant.since,
        only: ask.kind.clone(),
    };
    match &window.only {
        Some(kind) if !window.wants(kind) => {
            Err((403, "the admin didn't give access to that kind"))
        }
        _ => Ok(window),
    }
}

/// Form feedback as an agent sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FormView {
    pub build: String,
    pub page: String,
    pub topic: String,
    pub rating: Option<i64>,
    pub note: Option<String>,
    pub about_item: Option<String>,
    pub about_shown: Option<String>,
    pub variant: Option<String>,
}

impl AgentView for FormView {
    const KIND: &'static str = "form";
    const FIELDS: &'static [&'static str] = &[
        "build",
        "page",
        "topic",
        "rating",
        "note",
        "about_item",
        "about_shown",
        "variant",
    ];
    const CODES: &'static [&'static str] =
        &["build", "topic", "about_item", "about_shown", "variant"];
}

/// A support request as an agent sees it. Its id alone doesn't open the
/// private link: that takes the secret, which is never read here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SupportView {
    pub build: String,
    pub page: String,
    pub subject: String,
    pub question: String,
    /// `open`, `answered` or `closed`.
    pub state: String,
    /// Oldest first.
    pub replies: Vec<ReplyView>,
}

/// One reply on a support request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReplyView {
    /// `staff`, or `user` for whoever asked.
    pub from: &'static str,
    pub at: String,
    pub text: String,
}

impl AgentView for SupportView {
    const KIND: &'static str = "support";
    const FIELDS: &'static [&'static str] = &[
        "build", "page", "subject", "question", "state", "replies", "from", "at", "text",
    ];
    const CODES: &'static [&'static str] = &["build", "subject"];
}

/// The columns of a [`FormRow`]. A column added for the staff, such as an
/// account someone chose to include, isn't read until it is named here.
const FORM_COLUMNS: &[&str] = &[
    "id",
    "build",
    "page",
    "topic",
    "rating",
    "note",
    "about_item",
    "about_shown",
    "variant",
    "created_at",
];

/// Form feedback as [`form_rows`] reads it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FormRow {
    pub id: String,
    pub build: String,
    pub page: String,
    pub topic: String,
    pub rating: Option<i64>,
    pub note: Option<String>,
    pub about_item: Option<String>,
    pub about_shown: Option<String>,
    pub variant: Option<String>,
    pub created_at: i64,
}

/// A support request as [`support_rows`] reads it: never its secret's hash.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SupportRow {
    pub id: String,
    pub build: String,
    pub page: String,
    pub subject: String,
    pub question: String,
    pub state: String,
    pub created_at: i64,
}

/// The newest [`MAX_ROWS`] pieces of form feedback since `since`.
#[must_use]
pub fn form_rows(since: i64) -> Select {
    Select::all(&FEEDBACK)
        .columns(FORM_COLUMNS)
        .filter("created_at", Op::Ge, since)
        .order_by("created_at", Order::Desc)
        .limit(MAX_ROWS)
}

/// The newest [`MAX_ROWS`] support requests since `since`.
#[must_use]
pub fn support_rows(since: i64) -> Select {
    Select::all(&SUPPORT_REQUESTS)
        .columns(&[
            "id",
            "build",
            "page",
            "subject",
            "question",
            "state",
            "created_at",
        ])
        .filter("created_at", Op::Ge, since)
        .order_by("created_at", Order::Desc)
        .limit(MAX_ROWS)
}

/// The newest [`MAX_ROWS`] replies since `since`, which has every reply on
/// the requests since then.
#[must_use]
pub fn reply_rows(since: i64) -> Select {
    Select::all(&SUPPORT_REPLIES)
        .filter("created_at", Op::Ge, since)
        .order_by("created_at", Order::Desc)
        .limit(MAX_ROWS)
}

/// What a read gathered, before the grant and the filters are applied.
#[derive(Debug, Default)]
pub struct Found {
    items: Vec<AgentItem>,
    cut: bool,
}

/// Whether a query stopped at [`MAX_ROWS`].
fn is_full(rows: usize) -> bool {
    rows >= MAX_ROWS as usize
}

impl Found {
    /// Adds form feedback.
    ///
    /// # Errors
    /// `feedback_model`'s, when a row can't be shown safely.
    pub fn form(&mut self, rows: Vec<FormRow>) -> Result<(), feedback_model::Error> {
        self.cut |= is_full(rows.len());
        for row in rows {
            let view = FormView {
                build: row.build,
                page: page_without_ids(&row.page),
                topic: row.topic,
                rating: row.rating,
                note: row.note,
                about_item: row.about_item,
                about_shown: row.about_shown,
                variant: row.variant,
            };
            self.items
                .push(AgentItem::new(&view, &row.id, row.created_at)?);
        }
        Ok(())
    }

    /// Adds support requests, each with its replies (newest first, as
    /// [`reply_rows`] reads them).
    ///
    /// # Errors
    /// `feedback_model`'s, when a row can't be shown safely.
    pub fn support(
        &mut self,
        rows: Vec<SupportRow>,
        replies: &[ReplyRow],
    ) -> Result<(), feedback_model::Error> {
        self.cut |= is_full(rows.len()) || is_full(replies.len());
        for row in rows {
            let view = SupportView {
                build: row.build,
                page: page_without_ids(&row.page),
                subject: row.subject,
                question: row.question,
                state: row.state,
                replies: replies
                    .iter()
                    .rev()
                    .filter(|reply| reply.request == row.id)
                    .map(|reply| ReplyView {
                        from: if reply.author == "staff" {
                            "staff"
                        } else {
                            "user"
                        },
                        at: utc_from_ms(reply.created_at),
                        text: reply.text.clone(),
                    })
                    .collect(),
            };
            self.items
                .push(AgentItem::new(&view, &row.id, row.created_at)?);
        }
        Ok(())
    }

    /// Adds the product's own kinds. `cut` says its queries left older
    /// items out.
    pub fn add(&mut self, items: Vec<AgentItem>, cut: bool) {
        self.items.extend(items);
        self.cut |= cut;
    }

    /// The page `ask` asks for: only the kinds and the time the grant
    /// unlocks, newest first, each with its role's rank.
    ///
    /// # Errors
    /// `(400, words)` when `after` names an item that isn't there any more.
    pub fn page(
        self,
        config: &AgentConfig,
        window: &Window,
        ask: &ReadAsk,
    ) -> Result<AgentFeedback, (u16, &'static str)> {
        let since = ask.since.map_or(window.since, |s| s.max(window.since));
        let mut items = self.items;
        items.retain(|item| window.wants(&item.kind) && item.at_ms >= since);
        items.sort_by(|a, b| (b.at_ms, &b.kind, &b.id).cmp(&(a.at_ms, &a.kind, &a.id)));
        let start = match &ask.after {
            None => 0,
            Some(after) => items
                .iter()
                .position(|item| cursor(item) == *after)
                .map(|at| at + 1)
                .ok_or((400, "that page is gone: start again without after"))?,
        };
        let more = items.len() > start + ask.limit;
        let mut items: Vec<AgentItem> = items.into_iter().skip(start).take(ask.limit).collect();
        for item in &mut items {
            item.rank = rank(config, &item.role);
        }
        Ok(AgentFeedback {
            product: config.product.to_owned(),
            notice: UNTRUSTED.to_owned(),
            since: utc_from_ms(since),
            next: items.last().filter(|_| more).map(cursor),
            items,
            cut: self.cut,
        })
    }
}

/// How `next` and `after` name an item.
fn cursor(item: &AgentItem) -> String {
    format!("{}:{}", item.kind, item.id)
}

/// The product's rank for `role`.
fn rank(config: &AgentConfig, role: &str) -> u32 {
    config
        .roles
        .iter()
        .find(|(ranked, _)| *ranked == role)
        .map_or(LAST_RANK, |(_, rank)| *rank)
}

#[cfg(test)]
mod tests;
