//! Tracing uploads (management app phase 5, plan sections 4 and 6): an
//! expert uploads tracing files saved in Blue Eel's `compare` mode, labeled
//! right or wrong, and the Worker keeps each one that is exactly the
//! labeled format ([`check`]) in Blue Eel's own `jimhillr-blue-eel`
//! database through `product_db`. They stay there: nothing copies them
//! to the repo (Jim, 2026-12-15: "I don't think we need the tracing data
//! in the repo").
//!
//! Only adults' own tracings, with no names (Jim, 2026-12-06): the page
//! says so, and the Worker refuses any file with a field the format doesn't
//! have. Nothing here is about a learner: a learner's practice never comes
//! this way. Every upload is also written to an append-only history.

pub(crate) mod check;
pub mod tables;
pub mod wire;

use product_db::{Error, Insert, Op, Order, Select, Write};
use serde::Deserialize;

use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb;
use crate::scorecard;
use check::Checked;
use tables::{HISTORY, TRACINGS};
use wire::{
    FileResult, MAX_FILE_BYTES, MAX_FILES, MAX_LISTED, Outcome, State, Tracing, TracingsPage,
    Upload,
};

/// The longest upload body: every file at its limit, with room for the
/// JSON around them.
pub const MAX_BODY: usize = MAX_FILES * (MAX_FILE_BYTES * 2 + 512);

/// The longest file name kept in an answer, in characters.
const MAX_NAME: usize = 120;

/// `GET` the tracings, or `POST` an [`Upload`] and answer what became of
/// each file with the tracings after it. `sub` is an expert or the admin,
/// already checked.
pub async fn handle<D: FeedbackDb>(
    db: &D,
    sub: &str,
    method: &str,
    body: &str,
    now: u64,
) -> ApiResponse {
    let results = if method == "POST" {
        match upload(db, sub, body, now).await {
            Ok(results) => results,
            Err(refusal) => return refusal,
        }
    } else {
        Vec::new()
    };
    match list(db, sub).await {
        Ok(tracings) => {
            ApiResponse::json(200, &serde_json::json!(TracingsPage { tracings, results }))
        }
        Err(_) => ApiResponse::error(503, "the tracings could not be read; try again in a minute"),
    }
}

/// Check every file of the upload in `body` and keep those that pass, in
/// one write.
async fn upload<D: FeedbackDb>(
    db: &D,
    sub: &str,
    body: &str,
    now: u64,
) -> Result<Vec<FileResult>, ApiResponse> {
    if body.len() > MAX_BODY {
        return Err(ApiResponse::error(
            413,
            "that is too much at once; upload at most 20 files",
        ));
    }
    let Ok(Upload { files }) = serde_json::from_str::<Upload>(body) else {
        return Err(ApiResponse::error(
            400,
            "that isn't an upload of tracing files",
        ));
    };
    if files.is_empty() {
        return Err(ApiResponse::error(400, "pick at least one tracing file"));
    }
    if files.len() > MAX_FILES {
        return Err(ApiResponse::error(400, "upload at most 20 files at a time"));
    }
    let at = i64::try_from(now).unwrap_or(i64::MAX);
    let mut results = Vec::with_capacity(files.len());
    let mut writes = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    for file in files {
        let name: String = file
            .name
            .chars()
            .filter(|c| !c.is_control())
            .take(MAX_NAME)
            .collect();
        let outcome = match check::file(&file.text) {
            Err(why) => Err(why),
            Ok(checked) => {
                if kept.contains(&checked.id) || there(db, &checked.id).await? {
                    Ok(Outcome::AlreadyThere)
                } else {
                    writes.extend(rows(&checked, sub, at));
                    kept.push(checked.id);
                    Ok(Outcome::Saved)
                }
            }
        };
        results.push(match outcome {
            Ok(outcome) => FileResult {
                name,
                outcome,
                why: None,
            },
            Err(why) => FileResult {
                name,
                outcome: Outcome::Refused,
                why: Some(sentence(why)),
            },
        });
    }
    if !writes.is_empty()
        && let Err(error) = db.write(&writes).await
    {
        return Err(saved_nothing(&error));
    }
    Ok(results)
}

/// The tracing's row, its history line and what the checks say of it.
pub(crate) fn rows(checked: &Checked, sub: &str, at: i64) -> [Write; 3] {
    let tracing = Insert::row(&TRACINGS)
        .value("id", checked.id.as_str())
        .value("version", checked.version.as_str())
        .value("aligned", checked.aligned)
        .value("expression", checked.expression.as_str())
        .value("technique", checked.technique.as_str())
        .value("label", checked.label.as_str())
        .value("reason", checked.reason.clone())
        .value("file", checked.file.as_str())
        .value("uploaded_by", sub)
        .value("at", at)
        .value("state", State::New.as_str());
    let history = Insert::row(&HISTORY)
        // With the time: a tracing erased with its owner's account may be
        // uploaded again.
        .value("id", format!("uploaded-{}-{at}", checked.id))
        .value("at", at)
        .value("actor_sub", sub)
        .value("tracing_id", checked.id.as_str())
        .value("change", "uploaded");
    let score = scorecard::scored(
        &checked.id,
        &checked.version,
        checked.aligned,
        &checked.file,
    );
    [tracing.into(), history.into(), score]
}

/// Whether tracing `id` is already kept, hidden with a deleted account's
/// rows or not: the ID is the key either way.
async fn there<D: FeedbackDb>(db: &D, id: &str) -> Result<bool, ApiResponse> {
    #[derive(Deserialize)]
    struct Count {
        n: i64,
    }
    let count: Vec<Count> = db
        .all(
            &Select::all(&TRACINGS)
                .including_deleted()
                .filter("id", Op::Eq, id)
                .count(),
        )
        .await
        .map_err(|_| {
            ApiResponse::error(503, "the tracings could not be read; try again in a minute")
        })?;
    Ok(count.first().is_some_and(|c| c.n > 0))
}

#[derive(Debug, Deserialize)]
struct Row {
    id: String,
    version: String,
    aligned: i64,
    expression: String,
    technique: String,
    label: String,
    reason: Option<String>,
    uploaded_by: String,
    at: i64,
    state: String,
}

/// The tracings, newest first, without their recordings.
async fn list<D: FeedbackDb>(db: &D, sub: &str) -> Result<Vec<Tracing>, Error> {
    let rows: Vec<Row> = db
        .all(
            &Select::all(&TRACINGS)
                .columns(&[
                    "id",
                    "version",
                    "aligned",
                    "expression",
                    "technique",
                    "label",
                    "reason",
                    "uploaded_by",
                    "at",
                    "state",
                ])
                .order_by("at", Order::Desc)
                .limit(MAX_LISTED),
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| Tracing {
            yours: row.uploaded_by == sub,
            id: row.id,
            version: row.version,
            aligned: row.aligned != 0,
            expression: row.expression,
            technique: row.technique,
            label: row.label,
            reason: row.reason,
            at: u64::try_from(row.at).unwrap_or_default(),
            state: State::parse(&row.state),
        })
        .collect())
}

/// `text` with a capital first letter and a full stop.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().collect());
    out.push_str(chars.as_str());
    out.push('.');
    out
}

/// What an upload that kept nothing answers.
fn saved_nothing(error: &Error) -> ApiResponse {
    match error {
        Error::OverBudget { .. } => ApiResponse::error(
            503,
            "Blue Eel has saved all it can for today; nothing was saved, so try again tomorrow",
        ),
        _ => ApiResponse::error(
            503,
            "nothing was saved; reload to see what is there, or try again in a minute",
        ),
    }
}

#[cfg(test)]
mod tests;
