//! Whether Blue Eel's experts, or its admin, are being kept waiting
//! (expert feedback phase 4, `../issues/README.md#expert-feedback`), as
//! numbers and never words:
//!
//! - [`read`] counts the experts' answers and notes that wait for the
//!   admin, for the admin's Inbox and pane ([`crate::attention`]).
//! - [`answer`] is `GET` [`PATH`], which needs no sign-in because the job
//!   that checks it every day has none. So it says only two yes-or-no
//!   answers and the day they are from: how many wait, on what, and from
//!   whom stay behind the admin's sign-in.
//!
//! The Worker's hourly run keeps the public answer in one row ([`keep`]),
//! so a call reads that row and nothing the experts wrote.
//!
//! An answer or note waits while its last word is an expert's, until the
//! admin replies, closes the question, or takes up or finishes the note.

pub mod tables;

use std::collections::{HashMap, HashSet};

use product_db::{Error, Insert, Op, Order, Select, Table};
use serde::{Deserialize, Serialize};

use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::feedback::tables::{FEEDBACK, REPLIES as NOTE_REPLIES};
use crate::questions::bank::{self, Asked};
use crate::questions::tables::{ANSWERS, OUTCOMES, REPLIES as ANSWER_REPLIES};
use crate::retention::{DAY, date};
use tables::SUMMARY;

/// Where the daily check asks.
pub const PATH: &str = "/api/experts/summary";

/// Days a question may be open with no expert's answer.
pub const QUESTION_DAYS: u64 = 14;

/// Days an answer or a note may wait for the admin.
pub const ADMIN_DAYS: u64 = 7;

/// How old the kept answer may be: a few missed hourly runs. An older one
/// is refused, so a stopped run can't look like nobody waiting.
pub const KEPT_SECS: u64 = 4 * 3_600;

/// The most rows of one table a count reads, as on the pages.
const MAX_ROWS: u32 = 5_000;

/// The one row [`SUMMARY`] holds.
const NOW: &str = "now";

/// What waits, for the admin only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Waiting {
    /// Experts' answers waiting for the admin.
    pub answers: usize,
    /// Experts' notes on letters and practice waiting for the admin.
    pub notes: usize,
    /// When the longest-waiting one was sent, in Unix seconds.
    pub oldest: Option<i64>,
    /// The day the oldest question no expert has answered was asked,
    /// `2026-12-22`.
    pub unanswered_since: Option<String>,
}

/// The public answer: two yes-or-no answers and a day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    /// The UTC day it was counted.
    pub counted_on: String,
    pub question_unanswered_over_14_days: bool,
    pub admin_reply_waited_over_7_days: bool,
}

impl Waiting {
    /// What anyone may know of it at `now`.
    #[must_use]
    pub fn summary(&self, now: u64) -> Summary {
        let answer_by = date(now.saturating_sub(QUESTION_DAYS * DAY));
        let reply_by = i64::try_from(now.saturating_sub(ADMIN_DAYS * DAY)).unwrap_or(0);
        Summary {
            counted_on: date(now),
            question_unanswered_over_14_days: self
                .unanswered_since
                .as_ref()
                .is_some_and(|asked| *asked < answer_by),
            admin_reply_waited_over_7_days: self.oldest.is_some_and(|at| at < reply_by),
        }
    }
}

/// Something an expert or the admin wrote: who and when, never what.
#[derive(Debug, Deserialize)]
struct Sent {
    id: String,
    /// The question answered, or the note or answer replied to.
    #[serde(alias = "question_id", alias = "feedback_id", alias = "answer_id")]
    on: Option<String>,
    author_sub: String,
    at: i64,
}

#[derive(Debug, Deserialize)]
struct Closed {
    question_id: String,
}

/// Counts what waits. `is_admin` says whether an account ID is the
/// admin's.
///
/// # Errors
///
/// The database's error.
pub async fn read<D: Db>(db: &D, is_admin: impl Fn(&str) -> bool) -> Result<Waiting, Error> {
    let notes = newest(&FEEDBACK, &["id", "author_sub", "at"]).filter("state", Op::Eq, "open");
    let notes: Vec<Sent> = db.all(&notes).await?;
    let to_notes = newest(&NOTE_REPLIES, &["id", "feedback_id", "author_sub", "at"]);
    let to_notes = by_parent(db.all(&to_notes).await?);

    let closed = Select::all(&OUTCOMES).columns(&["question_id"]);
    let closed: Vec<Closed> = db.all(&closed.limit(MAX_ROWS)).await?;
    let closed: HashSet<&str> = closed.iter().map(|c| c.question_id.as_str()).collect();
    let mut open = bank::questions().unwrap_or_default();
    open.retain(|q| !closed.contains(q.id.as_str()));
    let answers = newest(&ANSWERS, &["id", "question_id", "author_sub", "at"]);
    let mut answers: Vec<Sent> = db.all(&answers).await?;
    answers.retain(|a| open.iter().any(|q| a.on.as_deref() == Some(&q.id)));
    let to_answers = newest(&ANSWER_REPLIES, &["id", "answer_id", "author_sub", "at"]);
    let to_answers = by_parent(db.all(&to_answers).await?);

    let waits = |sent: &[Sent], replies: &HashMap<String, Vec<Sent>>| -> Vec<i64> {
        sent.iter()
            .filter_map(|s| {
                waits_since(s, replies.get(&s.id).map_or(&[], Vec::as_slice), &is_admin)
            })
            .collect()
    };
    let (answers_wait, notes_wait) = (waits(&answers, &to_answers), waits(&notes, &to_notes));
    let answered = |q: &Asked| {
        answers
            .iter()
            .any(|a| a.on.as_deref() == Some(&q.id) && !is_admin(&a.author_sub))
    };
    Ok(Waiting {
        answers: answers_wait.len(),
        notes: notes_wait.len(),
        oldest: answers_wait.into_iter().chain(notes_wait).min(),
        unanswered_since: open
            .iter()
            .filter(|q| !answered(q))
            .map(|q| q.asked.clone())
            .min(),
    })
}

/// When the first expert's word the admin hasn't answered was sent, or
/// `None` when the last word is the admin's.
fn waits_since(sent: &Sent, replies: &[Sent], is_admin: impl Fn(&str) -> bool) -> Option<i64> {
    let words = || std::iter::once(sent).chain(replies);
    let answered = words()
        .filter(|w| is_admin(&w.author_sub))
        .map(|w| w.at)
        .max();
    words()
        .filter(|w| !is_admin(&w.author_sub))
        .map(|w| w.at)
        .filter(|at| answered.is_none_or(|answered| *at > answered))
        .min()
}

fn newest(table: &'static Table, columns: &[&str]) -> Select {
    Select::all(table)
        .columns(columns)
        .order_by("at", Order::Desc)
        .limit(MAX_ROWS)
}

fn by_parent(replies: Vec<Sent>) -> HashMap<String, Vec<Sent>> {
    let mut found: HashMap<String, Vec<Sent>> = HashMap::new();
    for reply in replies {
        if let Some(on) = reply.on.clone() {
            found.entry(on).or_default().push(reply);
        }
    }
    found
}

/// Counts what waits at `now` and keeps the public answer: the hourly run.
///
/// # Errors
///
/// The database's error.
pub async fn keep<D: Db>(
    db: &D,
    is_admin: impl Fn(&str) -> bool,
    now: u64,
) -> Result<Summary, Error> {
    let summary = read(db, is_admin).await?.summary(now);
    let row = Insert::row(&SUMMARY)
        .value("id", NOW)
        .value("counted_at", i64::try_from(now).unwrap_or(i64::MAX))
        .value(
            "question_waits",
            i64::from(summary.question_unanswered_over_14_days),
        )
        .value(
            "admin_waits",
            i64::from(summary.admin_reply_waited_over_7_days),
        )
        .or_update(&["counted_at", "question_waits", "admin_waits"]);
    db.write(&[row.into()]).await?;
    Ok(summary)
}

#[derive(Debug, Deserialize)]
struct Kept {
    counted_at: i64,
    question_waits: i64,
    admin_waits: i64,
}

/// `GET` [`PATH`], for anyone: the kept [`Summary`], or a 503 when there
/// is none from the last [`KEPT_SECS`].
pub async fn answer<D: Db>(db: Option<&D>, now: u64) -> ApiResponse {
    let not_counted = || ApiResponse::error(503, "not counted yet; try again in an hour");
    let Some(db) = db else {
        return not_counted();
    };
    let row = Select::all(&SUMMARY)
        .columns(&["counted_at", "question_waits", "admin_waits"])
        .filter("id", Op::Eq, NOW)
        .limit(1);
    let kept = db.all::<Kept>(&row).await.unwrap_or_default();
    let Some(kept) = kept.first() else {
        return not_counted();
    };
    let counted_at = u64::try_from(kept.counted_at).unwrap_or(0);
    if now.saturating_sub(counted_at) > KEPT_SECS {
        return not_counted();
    }
    let summary = Summary {
        counted_on: date(counted_at),
        question_unanswered_over_14_days: kept.question_waits != 0,
        admin_reply_waited_over_7_days: kept.admin_waits != 0,
    };
    ApiResponse::json(200, &serde_json::json!(summary))
}

#[cfg(test)]
mod tests;
