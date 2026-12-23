//! The scorecard of the experts' uploaded tracings: how often each of Blue
//! Eel's tracing checks agrees with their labels, a letter at a time
//! (`../issues/README.md#expert-feedback`). The tracings stay in Blue Eel's
//! database (Jim, 2026-12-15), so they are scored here, and the answer is
//! counts only: never a recording, a file, an ID or who sent one.
//!
//! Each tracing is scored once, when it is uploaded, and the result is kept
//! beside it ([`tables::SCORES`]) with the version of the checks
//! ([`CHECKS`]). Tracings from before this, or scored by older checks, are
//! scored at most [`BATCH`] a read, so no read does much work; `waiting`
//! says how many are left.

pub mod tables;
#[cfg(test)]
mod tests;
pub mod wire;

use std::collections::{BTreeMap, HashMap};

use product_db::{Error, Insert, Op, Order, Select, Write};
use serde::Deserialize;
use sparkhill_tracing::agreement::{CHECKS, Passed, passed};
use sparkhill_tracing::labelled::LabelledTracing;
use sparkhill_tracing::letters::{LetterSet, Letters};

use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb;
use crate::tracings::tables::TRACINGS;
use tables::SCORES;
use wire::{Agreement, Row, Scorecard};

/// The most tracings one read scores: about 1 ms each.
pub const BATCH: u32 = 25;

/// The most tracings counted, newest first: 52 letters, 10 each, from 19
/// experts.
const MAX_COUNTED: u32 = 10_000;

/// What a read that failed says.
pub const UNREADABLE: &str = "the scorecard could not be read; try again in a minute";

/// `GET` the scorecard, for an expert or the admin, already checked.
pub async fn handle<D: FeedbackDb>(db: &D) -> ApiResponse {
    match scorecard(db).await {
        Ok(scorecard) => ApiResponse::json(200, &serde_json::json!(scorecard)),
        Err(_) => ApiResponse::error(503, UNREADABLE),
    }
}

/// One kept tracing, without its file.
#[derive(Debug, Deserialize)]
struct Kept {
    id: String,
    version: String,
    aligned: i64,
    expression: String,
    label: String,
}

async fn scorecard<D: FeedbackDb>(db: &D) -> Result<Scorecard, Error> {
    let kept: Vec<Kept> = db
        .all(
            &Select::all(&TRACINGS)
                .columns(&["id", "version", "aligned", "expression", "label"])
                .order_by("at", Order::Desc)
                .limit(MAX_COUNTED),
        )
        .await?;
    let mut scores = scores(db).await?;
    // The first by ID that has no score, so one read by ID finds it and
    // those after it.
    let first = kept
        .iter()
        .map(|t| t.id.as_str())
        .filter(|id| !scores.contains_key(*id))
        .min();
    if let Some(first) = first {
        score_from(db, first, &mut scores).await?;
    }
    Ok(count(&kept, &scores))
}

/// What today's checks said, by tracing ID.
async fn scores<D: FeedbackDb>(db: &D) -> Result<HashMap<String, Passed>, Error> {
    #[derive(Deserialize)]
    struct Scored {
        tracing_id: String,
        points: i64,
        curves: i64,
    }
    let rows: Vec<Scored> = db
        .all(
            &Select::all(&SCORES)
                .columns(&["tracing_id", "points", "curves"])
                .filter("checks", Op::Eq, CHECKS),
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let passed = Passed {
                points: row.points != 0,
                curves: row.curves != 0,
            };
            (row.tracing_id, passed)
        })
        .collect())
}

/// Scores the unscored of the [`BATCH`] tracings from ID `first` on, adds
/// them to `scores` and keeps them. When they can't be kept (the day's
/// writes are spent), they still count in this answer, and the next read
/// scores them again.
async fn score_from<D: FeedbackDb>(
    db: &D,
    first: &str,
    scores: &mut HashMap<String, Passed>,
) -> Result<(), Error> {
    #[derive(Deserialize)]
    struct Unscored {
        id: String,
        version: String,
        aligned: i64,
        file: String,
    }
    let files: Vec<Unscored> = db
        .all(
            &Select::all(&TRACINGS)
                .columns(&["id", "version", "aligned", "file"])
                .filter("id", Op::Ge, first)
                .order_by("id", Order::Asc)
                .limit(BATCH),
        )
        .await?;
    let mut writes = Vec::new();
    for file in files {
        if scores.contains_key(&file.id) {
            continue;
        }
        let result = result(&file.version, file.aligned != 0, &file.file);
        writes.push(keep(&file.id, result));
        scores.insert(file.id, result);
    }
    let _ = db.write(&writes).await;
    Ok(())
}

/// What each check says of the kept `file`, traced over `version`'s
/// letters. A file that doesn't read passes neither.
fn result(version: &str, aligned: bool, file: &str) -> Passed {
    let letters = Letters {
        set: LetterSet::parse(version),
        aligned,
    };
    serde_json::from_str::<LabelledTracing>(file)
        .map_or_else(|_| Passed::default(), |tracing| passed(&tracing, letters))
}

fn keep(id: &str, result: Passed) -> Write {
    Insert::row(&SCORES)
        .value("tracing_id", id)
        .value("checks", CHECKS)
        .value("points", result.points)
        .value("curves", result.curves)
        .or_update(&["checks", "points", "curves"])
        .into()
}

/// The write that keeps the score of an upload, in the same transaction as
/// the tracing itself.
pub(crate) fn scored(id: &str, version: &str, aligned: bool, file: &str) -> Write {
    keep(id, result(version, aligned, file))
}

/// The scored tracings counted by lettering version and letter.
fn count(kept: &[Kept], scores: &HashMap<String, Passed>) -> Scorecard {
    let mut rows: BTreeMap<(&str, bool, &str), Row> = BTreeMap::new();
    let mut waiting = 0;
    for tracing in kept {
        let Some(passed) = scores.get(&tracing.id) else {
            waiting += 1;
            continue;
        };
        let aligned = tracing.aligned != 0;
        let row = rows
            .entry((&tracing.version, aligned, &tracing.expression))
            .or_insert_with(|| Row {
                version: tracing.version.clone(),
                aligned,
                expression: tracing.expression.clone(),
                right: 0,
                wrong: 0,
                points: Agreement::default(),
                curves: Agreement::default(),
            });
        let right = tracing.label == "right";
        if right {
            row.right += 1;
        } else {
            row.wrong += 1;
        }
        add(&mut row.points, passed.points, right);
        add(&mut row.curves, passed.curves, right);
    }
    Scorecard {
        rows: rows.into_values().collect(),
        waiting,
    }
}

/// Counts a tracing the check `passed` and the experts call `right`.
fn add(agreement: &mut Agreement, passed: bool, right: bool) {
    match (passed, right) {
        (true, false) => agreement.wrong_passes += 1,
        (false, true) => agreement.wrong_misses += 1,
        _ => agreement.agreed += 1,
    }
}
