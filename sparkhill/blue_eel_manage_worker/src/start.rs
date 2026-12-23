//! Start here (expert feedback phase 3, `../issues/README.md#expert-feedback`):
//! how far the signed-in expert has got with the three things Blue Eel
//! needs from them, for the one page a new expert starts on. It counts
//! what they already sent (answers to the open questions, notes on the
//! letters at the newest lettering version, and labeled tracings a
//! letter), so nothing new is kept. It answers only the caller's own
//! counts, never anyone's words.

pub mod wire;

use std::collections::{BTreeMap, BTreeSet};

use product_db::{Error, Op, Select};
use serde::Deserialize;
use sparkhill_tracing::letters::LetterSet;

use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb;
use crate::feedback::tables::FEEDBACK;
use crate::questions::bank;
use crate::questions::tables::{ANSWERS, OUTCOMES};
use crate::tracings::tables::TRACINGS;
use wire::{EACH, Letters, Progress, Questions, Tracings};

/// The letters an expert is asked to trace: small and capital.
const LETTERS: u32 = 52;

/// The most of one expert's tracings counted: far past [`EACH`] for every
/// letter, so a full set always reads as done.
const MAX_COUNTED: u32 = 10_000;

/// What a read that failed says.
pub const UNREADABLE: &str = "your progress could not be read; try again in a minute";

/// `GET` the progress of `sub`, an expert or the admin, already checked.
pub async fn handle<D: FeedbackDb>(db: &D, sub: &str) -> ApiResponse {
    match progress(db, sub).await {
        Some(progress) => ApiResponse::json(200, &serde_json::json!(progress)),
        None => ApiResponse::error(503, UNREADABLE),
    }
}

/// What `sub` has sent so far; `None` when it couldn't be read.
async fn progress<D: FeedbackDb>(db: &D, sub: &str) -> Option<Progress> {
    Some(Progress {
        questions: questions(db, sub).await?,
        letters: letters(db, sub).await.ok()?,
        tracings: tracings(db, sub).await.ok()?,
    })
}

#[derive(Deserialize)]
struct Asked {
    question_id: String,
}

/// The open questions, and how many of them `sub` answered.
async fn questions<D: FeedbackDb>(db: &D, sub: &str) -> Option<Questions> {
    let closed: Vec<Asked> = db
        .all(&Select::all(&OUTCOMES).columns(&["question_id"]))
        .await
        .ok()?;
    let answered: Vec<Asked> = db
        .all(
            &Select::all(&ANSWERS)
                .columns(&["question_id"])
                .filter("author_sub", Op::Eq, sub),
        )
        .await
        .ok()?;
    let ids = |rows: Vec<Asked>| -> BTreeSet<String> {
        rows.into_iter().map(|row| row.question_id).collect()
    };
    let (closed, answered) = (ids(closed), ids(answered));
    let open: Vec<String> = bank::questions()
        .ok()?
        .into_iter()
        .map(|q| q.id)
        .filter(|id| !closed.contains(id))
        .collect();
    Some(Questions {
        open: count(open.len()),
        answered: count(open.iter().filter(|id| answered.contains(*id)).count()),
    })
}

/// `sub`'s notes on the letters at the newest lettering version. A note on
/// the practice isn't one.
async fn letters<D: FeedbackDb>(db: &D, sub: &str) -> Result<Letters, Error> {
    #[derive(Deserialize)]
    struct Count {
        n: u32,
    }
    let version = LetterSet::LATEST.as_str();
    let rows: Vec<Count> = db
        .all(
            &Select::all(&FEEDBACK)
                .filter("author_sub", Op::Eq, sub)
                .filter("kind", Op::Eq, "letter")
                .filter("version", Op::Eq, version)
                .count(),
        )
        .await?;
    Ok(Letters {
        version: version.to_owned(),
        notes: rows.first().map_or(0, |row| row.n),
    })
}

/// `sub`'s uploaded tracings, and how many letters have enough. A traced
/// word counts as uploaded, for no letter.
async fn tracings<D: FeedbackDb>(db: &D, sub: &str) -> Result<Tracings, Error> {
    #[derive(Deserialize)]
    struct Traced {
        expression: String,
    }
    let rows: Vec<Traced> = db
        .all(
            &Select::all(&TRACINGS)
                .columns(&["expression"])
                .filter("uploaded_by", Op::Eq, sub)
                .limit(MAX_COUNTED),
        )
        .await?;
    let uploaded = count(rows.len());
    let mut of_letter: BTreeMap<String, u32> = BTreeMap::new();
    for row in rows {
        if row.expression.len() == 1 {
            *of_letter.entry(row.expression).or_default() += 1;
        }
    }
    Ok(Tracings {
        uploaded,
        letters_done: count(of_letter.values().filter(|n| **n >= EACH).count()),
        letters: LETTERS,
    })
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests;
