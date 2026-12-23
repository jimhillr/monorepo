//! What's new (expert feedback phase 3, `../issues/README.md#expert-feedback`):
//! what came in on Questions and Feedback since the signed-in expert, or
//! the admin, last opened each. The left bar counts it, the lists mark it,
//! and the admin's pages say how many answers and notes wait. In the app
//! only: nothing is emailed or pushed.
//!
//! One row an account and view ([`tables::OPENED`]) keeps when they opened
//! it, so the marks are the same on every device. Someone's own words are
//! never new to them. The lists mark what came in since the visit
//! *before*, and opening a view again within [`VISIT_SECS`] is the same
//! visit, so a reload (which signs everyone out) keeps the marks; the
//! left bar counts from the last opening, so its count goes at once.

pub mod tables;
#[cfg(test)]
mod tests;
pub mod wire;

use std::collections::BTreeMap;

use product_db::{Delete, Error, Insert, Op, Select};
use serde::Deserialize;

use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb;
use crate::guardians::{at, seconds};
use crate::questions::bank;
use crate::{asks, feedback, questions};
use tables::OPENED;
use wire::{News, Opened, View};

/// How long after an opening another one is still the same visit.
pub const VISIT_SECS: u64 = 30 * 60;

/// What a read that failed says.
pub const UNREADABLE: &str = "what's new could not be read; try again in a minute";

impl View {
    /// How it is stored.
    fn as_str(self) -> &'static str {
        match self {
            View::Questions => "questions",
            View::Feedback => "feedback",
        }
    }
}

#[derive(Debug, Deserialize)]
struct OpenedRow {
    opened_at: i64,
    since: i64,
    questions: Option<String>,
}

/// One account's last look at one view.
#[derive(Debug, Default)]
struct Look {
    /// `None` until they first open it.
    opened_at: Option<u64>,
    /// The opening of the visit before; until there was one, when they
    /// became an expert.
    since: u64,
    /// When they first saw each question.
    questions: BTreeMap<String, u64>,
}

impl Look {
    /// `sub`'s last look at `view`.
    async fn read<D: FeedbackDb>(db: &D, sub: &str, view: View) -> Result<Look, Error> {
        let rows: Vec<OpenedRow> = db
            .all(
                &Select::all(&OPENED)
                    .columns(&["opened_at", "since", "questions"])
                    .filter("sub", Op::Eq, sub)
                    .filter("view", Op::Eq, view.as_str()),
            )
            .await?;
        Ok(match rows.into_iter().next() {
            Some(row) => Look {
                opened_at: Some(seconds(row.opened_at)),
                since: seconds(row.since),
                questions: row
                    .questions
                    .and_then(|q| serde_json::from_str(&q).ok())
                    .unwrap_or_default(),
            },
            // What came in before they joined isn't news to them.
            None => Look {
                since: asks::agreed_at(db, sub).await?.unwrap_or(0),
                ..Look::default()
            },
        })
    }

    /// The time an opening at `now` marks from.
    fn visit_since(&self, now: u64) -> u64 {
        match self.opened_at {
            Some(opened) if now.saturating_sub(opened) > VISIT_SECS => opened,
            _ => self.since,
        }
    }
}

/// What is new to one account in one view: whatever someone else sent
/// after a time.
#[derive(Debug)]
pub struct Marks<'a> {
    sub: &'a str,
    pub since: u64,
    questions: BTreeMap<String, u64>,
}

impl<'a> Marks<'a> {
    /// What the list at `view` marks for `sub` at `now`: the same before
    /// and after the app says it was opened.
    ///
    /// # Errors
    ///
    /// The database's error.
    pub async fn for_list<D: FeedbackDb>(
        db: &D,
        sub: &'a str,
        view: View,
        now: u64,
    ) -> Result<Marks<'a>, Error> {
        let look = Look::read(db, sub, view).await?;
        Ok(Marks {
            sub,
            since: look.visit_since(now),
            questions: look.questions,
        })
    }

    /// What the left bar counts beside `view` for `sub`: since they last
    /// opened it.
    async fn for_count<D: FeedbackDb>(
        db: &D,
        sub: &'a str,
        view: View,
    ) -> Result<Marks<'a>, Error> {
        let look = Look::read(db, sub, view).await?;
        Ok(Marks {
            sub,
            since: look.opened_at.unwrap_or(look.since),
            questions: look.questions,
        })
    }

    /// Whether something `by` sent at `sent` is new to them.
    #[must_use]
    pub fn is_new(&self, by: &str, sent: i64) -> bool {
        !self.own(by) && seconds(sent) > self.since
    }

    /// Whether `by` is the account itself.
    #[must_use]
    pub fn own(&self, by: &str) -> bool {
        by == self.sub
    }

    /// Whether question `id` is new to them: never seen, or first seen on
    /// this visit.
    #[must_use]
    pub fn new_question(&self, id: &str) -> bool {
        self.questions.get(id).is_none_or(|seen| *seen > self.since)
    }
}

/// `GET` the news for `sub`, an expert or the admin, already checked, or
/// `POST` that they opened a view and answer the news after it.
pub async fn handle<D: FeedbackDb>(
    db: &D,
    sub: &str,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    if method == "POST" {
        let Ok(Opened { opened }) = serde_json::from_str(body) else {
            return ApiResponse::error(400, "that isn't one of the views with news");
        };
        if open(db, sub, opened, now).await.is_err() {
            return ApiResponse::error(503, UNREADABLE);
        }
    }
    match news(db, sub).await {
        Ok(news) => ApiResponse::json(200, &serde_json::json!(news)),
        Err(_) => ApiResponse::error(503, UNREADABLE),
    }
}

/// Keeps that `sub` opened `view` at `now`.
async fn open<D: FeedbackDb>(db: &D, sub: &str, view: View, now: u64) -> Result<(), Error> {
    let look = Look::read(db, sub, view).await?;
    let since = look.visit_since(now);
    let seen = match view {
        View::Questions => {
            // Only the questions the file still has, so the row stays small.
            let seen: BTreeMap<String, u64> = bank::questions()
                .unwrap_or_default()
                .into_iter()
                .map(|q| {
                    let first = look.questions.get(&q.id).copied().unwrap_or(now);
                    (q.id, first)
                })
                .collect();
            Some(serde_json::json!(seen).to_string())
        }
        View::Feedback => None,
    };
    let row = Insert::row(&OPENED)
        .value("sub", sub)
        .value("view", view.as_str())
        .value("opened_at", at(now))
        .value("since", at(since))
        .value("questions", seen)
        .or_update(&["opened_at", "since", "questions"]);
    db.write(&[row.into()]).await
}

/// What is new to `sub`, counted from the lists' own marks, so a count
/// never disagrees with its list.
async fn news<D: FeedbackDb>(db: &D, sub: &str) -> Result<News, Error> {
    let marks = Marks::for_count(db, sub, View::Questions).await?;
    let (questions, answers) = questions::count_new(db, &marks).await?;
    let marks = Marks::for_count(db, sub, View::Feedback).await?;
    let (feedback, notes) = feedback::count_new(db, &marks).await?;
    Ok(News {
        questions,
        feedback,
        answers,
        notes,
    })
}

/// Forgets when `sub` opened anything, once the admin removed them. Best
/// effort, like the rest of a removal: what is left answers nothing.
pub async fn forget<D: FeedbackDb>(db: &D, sub: &str) {
    let rows = Delete::rows(&OPENED).filter("sub", Op::Eq, sub);
    let _ = db.write(&[rows.into()]).await;
}

/// How many of `items` are `new`.
pub(crate) fn count<T>(items: &[T], new: impl Fn(&T) -> bool) -> u32 {
    u32::try_from(items.iter().filter(|i| new(i)).count()).unwrap_or(u32::MAX)
}
