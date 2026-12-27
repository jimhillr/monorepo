//! What Blue Eel keeps about an adult themself, for the copy they may save
//! before they delete it (PRIV-205): their programs, school places and
//! shares, and an expert's notes, answers, tracings and appointment. It
//! joins `account.json` in the account export
//! ([`crate::guardians::rights::export`]), for a guardian, an educator and
//! an expert alike.
//!
//! It holds every row a delete takes that is theirs, and a test keeps the
//! two equal. What is a child's stays out: a guardian has it in their
//! learners' files, and a class's learners and a shared learner's practice
//! belong to those families. No other adult's account ID is in it.

use product_db::{Error, MAX_ANY_OF, Op, Order, Select, Table};
use serde::Deserialize;
use serde_json::{Map, Value};

use super::tables::{ACCESS_REQUESTS, APPOINTMENTS, FLAG_USERS};
use crate::asks::tables::ASKS;
use crate::feedback::store::FeedbackDb as Db;
use crate::feedback::tables::{FEEDBACK, REPLIES};
use crate::grants::tables::{FORMS, GRANTS, REQUESTS};
use crate::programs::tables::PROGRAMS;
use crate::questions::tables::{ANSWERS, REPLIES as ANSWER_REPLIES};
use crate::retention::tables::{OUTBOX, SEEN};
use crate::schools::tables::{CLASSES, SCHOOL_EDUCATORS, SCHOOLS};
use crate::tracings::tables::TRACINGS;
use crate::whats_new::tables::OPENED;

/// The most bytes of tracing files one copy carries, so the zip fits in
/// the Worker's memory. `account.json` lists every tracing either way.
const MAX_TRACING_BYTES: usize = 8 * 1024 * 1024;

/// One list in `account.json`.
struct Part {
    /// Its name there.
    name: &'static str,
    table: &'static Table,
    /// The column that says a row is theirs.
    owner: &'static str,
    /// What is shown, the time to order by last.
    columns: &'static [&'static str],
}

const fn part(
    name: &'static str,
    table: &'static Table,
    owner: &'static str,
    columns: &'static [&'static str],
) -> Part {
    Part {
        name,
        table,
        owner,
        columns,
    }
}

/// Every list but the schools and the tracings' files, which take more
/// than one query.
static PARTS: [Part; 17] = [
    part("sign_in", &SEEN, "sub", &["email", "seen_at"]),
    part(
        "programs",
        &PROGRAMS,
        "owner_sub",
        &["name", "practice", "technique", "changed_at", "made_at"],
    ),
    part(
        "shares_with_you",
        &GRANTS,
        "grantee_sub",
        &["kind", "scopes", "email", "expires_at", "approved_at"],
    ),
    part(
        "share_requests_for_you",
        &REQUESTS,
        "grantee_sub",
        &["via", "kind", "scopes", "email", "expires_at", "made_at"],
    ),
    part(
        "share_requests_by_you",
        &REQUESTS,
        "asked_by",
        &["via", "kind", "scopes", "email", "expires_at", "made_at"],
    ),
    part(
        "consent_forms_you_uploaded",
        &FORMS,
        "grantee_sub",
        &[
            "method",
            "content_type",
            "bytes",
            "sha256",
            "wording",
            "confirmed_at",
        ],
    ),
    part(
        "emails_waiting",
        &OUTBOX,
        "to_sub",
        &["notice", "nickname", "about", "until_at", "made_at"],
    ),
    part(
        "expert_request",
        &ACCESS_REQUESTS,
        "sub",
        &["email", "requested_at"],
    ),
    part(
        "expert_note_and_agreement",
        &ASKS,
        "sub",
        &["note", "declined_at", "agreed_at", "agreement", "asked_at"],
    ),
    part(
        "appointment",
        &APPOINTMENTS,
        "sub",
        &["relation", "email", "appointed_at"],
    ),
    part(
        "features_chosen_for_you",
        &FLAG_USERS,
        "sub",
        &["flag", "choice", "why", "expires_at", "set_at"],
    ),
    part(
        "notes",
        &FEEDBACK,
        "author_sub",
        &[
            "id",
            "kind",
            "version",
            "aligned",
            "letter",
            "tags",
            "body",
            "practice",
            "author_name",
            "state",
            "done_in",
            "keep_out_of_repo",
            "at",
        ],
    ),
    part(
        "replies_to_notes",
        &REPLIES,
        "author_sub",
        &["feedback_id", "body", "author_name", "at"],
    ),
    part(
        "answers",
        &ANSWERS,
        "author_sub",
        &[
            "id",
            "question_id",
            "choice",
            "body",
            "practice",
            "author_name",
            "at",
        ],
    ),
    part(
        "replies_to_answers",
        &ANSWER_REPLIES,
        "author_sub",
        &["answer_id", "body", "author_name", "at"],
    ),
    part(
        "tracings",
        &TRACINGS,
        "uploaded_by",
        &[
            "id",
            "version",
            "aligned",
            "expression",
            "technique",
            "label",
            "reason",
            "state",
            "at",
        ],
    ),
    part(
        "last_opened",
        &OPENED,
        "sub",
        &["view", "questions", "since", "opened_at"],
    ),
];

#[derive(Deserialize)]
struct PlaceRow {
    school_id: String,
    since: i64,
}

#[derive(Deserialize)]
struct FileRow {
    id: String,
    expression: String,
    file: String,
}

/// The rest of `sub`'s `account.json`, a list for each kind of thing kept,
/// and each tracing they uploaded as its own file.
///
/// # Errors
///
/// The database's.
pub async fn of<D: Db>(
    db: &D,
    sub: &str,
) -> Result<(Map<String, Value>, Vec<(String, Vec<u8>)>), Error> {
    let mut lists = Map::new();
    for part in &PARTS {
        let mut query =
            Select::all(part.table)
                .columns(part.columns)
                .filter(part.owner, Op::Eq, sub);
        if let Some(time) = part.columns.last() {
            query = query.order_by(time, Order::Asc);
        }
        let mut rows: Vec<Value> = db.all(&query).await?;
        rows.iter_mut().for_each(unfold);
        lists.insert(part.name.to_owned(), rows.into());
    }
    lists.insert("schools".to_owned(), schools(db, sub).await?.into());
    let (files, left_out) = tracing_files(db, &lists["tracings"]).await?;
    if left_out > 0 {
        lists.insert("tracings_without_their_file".to_owned(), left_out.into());
    }
    Ok((lists, files))
}

/// Reads the columns kept as JSON text back into JSON.
fn unfold(row: &mut Value) {
    for column in ["practice", "questions"] {
        // A program's `practice` is its letters and words, not JSON.
        let read = row.get(column).and_then(Value::as_str);
        if let Some(json @ Value::Object(_)) = read.and_then(|t| serde_json::from_str(t).ok()) {
            row[column] = json;
        }
    }
}

/// The schools `sub` teaches at, with the terms agreed for each and its
/// classes, never who is in them.
async fn schools<D: Db>(db: &D, sub: &str) -> Result<Vec<Value>, Error> {
    let places: Vec<PlaceRow> = db
        .all(
            &Select::all(&SCHOOL_EDUCATORS)
                .columns(&["school_id", "since"])
                .filter("educator_sub", Op::Eq, sub)
                .order_by("since", Order::Asc),
        )
        .await?;
    let mut found = Vec::new();
    for place in places {
        let rows: Vec<Value> = db
            .all(
                &Select::all(&SCHOOLS)
                    .columns(&["name", "terms", "agreed_at", "made_at"])
                    .filter("school_id", Op::Eq, place.school_id.as_str()),
            )
            .await?;
        let Some(mut school) = rows.into_iter().next() else {
            continue;
        };
        let classes: Vec<Value> = db
            .all(
                &Select::all(&CLASSES)
                    .columns(&["name", "school_year", "made_at"])
                    .filter("school_id", Op::Eq, place.school_id.as_str())
                    .order_by("made_at", Order::Asc),
            )
            .await?;
        school["you_joined_at"] = place.since.into();
        school["classes"] = classes.into();
        found.push(school);
    }
    Ok(found)
}

/// Each of `tracings`' files as the expert uploaded it, up to
/// [`MAX_TRACING_BYTES`], and how many that left out.
async fn tracing_files<D: Db>(
    db: &D,
    tracings: &Value,
) -> Result<(Vec<(String, Vec<u8>)>, usize), Error> {
    let ids: Vec<&str> = tracings
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["id"].as_str())
        .collect();
    let query = Select::all(&TRACINGS).columns(&["id", "expression", "file"]);
    let mut files = Vec::new();
    let mut bytes = 0;
    for lot in ids.chunks(MAX_ANY_OF) {
        let rows: Vec<FileRow> = db.all_of(&query, "id", lot).await?;
        for row in rows {
            bytes += row.file.len();
            if bytes > MAX_TRACING_BYTES {
                let left_out = ids.len() - files.len();
                return Ok((files, left_out));
            }
            let name = format!("tracings/{}-{}.json", row.expression, row.id);
            files.push((name, row.file.into_bytes()));
        }
    }
    let left_out = ids.len() - files.len();
    Ok((files, left_out))
}

#[cfg(test)]
mod tests;
