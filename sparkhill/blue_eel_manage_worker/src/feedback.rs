//! Feedback on the letters (management app phase 4, plan sections 4 and
//! 6) and on the practice (expert feedback phase 2): an expert leaves a note on one letter at one lettering version,
//! or on the setup they just practiced with, tagged, and the other experts reply. Each note is *open*, *taken up*
//! (being worked on) or *done in* a later version, as the admin marks it.
//! Notes stay stored in Blue Eel (Jim, 2026-12-15: "All blue eel data
//! should stay in blue eel"), so `keep_out_of_repo` is always false now; the
//! column stays so no migration is needed. An agent reads them, without
//! names, only through [`crate::agent`]. Every change is also written to an
//! append-only history.
//!
//! The notes live in Blue Eel's own `jimhillr-blue-eel` D1 database
//! through `product_db` (decision 0021): declared [`tables`], typed queries
//! and the daily write budget. Nothing here is about a learner: only the
//! experts' own words, which they send on purpose.

pub(crate) mod check;
pub(crate) mod rows;
pub mod store;
pub mod tables;
pub mod wire;

use std::collections::HashSet;

use product_db::{Error, Insert, Op, Order, Select, Update, Write};

use crate::api::ApiResponse;
use crate::whats_new::wire::View;
use crate::whats_new::{Marks, count};
use rows::{FeedbackRow, LETTER, PRACTICE, ReplyRow};
use sparkhill_tracing::letters::{ALIGNED, LETTER_SET, Letters};
use store::FeedbackDb;
use tables::{FEEDBACK, HISTORY, REPLIES};
use wire::{Action, FeedbackPage, MAX_NOTES, Note, Practice, State};

/// The most replies the page gets in all.
const MAX_REPLIES: u32 = 5000;

/// What a read that failed says.
const UNREADABLE: &str = "the notes could not be read; try again in a minute";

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
    let Ok(marks) = Marks::for_list(db, author.sub, View::Feedback, now).await else {
        return ApiResponse::error(503, UNREADABLE);
    };
    match page(db, author.admin, &marks).await {
        Ok(page) => ApiResponse::json(200, &serde_json::json!(page)),
        Err(_) => ApiResponse::error(503, UNREADABLE),
    }
}

/// Every note, newest first, with its replies, and `marks` on what is new.
async fn page<D: FeedbackDb>(
    db: &D,
    admin: bool,
    marks: &Marks<'_>,
) -> Result<FeedbackPage, Error> {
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
                .columns(&["feedback_id", "body", "author_sub", "author_name", "at"])
                .order_by("at", Order::Asc)
                .limit(MAX_REPLIES),
        )
        .await?;
    Ok(FeedbackPage {
        notes: rows::notes(notes, replies, &moved(db, marks).await?, marks),
        may_set_state: admin,
    })
}

/// The IDs of the notes someone else moved since `marks`.
async fn moved<D: FeedbackDb>(db: &D, marks: &Marks<'_>) -> Result<HashSet<String>, Error> {
    #[derive(serde::Deserialize)]
    struct Moved {
        feedback_id: String,
        actor_sub: String,
        at: i64,
    }
    let moves: Vec<Moved> = db
        .all(
            &Select::all(&HISTORY)
                .columns(&["feedback_id", "actor_sub", "at"])
                .filter("change", Op::Eq, "state")
                .filter("at", Op::Gt, i64::try_from(marks.since).unwrap_or(i64::MAX))
                .order_by("at", Order::Desc)
                .limit(MAX_NOTES),
        )
        .await?;
    Ok(moves
        .into_iter()
        .filter(|m| marks.is_new(&m.actor_sub, m.at))
        .map(|m| m.feedback_id)
        .collect())
}

/// How many notes have something new by `marks`, and how many are new.
///
/// # Errors
///
/// The database's error.
pub async fn count_new<D: FeedbackDb>(db: &D, marks: &Marks<'_>) -> Result<(u32, u32), Error> {
    let notes = page(db, false, marks).await?.notes;
    Ok((count(&notes, Note::has_news), count(&notes, |n| n.new)))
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
            let new = NewNote {
                version,
                aligned,
                letter,
                tags,
                text,
                name: check::name(&name),
                keep_out_of_repo,
                practice: None,
            };
            let (id, insert) = new.row(author.sub, now);
            (id, "added", None, insert.into())
        }
        Action::AddPractice {
            tags,
            text,
            name,
            practice,
        } => {
            let new = NewNote::on_practice(&practice, &tags, &text, &name).map_err(bad)?;
            let (id, insert) = new.row(author.sub, now);
            (id, "added", None, insert.into())
        }
        Action::Reply { id, text, name } => {
            let text = check::text(&text).map_err(bad)?;
            kind_of(db, &id).await?;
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
            let kind = kind_of(db, &id).await?;
            let done_in = match state {
                // A note on the practice has no lettering version to be
                // answered in.
                State::Done if kind == PRACTICE => None,
                State::Done => {
                    let version = done_in.unwrap_or_default();
                    check::version(&version).map_err(bad)?;
                    Some(version)
                }
                State::Open | State::TakenUp => None,
            };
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

/// A new note, checked, before it is a row.
struct NewNote {
    version: String,
    aligned: bool,
    letter: String,
    tags: String,
    text: String,
    name: String,
    keep_out_of_repo: bool,
    /// A practice note's setup, as JSON.
    practice: Option<String>,
}

impl NewNote {
    /// A note on the practice set up as `practice`, whose lettering version
    /// and what was on screen fill the columns a letter's note has.
    fn on_practice(
        practice: &Practice,
        tags: &[String],
        text: &str,
        name: &str,
    ) -> Result<NewNote, &'static str> {
        check::practice(practice)?;
        let choice = |mode: &str, default: &'static str| {
            practice
                .modes
                .get(mode)
                .map_or(default, String::as_str)
                .to_owned()
        };
        let letters = Letters::parse(
            &choice(LETTER_SET.key, LETTER_SET.default),
            &choice(ALIGNED.key, ALIGNED.default),
        );
        Ok(NewNote {
            version: letters.set.as_str().to_owned(),
            aligned: letters.aligned,
            letter: practice.on_screen.clone().unwrap_or_default(),
            tags: check::practice_tags(tags)?,
            text: check::text(text)?,
            name: check::name(name),
            keep_out_of_repo: false,
            practice: Some(serde_json::json!(practice).to_string()),
        })
    }

    /// Its ID and row, written by `sub` at `now`.
    fn row(self, sub: &str, now: u64) -> (String, Insert) {
        let kind = if self.practice.is_some() {
            PRACTICE
        } else {
            LETTER
        };
        let id = check::id(&["note", sub, &now.to_string(), &self.letter, &self.text]);
        let insert = Insert::row(&FEEDBACK)
            .value("id", id.as_str())
            .value("version", self.version)
            .value("aligned", self.aligned)
            .value("letter", self.letter)
            .value("tags", self.tags)
            .value("body", self.text)
            .value("author_sub", sub)
            .value("author_name", self.name)
            .value("at", i64::try_from(now).unwrap_or(i64::MAX))
            .value("state", State::Open.as_str())
            .value("done_in", None::<String>)
            .value("keep_out_of_repo", self.keep_out_of_repo)
            .value("kind", kind)
            .value("practice", self.practice);
        (id, insert)
    }
}

/// Note `id`'s kind, or a 404 when it isn't there.
async fn kind_of<D: FeedbackDb>(db: &D, id: &str) -> Result<String, ApiResponse> {
    #[derive(serde::Deserialize)]
    struct Kind {
        kind: String,
    }
    let found: Vec<Kind> = db
        .all(
            &Select::all(&FEEDBACK)
                .columns(&["kind"])
                .filter("id", Op::Eq, id),
        )
        .await
        .map_err(|_| ApiResponse::error(503, UNREADABLE))?;
    found
        .into_iter()
        .next()
        .map(|k| k.kind)
        .ok_or_else(|| ApiResponse::error(404, "that note isn't there any more"))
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
