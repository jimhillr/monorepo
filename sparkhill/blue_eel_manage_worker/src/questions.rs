//! Questions for the experts (expert feedback phase 1,
//! `../issues/README.md#expert-feedback`): Blue Eel asks its domain
//! experts what its waiting to-dos need answered, and they answer in the
//! app. The questions are compiled in from
//! `sparkhill/docs/expert-questions.toml` ([`bank`]); the experts' answers
//! and replies, and the admin's outcome when they close a question, are
//! kept in Blue Eel's own D1 database through `product_db`, like the
//! notes on the letters, and stay stored there (Jim, 2026-12-15: "All blue
//! eel data should stay in blue eel"); an agent reads them, without names,
//! only through [`crate::agent`]. Every change is also written to the
//! feedback's append-only history. Nothing here is about a learner: only
//! the experts' and the admin's own words, sent on purpose.

pub mod bank;
pub mod tables;
pub mod wire;

use std::collections::HashMap;

use product_db::{Delete, Error, Insert, Op, Order, Select, Write};
use serde::Deserialize;

use crate::api::ApiResponse;
use crate::feedback::Author;
use crate::feedback::check;
use crate::feedback::rows::setup;
use crate::feedback::store::FeedbackDb;
use crate::feedback::tables::HISTORY;
use crate::feedback::wire::Practice;
use crate::whats_new::wire::View;
use crate::whats_new::{Marks, count};
use bank::Asked;
use tables::{ANSWERS, OUTCOMES, REPLIES};
use wire::{Action, Answer, MAX_ANSWERS, MAX_TEXT, Outcome, Question, QuestionsPage, Reply};

/// The most replies the page gets in all.
const MAX_REPLIES: u32 = 5000;

/// What a read that failed says.
const UNREADABLE: &str = "the questions could not be read; try again in a minute";

/// `GET` the questions, or `POST` an [`Action`] and answer the questions
/// after it.
pub async fn handle<D: FeedbackDb>(
    db: &D,
    author: Author<'_>,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    let Ok(asked) = bank::questions() else {
        return ApiResponse::error(503, UNREADABLE);
    };
    if method == "POST" {
        let Ok(action) = serde_json::from_str::<Action>(body) else {
            return ApiResponse::error(400, "that isn't a question action");
        };
        let writes = match writes(db, &asked, author, action, now).await {
            Ok(writes) => writes,
            Err(refusal) => return refusal,
        };
        if let Err(error) = db.write(&writes).await {
            return saved_nothing(&error);
        }
    }
    let Ok(marks) = Marks::for_list(db, author.sub, View::Questions, now).await else {
        return ApiResponse::error(503, UNREADABLE);
    };
    match page(db, asked, author.admin, &marks).await {
        Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
        Err(_) => ApiResponse::error(503, UNREADABLE),
    }
}

#[derive(Debug, Deserialize)]
struct AnswerRow {
    id: String,
    question_id: String,
    choice: Option<String>,
    body: String,
    author_sub: String,
    author_name: String,
    at: i64,
    practice: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReplyRow {
    answer_id: String,
    body: String,
    author_sub: String,
    author_name: String,
    at: i64,
}

#[derive(Debug, Deserialize)]
struct OutcomeRow {
    question_id: String,
    body: String,
    closed_by_sub: String,
    closed_by_name: String,
    at: i64,
}

/// Every question, open ones first and otherwise in the file's order,
/// each with its outcome, answers and replies, and `marks` on what is new.
async fn page<D: FeedbackDb>(
    db: &D,
    asked: Vec<Asked>,
    admin: bool,
    marks: &Marks<'_>,
) -> Result<QuestionsPage, Error> {
    let answers: Vec<AnswerRow> = db
        .all(
            &Select::all(&ANSWERS)
                .columns(&[
                    "id",
                    "question_id",
                    "choice",
                    "body",
                    "author_sub",
                    "author_name",
                    "at",
                    "practice",
                ])
                .order_by("at", Order::Desc)
                .limit(MAX_ANSWERS),
        )
        .await?;
    let replies: Vec<ReplyRow> = db
        .all(
            &Select::all(&REPLIES)
                .columns(&["answer_id", "body", "author_sub", "author_name", "at"])
                .order_by("at", Order::Asc)
                .limit(MAX_REPLIES),
        )
        .await?;
    let outcomes: Vec<OutcomeRow> = db
        .all(&Select::all(&OUTCOMES).columns(&[
            "question_id",
            "body",
            "closed_by_sub",
            "closed_by_name",
            "at",
        ]))
        .await?;
    let mut replies_to: HashMap<String, Vec<Reply>> = HashMap::new();
    for reply in replies {
        replies_to.entry(reply.answer_id).or_default().push(Reply {
            new: marks.is_new(&reply.author_sub, reply.at),
            text: reply.body,
            author: reply.author_name,
            at: seconds(reply.at),
        });
    }
    let mut answers_to: HashMap<String, Vec<Answer>> = HashMap::new();
    // Read newest first so the limit keeps the newest; shown oldest first.
    for row in answers.into_iter().rev() {
        answers_to.entry(row.question_id).or_default().push(Answer {
            replies: replies_to.remove(&row.id).unwrap_or_default(),
            new: marks.is_new(&row.author_sub, row.at),
            id: row.id,
            choice: row.choice,
            text: row.body,
            practice: setup(row.practice.as_deref()),
            author: row.author_name,
            at: seconds(row.at),
        });
    }
    let mut outcome_of: HashMap<String, Outcome> = outcomes
        .into_iter()
        .map(|row| {
            (
                row.question_id,
                Outcome {
                    new: marks.is_new(&row.closed_by_sub, row.at),
                    text: row.body,
                    by: row.closed_by_name,
                    at: seconds(row.at),
                },
            )
        })
        .collect();
    let mut questions: Vec<Question> = asked
        .into_iter()
        .map(|q| Question {
            lab: q.lab(),
            new: !outcome_of.contains_key(&q.id) && marks.new_question(&q.id),
            outcome: outcome_of.remove(&q.id),
            answers: answers_to.remove(&q.id).unwrap_or_default(),
            id: q.id,
            asked: q.asked,
            about: q.about,
            words: q.words,
            choices: q.choices,
            version: q.version,
        })
        .collect();
    // Open first; the sort is stable, so the file's order stays within each.
    questions.sort_by_key(|q| q.outcome.is_some());
    Ok(QuestionsPage {
        questions,
        may_close: admin,
    })
}

/// How many questions have something new by `marks`, and how many answers
/// are new.
///
/// # Errors
///
/// The database's error.
pub async fn count_new<D: FeedbackDb>(db: &D, marks: &Marks<'_>) -> Result<(u32, u32), Error> {
    let asked = bank::questions().unwrap_or_default();
    let questions = page(db, asked, false, marks).await?.questions;
    let answers = questions.iter().map(|q| count(&q.answers, |a| a.new)).sum();
    Ok((count(&questions, Question::has_news), answers))
}

/// The rows `action` writes, or the answer refusing it.
async fn writes<D: FeedbackDb>(
    db: &D,
    asked: &[Asked],
    author: Author<'_>,
    action: Action,
    now: u64,
) -> Result<Vec<Write>, ApiResponse> {
    let at = i64::try_from(now).unwrap_or(i64::MAX);
    let bad = |words: &str| ApiResponse::error(400, words);
    let question = |id: &str| {
        asked
            .iter()
            .find(|q| q.id == id)
            .ok_or_else(|| ApiResponse::error(404, "Blue Eel doesn't ask that question"))
    };
    let (subject, change, detail, write, unique): (String, &str, Option<String>, Write, String) =
        match action {
            Action::Answer {
                question: id,
                choice,
                text,
                name,
                practice,
            } => {
                let q = question(&id)?;
                let sent = Sent {
                    choice,
                    text,
                    name,
                    practice,
                };
                answer_row(db, q, author, now, sent).await?
            }
            Action::Reply { answer, text, name } => {
                let text = answer_text(&text).map_err(bad)?;
                answer_exists(db, &answer).await?;
                let reply_id = check::id(&[
                    "question-reply",
                    author.sub,
                    &now.to_string(),
                    &answer,
                    &text,
                ]);
                let insert = Insert::row(&REPLIES)
                    .value("id", reply_id.as_str())
                    .value("answer_id", answer.as_str())
                    .value("body", text)
                    .value("author_sub", author.sub)
                    .value("author_name", check::name(&name))
                    .value("at", at);
                (
                    format!("answer:{answer}"),
                    "replied",
                    None,
                    insert.into(),
                    reply_id,
                )
            }
            Action::Close {
                question: id,
                outcome,
                name,
            } => {
                admin_only(author)?;
                question(&id)?;
                let outcome = answer_text(&outcome).map_err(bad)?;
                let unique = check::id(&[&outcome]);
                let insert = Insert::row(&OUTCOMES)
                    .value("question_id", id.as_str())
                    .value("body", outcome)
                    .value("closed_by_sub", author.sub)
                    .value("closed_by_name", check::name(&name))
                    .value("at", at)
                    .or_update(&["body", "closed_by_sub", "closed_by_name", "at"]);
                (
                    format!("question:{id}"),
                    "closed",
                    None,
                    insert.into(),
                    unique,
                )
            }
            Action::Reopen { question: id } => {
                admin_only(author)?;
                question(&id)?;
                let delete = Delete::rows(&OUTCOMES).filter("question_id", Op::Eq, id.as_str());
                (
                    format!("question:{id}"),
                    "reopened",
                    None,
                    delete.into(),
                    String::new(),
                )
            }
        };
    let row = Change {
        actor: author.sub,
        subject: &subject,
        what: change,
        unique: &unique,
    };
    Ok(vec![write, row.history(now, detail).into()])
}

/// An answer as the expert sent it.
struct Sent {
    choice: Option<String>,
    text: String,
    name: String,
    /// The setup, when it was sent from a practice page.
    practice: Option<Practice>,
}

/// The answer row for open question `q`, with what the history needs:
/// a choice it offers, words, or both.
async fn answer_row<D: FeedbackDb>(
    db: &D,
    q: &Asked,
    author: Author<'_>,
    now: u64,
    sent: Sent,
) -> Result<(String, &'static str, Option<String>, Write, String), ApiResponse> {
    let bad = |words: &str| ApiResponse::error(400, words);
    if closed(db, &q.id).await? {
        return Err(ApiResponse::error(
            409,
            "that question is closed; reply to an answer instead",
        ));
    }
    let choice = match sent.choice.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(c) if q.offers(c) => Some(c.to_owned()),
        Some(_) => return Err(bad("pick one of the question's answers")),
    };
    let text = if choice.is_some() {
        optional_text(&sent.text).map_err(bad)?
    } else {
        answer_text(&sent.text).map_err(bad)?
    };
    if let Some(practice) = &sent.practice {
        check::practice(practice).map_err(bad)?;
    }
    let practice = sent.practice.map(|p| serde_json::json!(p).to_string());
    let id = &q.id;
    let answer_id = check::id(&["answer", author.sub, &now.to_string(), id, &text]);
    let insert = Insert::row(&ANSWERS)
        .value("id", answer_id.as_str())
        .value("question_id", id.as_str())
        .value("choice", choice.clone())
        .value("body", text)
        .value("author_sub", author.sub)
        .value("author_name", check::name(&sent.name))
        .value("at", i64::try_from(now).unwrap_or(i64::MAX))
        .value("practice", practice);
    Ok((
        format!("question:{id}"),
        "answered",
        choice,
        insert.into(),
        answer_id,
    ))
}

/// One change, for the feedback history.
struct Change<'a> {
    actor: &'a str,
    /// What it is about: `question:<id>` or `answer:<id>`.
    subject: &'a str,
    what: &'a str,
    /// What makes two changes in one second differ.
    unique: &'a str,
}

impl Change<'_> {
    /// Its row in the append-only feedback history.
    fn history(&self, now: u64, detail: Option<String>) -> Insert {
        let at = i64::try_from(now).unwrap_or(i64::MAX);
        let id = check::id(&[
            "history",
            self.actor,
            &now.to_string(),
            self.subject,
            self.what,
            self.unique,
        ]);
        Insert::row(&HISTORY)
            .value("id", id)
            .value("at", at)
            .value("actor_sub", self.actor)
            .value("feedback_id", self.subject)
            .value("change", self.what)
            .value("detail", detail)
    }
}

/// A 403 unless the admin is asking.
fn admin_only(author: Author<'_>) -> Result<(), ApiResponse> {
    if author.admin {
        Ok(())
    } else {
        Err(ApiResponse::error(
            403,
            "only the admin closes or reopens a question",
        ))
    }
}

/// An answer, reply or outcome, trimmed: not empty and at most
/// [`MAX_TEXT`] characters.
fn answer_text(text: &str) -> Result<String, &'static str> {
    let text = optional_text(text)?;
    if text.is_empty() {
        Err("write something first")
    } else {
        Ok(text)
    }
}

/// The words beside a picked choice: may be empty, at most [`MAX_TEXT`]
/// characters.
fn optional_text(text: &str) -> Result<String, &'static str> {
    let text = text.trim();
    if text.chars().count() > MAX_TEXT {
        Err("keep it under 1,000 characters")
    } else {
        Ok(text.to_owned())
    }
}

#[derive(Deserialize)]
struct Count {
    n: i64,
}

/// Whether question `id` has an outcome.
async fn closed<D: FeedbackDb>(db: &D, id: &str) -> Result<bool, ApiResponse> {
    let count: Vec<Count> = db
        .all(
            &Select::all(&OUTCOMES)
                .filter("question_id", Op::Eq, id)
                .count(),
        )
        .await
        .map_err(|_| ApiResponse::error(503, UNREADABLE))?;
    Ok(count.first().is_some_and(|c| c.n > 0))
}

/// A 404 unless answer `id` is there.
async fn answer_exists<D: FeedbackDb>(db: &D, id: &str) -> Result<(), ApiResponse> {
    let count: Vec<Count> = db
        .all(&Select::all(&ANSWERS).filter("id", Op::Eq, id).count())
        .await
        .map_err(|_| ApiResponse::error(503, UNREADABLE))?;
    if count.first().is_some_and(|c| c.n > 0) {
        Ok(())
    } else {
        Err(ApiResponse::error(404, "that answer isn't there any more"))
    }
}

/// What a write that kept nothing answers.
fn saved_nothing(error: &Error) -> ApiResponse {
    match error {
        Error::OverBudget { .. } => ApiResponse::error(
            503,
            "Blue Eel has saved all it can for today; your answer wasn't saved, so try again tomorrow",
        ),
        _ => ApiResponse::error(
            503,
            "your answer wasn't saved; if you sent it twice, reload to see it, or try again in a minute",
        ),
    }
}

fn seconds(at: i64) -> u64 {
    u64::try_from(at).unwrap_or(0)
}

#[cfg(test)]
mod tests;
