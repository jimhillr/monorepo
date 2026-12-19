//! Feedback on the letters (management app phase 4, plan sections 4 and
//! 6): an expert leaves a note on one letter at one lettering version,
//! tagged, and the other experts reply. Each note is *open*, *taken up*
//! (being worked on) or *done in* a later version, as the admin marks it.
//! Notes stay in Blue Eel and are never copied out (Jim, 2026-12-15: "All
//! blue eel data should stay in blue eel"), so `keep_out_of_repo` is
//! always false now; the column stays so no migration is needed. Every change
//! is also written to an append-only history.
//!
//! The notes live in Blue Eel's own `jimhillr-blue-eel` D1 database
//! through `product_db` (decision 0021): declared [`tables`], typed queries
//! and the daily write budget. Nothing here is about a learner: only the
//! experts' own words, which they send on purpose.

pub(crate) mod check;
mod rows;
pub mod store;
pub mod tables;
pub mod wire;

use product_db::{Error, Insert, Op, Order, Select, Update, Write};

use crate::api::ApiResponse;
use rows::{FeedbackRow, ReplyRow};
use store::FeedbackDb;
use tables::{FEEDBACK, HISTORY, REPLIES};
use wire::{Action, FeedbackPage, MAX_NOTES, State};

/// The most replies the page gets in all.
const MAX_REPLIES: u32 = 5000;

/// Who is asking: an expert or the admin, already checked.
#[derive(Debug, Clone, Copy)]
pub struct Author<'a> {
    pub sub: &'a str,
    /// The admin (`appoint`), who may also change a note's state.
    pub admin: bool,
}

/// `GET` the notes, or `POST` an [`Action`] and answer the notes after it.
pub async fn handle<D: FeedbackDb>(
    db: &D,
    author: Author<'_>,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    if method == "POST" {
        let Ok(action) = serde_json::from_str::<Action>(body) else {
            return ApiResponse::error(400, "that isn't a feedback action");
        };
        let writes = match writes(db, author, action, now).await {
            Ok(writes) => writes,
            Err(refusal) => return refusal,
        };
        if let Err(error) = db.write(&writes).await {
            return saved_nothing(&error);
        }
    }
    match page(db, author.admin).await {
        Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
        Err(_) => ApiResponse::error(503, "the notes could not be read; try again in a minute"),
    }
}

/// Every note, newest first, with its replies.
async fn page<D: FeedbackDb>(db: &D, admin: bool) -> Result<FeedbackPage, Error> {
    let notes: Vec<FeedbackRow> = db
        .all(
            &Select::all(&FEEDBACK)
                .order_by("at", Order::Desc)
                .limit(MAX_NOTES),
        )
        .await?;
    let replies: Vec<ReplyRow> = db
        .all(
            &Select::all(&REPLIES)
                .columns(&["feedback_id", "body", "author_name", "at"])
                .order_by("at", Order::Asc)
                .limit(MAX_REPLIES),
        )
        .await?;
    Ok(FeedbackPage {
        notes: rows::notes(notes, replies),
        may_set_state: admin,
    })
}

/// The rows `action` writes, or the answer refusing it.
async fn writes<D: FeedbackDb>(
    db: &D,
    author: Author<'_>,
    action: Action,
    now: u64,
) -> Result<Vec<Write>, ApiResponse> {
    let at = i64::try_from(now).unwrap_or(i64::MAX);
    let bad = |words: &str| ApiResponse::error(400, words);
    let (feedback_id, change, detail, write): (String, &str, Option<String>, Write) = match action {
        Action::Add {
            version,
            aligned,
            letter,
            tags,
            text,
            name,
            keep_out_of_repo,
        } => {
            check::version(&version).map_err(bad)?;
            check::letter(&letter).map_err(bad)?;
            let tags = check::tags(&tags).map_err(bad)?;
            let text = check::text(&text).map_err(bad)?;
            let id = check::id(&["note", author.sub, &now.to_string(), &letter, &text]);
            let insert = Insert::row(&FEEDBACK)
                .value("id", id.as_str())
                .value("version", version)
                .value("aligned", aligned)
                .value("letter", letter)
                .value("tags", tags)
                .value("body", text)
                .value("author_sub", author.sub)
                .value("author_name", check::name(&name))
                .value("at", at)
                .value("state", State::Open.as_str())
                .value("done_in", None::<String>)
                .value("keep_out_of_repo", keep_out_of_repo);
            (id, "added", None, insert.into())
        }
        Action::Reply { id, text, name } => {
            let text = check::text(&text).map_err(bad)?;
            exists(db, &id).await?;
            let reply_id = check::id(&["reply", author.sub, &now.to_string(), &id, &text]);
            let insert = Insert::row(&REPLIES)
                .value("id", reply_id)
                .value("feedback_id", id.as_str())
                .value("body", text)
                .value("author_sub", author.sub)
                .value("author_name", check::name(&name))
                .value("at", at);
            (id, "replied", None, insert.into())
        }
        Action::SetState { id, state, done_in } => {
            if !author.admin {
                return Err(ApiResponse::error(
                    403,
                    "only the admin changes where a note stands",
                ));
            }
            let done_in = match state {
                State::Done => {
                    let version = done_in.unwrap_or_default();
                    check::version(&version).map_err(bad)?;
                    Some(version)
                }
                State::Open | State::TakenUp => None,
            };
            exists(db, &id).await?;
            let detail = match &done_in {
                Some(version) => format!("done in {version}"),
                None => state.as_str().to_owned(),
            };
            let update = Update::rows(&FEEDBACK)
                .set("state", state.as_str())
                .set("done_in", done_in)
                .filter("id", Op::Eq, id.as_str());
            (id, "state", Some(detail), update.into())
        }
    };
    let history = Insert::row(&HISTORY)
        .value(
            "id",
            check::id(&[
                "history",
                author.sub,
                &now.to_string(),
                &feedback_id,
                change,
            ]),
        )
        .value("at", at)
        .value("actor_sub", author.sub)
        .value("feedback_id", feedback_id)
        .value("change", change)
        .value("detail", detail);
    Ok(vec![write, history.into()])
}

/// A 404 unless note `id` is there.
async fn exists<D: FeedbackDb>(db: &D, id: &str) -> Result<(), ApiResponse> {
    #[derive(serde::Deserialize)]
    struct Count {
        n: i64,
    }
    let count: Vec<Count> = db
        .all(&Select::all(&FEEDBACK).filter("id", Op::Eq, id).count())
        .await
        .map_err(|_| {
            ApiResponse::error(503, "the notes could not be read; try again in a minute")
        })?;
    if count.first().is_some_and(|c| c.n > 0) {
        Ok(())
    } else {
        Err(ApiResponse::error(404, "that note isn't there any more"))
    }
}

/// What a write that kept nothing answers.
fn saved_nothing(error: &Error) -> ApiResponse {
    match error {
        Error::OverBudget { .. } => ApiResponse::error(
            503,
            "Blue Eel has saved all it can for today; your note wasn't saved, so try again tomorrow",
        ),
        _ => ApiResponse::error(
            503,
            "your note wasn't saved; if you sent it twice, reload to see it, or try again in a minute",
        ),
    }
}

#[cfg(test)]
pub(crate) mod tests;
