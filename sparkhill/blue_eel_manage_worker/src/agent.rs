//! What an agent may read of Blue Eel's feedback (expert feedback phase 4,
//! `../issues/README.md#expert-feedback`), through the shared agent read
//! API (`../../feedback/README.md#agent-access`, feedback decision 0001):
//! an agent asks on [`ASK_PATH`], the admin approves for one hour on the
//! app's Agent access page, and the agent reads on [`READ_PATH`] to write
//! to-dos. The notes and answers stay stored here.
//!
//! - [`CONFIG`] says who Blue Eel is, which kinds a grant unlocks and how
//!   the senders' roles rank (`../docs/feedback.toml`).
//! - [`views`] is the allow-list: every field an agent may see of each
//!   kind. Senders are `expert-1` and so on, and the admin is `admin`.
//! - [`own`] reads the rows in the grant's window. It never asks the
//!   database for a display name, and an account ID goes no further than
//!   `Senders`. Nothing here is about a learner: a note is an expert's
//!   own words, and the setup beside it never names what a learner wrote.
//!   An expert who hasn't accepted the expert agreement as it is now, which
//!   says agents may read their words, is left out ([`crate::agreements`]).
//! - The tables are `feedback_worker`'s [`agent_requests` and
//!   `agent_grants`](feedback_worker::agent), made by
//!   `migrations/0026_blue_eel_agent_access.sql`.
//!
//! [`ASK_PATH`]: feedback_worker::agent::ASK_PATH
//! [`READ_PATH`]: feedback_worker::agent::read::READ_PATH

pub mod views;

use std::collections::HashMap;

use feedback_model::agent_view::{AgentItem, AgentView, Labels};
use feedback_model::{is_access_code, utc_from_ms};
use feedback_worker::agent::AgentConfig;
use feedback_worker::agent::read::{MAX_ROWS, Window};
use product_db::{Op, Order, Select, Table};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::feedback::rows::{PRACTICE, setup};
use crate::feedback::store::FeedbackDb;
use crate::feedback::tables::{FEEDBACK, REPLIES};
use crate::feedback::wire::State;
use crate::questions::tables::{ANSWERS, OUTCOMES, REPLIES as ANSWER_REPLIES};
use views::{AnswerView, By, LetterView, OutcomeView, PracticeView, ReplyView, Setup};

/// The admin's page in the app (`../blue_eel/src/experts/agents.rs`). The
/// code comes after `#` there, so it isn't in any address a server sees.
pub const PAGE_PATH: &str = "/agent-access";

/// What the shared routes need to know about Blue Eel.
pub const CONFIG: AgentConfig = AgentConfig {
    product: "blue-eel",
    kinds: &[
        LetterView::KIND,
        PracticeView::KIND,
        AnswerView::KIND,
        OutcomeView::KIND,
    ],
    since_days: 90,
    // ../docs/feedback.toml's [roles].
    roles: &[(ADMIN, 1), (EXPERT, 1), ("user", 9)],
    approve_path: PAGE_PATH,
    limiter: "AGENT_IP_LIMITER",
};

const ADMIN: &str = "admin";
const EXPERT: &str = "expert";

/// Where an approve link leads: the shared route makes it on this Worker's
/// own address, as [`PAGE_PATH`]`/<code>`, and the page is in Blue Eel, the
/// first of `origins` (`LEARNER_ORIGINS`). `None` for any other path, and
/// for a code that isn't shaped like one.
#[must_use]
pub fn approve_page(path: &str, origins: &str) -> Option<String> {
    let code = path.strip_prefix(PAGE_PATH)?.strip_prefix('/')?;
    let app = origins.split_whitespace().next()?;
    is_access_code(code).then(|| format!("{app}{PAGE_PATH}#{code}"))
}

/// Why nothing was read.
#[derive(Debug)]
pub enum Problem {
    Database(product_db::Error),
    /// A row broke its view's rules.
    Unsafe(feedback_model::Error),
}

impl From<product_db::Error> for Problem {
    fn from(error: product_db::Error) -> Self {
        Self::Database(error)
    }
}

impl From<feedback_model::Error> for Problem {
    fn from(error: feedback_model::Error) -> Self {
        Self::Unsafe(error)
    }
}

/// The items in a grant's window.
#[derive(Debug, Default)]
pub struct Own {
    pub items: Vec<AgentItem>,
    /// Whether a query stopped at [`MAX_ROWS`], leaving older rows out.
    pub cut: bool,
}

/// Every note, answer and outcome in `window`, in its agent-safe view.
/// `is_admin` says whether an account ID is the admin's. Real rows only: a
/// persona's sample rows (`persona.rs`) are no expert's words.
///
/// # Errors
/// The database's, or a row that isn't safe to show: then nothing is.
pub async fn own<D: FeedbackDb>(
    db: &D,
    window: &Window,
    is_admin: impl Fn(&str) -> bool,
) -> Result<Own, Problem> {
    let db = &crate::persona::Scoped::new(db, false);
    let since = window.since.div_euclid(1000);
    let mut notes: Vec<NoteRow> = newest(db, &FEEDBACK, NOTE_COLUMNS, since).await?;
    let mut replies: Vec<ReplyRow> = newest(db, &REPLIES, REPLY_COLUMNS, since).await?;
    let mut answers: Vec<AnswerRow> = newest(db, &ANSWERS, ANSWER_COLUMNS, since).await?;
    let mut answer_replies: Vec<AnswerReplyRow> =
        newest(db, &ANSWER_REPLIES, ANSWER_REPLY_COLUMNS, since).await?;
    let outcomes: Vec<OutcomeRow> = newest(db, &OUTCOMES, OUTCOME_COLUMNS, since).await?;

    let mut own = Own {
        cut: is_full(&notes)
            || is_full(&replies)
            || is_full(&answers)
            || is_full(&answer_replies)
            || is_full(&outcomes),
        ..Own::default()
    };
    // The expert agreement is what lets an agent read an expert's words, so
    // one who hasn't accepted it as it is now is left out.
    let agreed = crate::asks::all_agreed(db).await?;
    let may_read = |sub: &str| is_admin(sub) || agreed.contains(sub);
    notes.retain(|r| may_read(&r.author_sub));
    replies.retain(|r| may_read(&r.author_sub));
    answers.retain(|r| may_read(&r.author_sub));
    answer_replies.retain(|r| may_read(&r.author_sub));
    // Everyone in the window, whatever the request asks for, so a label is
    // the same person on every page of a read.
    let mut sent_at: Vec<(i64, &str)> = notes
        .iter()
        .map(|r| (r.at, &r.author_sub))
        .chain(replies.iter().map(|r| (r.at, &r.author_sub)))
        .chain(answers.iter().map(|r| (r.at, &r.author_sub)))
        .chain(answer_replies.iter().map(|r| (r.at, &r.author_sub)))
        .map(|(at, sub)| (at, sub.as_str()))
        .collect();
    // Oldest first, so labels don't move when something new comes in.
    sent_at.sort_unstable();
    let mut senders = Senders {
        labels: Labels::default(),
        is_admin,
    };
    for (_, sub) in sent_at {
        senders.of(sub);
    }

    let mut to_notes = by_parent(
        replies
            .into_iter()
            .map(|r| (r.feedback_id, r.body, r.author_sub, r.at)),
        &mut senders,
    );
    let mut to_answers = by_parent(
        answer_replies
            .into_iter()
            .map(|r| (r.answer_id, r.body, r.author_sub, r.at)),
        &mut senders,
    );
    for row in notes {
        // The author ticked the old "Don't copy this to the repo".
        if row.keep_out_of_repo != 0 {
            continue;
        }
        let replies = to_notes.remove(&row.id).unwrap_or_default();
        let (id, at, by) = (row.id.clone(), row.at, senders.of(&row.author_sub));
        let item = if row.kind == PRACTICE {
            sent(&practice(row, replies), &id, at, &by)?
        } else {
            sent(&letter(row, replies), &id, at, &by)?
        };
        own.items.push(item);
    }
    for row in answers {
        let view = AnswerView {
            question: row.question_id,
            choice: row.choice,
            text: row.body,
            setup: setup(row.practice.as_deref()).map(Setup::from),
            replies: to_answers.remove(&row.id).unwrap_or_default(),
        };
        own.items
            .push(sent(&view, &row.id, row.at, &senders.of(&row.author_sub))?);
    }
    for row in outcomes {
        let view = OutcomeView {
            question: row.question_id.clone(),
            text: row.body,
        };
        // Only the admin closes a question.
        own.items
            .push(sent(&view, &row.question_id, row.at, &By::Admin(ADMIN))?);
    }
    Ok(own)
}

/// The newest [`MAX_ROWS`] rows of `table` sent since `since`, in seconds,
/// with only `columns`.
async fn newest<D: FeedbackDb, T: DeserializeOwned>(
    db: &D,
    table: &'static Table,
    columns: &'static [&'static str],
    since: i64,
) -> Result<Vec<T>, product_db::Error> {
    db.all(
        &Select::all(table)
            .columns(columns)
            .filter("at", Op::Ge, since)
            .order_by("at", Order::Desc)
            .limit(MAX_ROWS),
    )
    .await
}

fn is_full<T>(rows: &[T]) -> bool {
    rows.len() >= MAX_ROWS as usize
}

/// `view` as an item sent at `at`, in seconds, by `by`.
fn sent<V: AgentView>(
    view: &V,
    id: &str,
    at: i64,
    by: &By,
) -> Result<AgentItem, feedback_model::Error> {
    let item = AgentItem::new(view, id, at.saturating_mul(1000))?;
    Ok(match by {
        By::Admin(role) => item.from_role(role),
        By::Expert(label) => item.from_role(EXPERT).sent_by(label),
    })
}

fn letter(row: NoteRow, replies: Vec<ReplyView>) -> LetterView {
    LetterView {
        letter: row.letter,
        version: row.version,
        aligned: row.aligned != 0,
        tags: tags(&row.tags),
        state: State::parse(&row.state).as_str(),
        done_in: row.done_in,
        text: row.body,
        replies,
    }
}

fn practice(row: NoteRow, replies: Vec<ReplyView>) -> PracticeView {
    PracticeView {
        version: row.version,
        setup: setup(row.practice.as_deref()).map(Setup::from),
        tags: tags(&row.tags),
        state: State::parse(&row.state).as_str(),
        text: row.body,
        replies,
    }
}

fn tags(joined: &str) -> Vec<String> {
    joined
        .split(',')
        .filter(|tag| !tag.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The replies under each note or answer, oldest first. They come newest
/// first, as (parent, text, account ID, seconds).
fn by_parent(
    rows: impl DoubleEndedIterator<Item = (String, String, String, i64)>,
    senders: &mut Senders<impl Fn(&str) -> bool>,
) -> HashMap<String, Vec<ReplyView>> {
    let mut found: HashMap<String, Vec<ReplyView>> = HashMap::new();
    for (parent, text, sub, at) in rows.rev() {
        found.entry(parent).or_default().push(ReplyView {
            by: senders.of(&sub),
            at: utc_from_ms(at.saturating_mul(1000)),
            text,
        });
    }
    found
}

/// Who sent what, as an agent may know it. This is the last place an
/// account ID reaches.
struct Senders<F> {
    labels: Labels,
    is_admin: F,
}

impl<F: Fn(&str) -> bool> Senders<F> {
    fn of(&mut self, sub: &str) -> By {
        if (self.is_admin)(sub) {
            By::Admin(ADMIN)
        } else {
            By::Expert(self.labels.of(EXPERT, sub))
        }
    }
}

const NOTE_COLUMNS: &[&str] = &[
    "id",
    "version",
    "aligned",
    "letter",
    "tags",
    "body",
    "author_sub",
    "at",
    "state",
    "done_in",
    "keep_out_of_repo",
    "kind",
    "practice",
];

#[derive(Debug, Deserialize)]
struct NoteRow {
    id: String,
    version: String,
    aligned: i64,
    letter: String,
    tags: String,
    body: String,
    author_sub: String,
    at: i64,
    state: String,
    done_in: Option<String>,
    keep_out_of_repo: i64,
    kind: String,
    practice: Option<String>,
}

const REPLY_COLUMNS: &[&str] = &["feedback_id", "body", "author_sub", "at"];

#[derive(Debug, Deserialize)]
struct ReplyRow {
    feedback_id: String,
    body: String,
    author_sub: String,
    at: i64,
}

const ANSWER_COLUMNS: &[&str] = &[
    "id",
    "question_id",
    "choice",
    "body",
    "author_sub",
    "at",
    "practice",
];

#[derive(Debug, Deserialize)]
struct AnswerRow {
    id: String,
    question_id: String,
    choice: Option<String>,
    body: String,
    author_sub: String,
    at: i64,
    practice: Option<String>,
}

const ANSWER_REPLY_COLUMNS: &[&str] = &["answer_id", "body", "author_sub", "at"];

#[derive(Debug, Deserialize)]
struct AnswerReplyRow {
    answer_id: String,
    body: String,
    author_sub: String,
    at: i64,
}

const OUTCOME_COLUMNS: &[&str] = &["question_id", "body", "at"];

#[derive(Debug, Deserialize)]
struct OutcomeRow {
    question_id: String,
    body: String,
    at: i64,
}

#[cfg(test)]
mod tests;
