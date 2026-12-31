//! A shared learner's practice, kept for the grants that carry it
//! (sparkhill decision 0006 item 5).
//!
//! During a guardian's learner session Blue Eel sends each finished
//! tracing with the guardian's token and the learner's ID
//! ([`crate::sessions::wire::SessionAction::Practice`]), without the
//! drawing when no live grant carries `drawings` ([`kept_for`]). It is
//! kept only
//! for each live grant on that learner that carries `progress` (tries and
//! passes per letter or word, [`LETTERS`]) or `drawings` (the newest
//! [`KEEP_PER_EXPRESSION`] of each, [`DRAWINGS`]), and was approved under
//! a learner notice that names these tables ([`PRACTICE_NOTICE`]). With
//! no such grant nothing is kept, and nothing is ever kept for a grant
//! from before it went live: a grant going live again starts empty.
//!
//! The grantee sees their grant's practice when they open the learner
//! ([`for_grant`]); the guardian sees all of it on the learner's Data page
//! and export ([`for_data`]). It goes with the grant: revoked, the
//! learner deleted, the approving guardian leaving, the grantee's account
//! deleted, the admin removing an expert, and in the restore replay
//! (`restore/replay-deletes.sql`).

use product_db::{Delete, Insert, Op, Order, Select, Write};
use serde::Deserialize;

use super::tables::{DRAWINGS, GRANTS, LETTERS};
use super::wire::Scope;
use super::{Db, check};
use crate::api::ApiResponse;
use crate::programs::tables::GRANT_PROGRAMS;

use crate::feedback::check::id as row_id;
use crate::guardians::{at, not_saved, seconds, unreadable};
use crate::progress::{
    DataPractice, KEEP_PER_EXPRESSION, LetterProgress, Practice, Recording, SharedTracing, Tracing,
};

/// The first learner notice version that names [`LETTERS`] and
/// [`DRAWINGS`]: a grant approved under an older one keeps no practice
/// until a guardian renews it under this one or later.
pub const PRACTICE_NOTICE: u32 = 8;

/// The most drawings one grant's page shows: a few hundred letters and
/// words at three drawings each.
const MAX_DRAWINGS: u32 = 300;

/// A live grant on the learner, with what a tracing needs.
#[derive(Debug, Deserialize)]
struct Covering {
    grant_id: String,
    grantee_sub: String,
    approved_by: String,
    scopes: String,
    notice: i64,
}

#[derive(Debug, Deserialize)]
struct LetterRow {
    expression: String,
    level: String,
    tries: i64,
    passes: i64,
    last_at: i64,
}

#[derive(Debug, Deserialize)]
struct DrawingRow {
    id: String,
    expression: String,
    at: i64,
    passed: i64,
    technique: String,
    lettering: String,
    recording: String,
}

/// The live grants on `learner` at `now` that keep practice, each with
/// what it keeps.
async fn covering<D: Db>(
    db: &D,
    learner: &str,
    now: u64,
) -> Result<Vec<(Covering, Vec<Scope>)>, ApiResponse> {
    let rows: Vec<Covering> = db
        .all(
            &Select::all(&GRANTS)
                .columns(&["grant_id", "grantee_sub", "approved_by", "scopes", "notice"])
                .filter("learner_id", Op::Eq, learner)
                .filter("expires_at", Op::Gt, at(now))
                .limit(50),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .filter(|g| g.notice >= i64::from(PRACTICE_NOTICE))
        .map(|g| {
            let scopes: Vec<Scope> = check::read(&g.scopes)
                .into_iter()
                .filter(|s| matches!(s, Scope::Progress | Scope::Drawings))
                .collect();
            (g, scopes)
        })
        .filter(|(_, scopes)| !scopes.is_empty())
        .collect())
}

/// What the live grants on `learner` keep of their practice at `now`,
/// taken together: nothing, so Blue Eel sends no finished tracing at all,
/// or `progress`, `drawings` or both, so it leaves the drawing out when
/// no grant carries `drawings`.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn kept_for<D: Db>(db: &D, learner: &str, now: u64) -> Result<Vec<Scope>, ApiResponse> {
    let grants = covering(db, learner, now).await?;
    Ok(grants.into_iter().flat_map(|(_, scopes)| scopes).collect())
}

/// Keeps one finished `tracing` of `learner` for each live grant that
/// carries it, and answers how many grants kept it (0 when none does).
/// Without a drawing there is nothing for a grant of `drawings` to keep.
/// The caller has checked the guardian's session is running.
///
/// # Errors
///
/// A 400 for a tracing Blue Eel doesn't make, a 503 when the database
/// can't be read or written.
pub async fn keep<D: Db>(
    db: &D,
    learner: &str,
    tracing: &Tracing,
    now: u64,
) -> Result<usize, ApiResponse> {
    crate::progress::tracing(tracing).map_err(|w| ApiResponse::error(400, w))?;
    let grants = covering(db, learner, now).await?;
    let recording = tracing
        .recording
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|_| unreadable())?;
    let mut writes = Vec::new();
    let mut kept = 0;
    for (grant, scopes) in &grants {
        let before = writes.len();
        if scopes.contains(&Scope::Progress) {
            let tried = (&*tracing.level, &*tracing.expression, tracing.passed);
            writes.push(letter(db, learner, grant, tried, now).await?);
        }
        if scopes.contains(&Scope::Drawings)
            && let Some(recording) = &recording
        {
            writes.extend(drawing(db, learner, grant, tracing, recording, now).await?);
        }
        kept += usize::from(writes.len() > before);
    }
    if writes.is_empty() {
        return Ok(0);
    }
    db.write(&writes).await.map_err(|e| not_saved(&e))?;
    Ok(kept)
}

/// Keeps one more try of `learner` for the live grant `grantee`, their
/// educator, holds, and for no other: its level, its letter or word
/// and whether it passed. Answers how many grants kept it, 0 or 1. The
/// caller has checked the educator's session is running.
///
/// # Errors
///
/// A 503 when the database can't be read or written.
pub async fn keep_try<D: Db>(
    db: &D,
    learner: &str,
    grantee: &str,
    tried: (&str, &str, bool),
    now: u64,
) -> Result<usize, ApiResponse> {
    let grants = covering(db, learner, now).await?;
    let Some((grant, _)) = grants
        .iter()
        .find(|(grant, scopes)| grant.grantee_sub == grantee && scopes.contains(&Scope::Progress))
    else {
        return Ok(0);
    };
    let write = letter(db, learner, grant, tried, now).await?;
    db.write(&[write]).await.map_err(|e| not_saved(&e))?;
    Ok(1)
}

/// The grant's count for one letter or word (`tried`: its level, itself
/// and whether it passed), one more try.
async fn letter<D: Db>(
    db: &D,
    learner: &str,
    grant: &Covering,
    (level, expression, passed): (&str, &str, bool),
    now: u64,
) -> Result<Write, ApiResponse> {
    let before: Vec<LetterRow> = db
        .all(
            &Select::all(&LETTERS)
                .columns(&["expression", "level", "tries", "passes", "last_at"])
                .filter("grant_id", Op::Eq, grant.grant_id.as_str())
                .filter("expression", Op::Eq, expression)
                .limit(1),
        )
        .await
        .map_err(|_| unreadable())?;
    let kept = before.first();
    Ok(Insert::row(&LETTERS)
        .value("grant_id", grant.grant_id.as_str())
        .value("learner_id", learner)
        .value("grantee_sub", grant.grantee_sub.as_str())
        .value("guardian_sub", grant.approved_by.as_str())
        .value("expression", expression)
        .value("level", level)
        .value("tries", kept.map_or(0, |row| row.tries) + 1)
        .value(
            "passes",
            kept.map_or(0, |row| row.passes) + i64::from(passed),
        )
        .value("last_at", at(now))
        .or_update(&["level", "tries", "passes", "last_at"])
        .into())
}

/// The drawing for the grant, and the deletes that keep only the newest
/// [`KEEP_PER_EXPRESSION`] of its letter or word.
async fn drawing<D: Db>(
    db: &D,
    learner: &str,
    grant: &Covering,
    tracing: &Tracing,
    recording: &str,
    now: u64,
) -> Result<Vec<Write>, ApiResponse> {
    let kept: Vec<DrawingRow> = db
        .all(
            &Select::all(&DRAWINGS)
                .filter("grant_id", Op::Eq, grant.grant_id.as_str())
                .filter("expression", Op::Eq, tracing.expression.as_str())
                .order_by("at", Order::Desc)
                .limit(50),
        )
        .await
        .map_err(|_| unreadable())?;
    let id = row_id(&[
        "grant-drawing",
        &grant.grant_id,
        &tracing.expression,
        &now.to_string(),
        recording,
    ]);
    let mut writes: Vec<Write> = vec![
        Insert::row(&DRAWINGS)
            .value("id", id)
            .value("grant_id", grant.grant_id.as_str())
            .value("learner_id", learner)
            .value("grantee_sub", grant.grantee_sub.as_str())
            .value("guardian_sub", grant.approved_by.as_str())
            .value("expression", tracing.expression.as_str())
            .value("at", at(now))
            .value("passed", tracing.passed)
            .value("technique", tracing.technique.as_str())
            .value("lettering", tracing.lettering.as_str())
            .value("recording", recording)
            .into(),
    ];
    // The newest few, counting the one just sent.
    for old in kept.iter().skip(KEEP_PER_EXPRESSION.saturating_sub(1)) {
        writes.push(
            Delete::rows(&DRAWINGS)
                .filter("id", Op::Eq, old.id.as_str())
                .into(),
        );
    }
    Ok(writes)
}

/// What the grant `grant` keeps, for the `scopes` it carries: its counts
/// with `progress`, its drawings with `drawings`.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn for_grant<D: Db>(
    db: &D,
    grant: &str,
    scopes: &[Scope],
) -> Result<Practice, ApiResponse> {
    let letters = if scopes.contains(&Scope::Progress) {
        letters(db, "grant_id", grant).await?
    } else {
        Vec::new()
    };
    let drawings = if scopes.contains(&Scope::Drawings) {
        drawings(db, "grant_id", grant).await?
    } else {
        Vec::new()
    };
    Ok(Practice { letters, drawings })
}

async fn letters<D: Db>(
    db: &D,
    column: &str,
    value: &str,
) -> Result<Vec<LetterProgress>, ApiResponse> {
    let rows: Vec<LetterRow> = db
        .all(
            &Select::all(&LETTERS)
                .columns(&["expression", "level", "tries", "passes", "last_at"])
                .filter(column, Op::Eq, value)
                .order_by("last_at", Order::Desc)
                .limit(500),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .map(|r| LetterProgress {
            expression: r.expression,
            level: r.level,
            tries: seconds(r.tries),
            passes: seconds(r.passes),
            last_at: seconds(r.last_at),
        })
        .collect())
}

async fn drawings<D: Db>(
    db: &D,
    column: &str,
    value: &str,
) -> Result<Vec<SharedTracing>, ApiResponse> {
    let rows: Vec<DrawingRow> = db
        .all(
            &Select::all(&DRAWINGS)
                .filter(column, Op::Eq, value)
                .order_by("at", Order::Desc)
                .limit(MAX_DRAWINGS),
        )
        .await
        .map_err(|_| unreadable())?;
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            Some(SharedTracing {
                recording: serde_json::from_str::<Recording>(&r.recording).ok()?,
                expression: r.expression,
                at: seconds(r.at),
                passed: r.passed != 0,
                technique: r.technique,
                lettering: r.lettering,
            })
        })
        .collect())
}

/// Everything kept for `learner`'s grants, a grant at a time, for their
/// Data page and export: ended grants' too, until they are deleted.
///
/// # Errors
///
/// A 503 when unreadable.
pub async fn for_data<D: Db>(db: &D, learner: &str) -> Result<Vec<DataPractice>, ApiResponse> {
    #[derive(Deserialize)]
    struct GrantOf {
        grant_id: String,
    }
    let mut grants: Vec<String> = Vec::new();
    for table in [&LETTERS, &DRAWINGS] {
        let rows: Vec<GrantOf> = db
            .all(
                &Select::all(table)
                    .columns(&["grant_id"])
                    .filter("learner_id", Op::Eq, learner)
                    .limit(2000),
            )
            .await
            .map_err(|_| unreadable())?;
        for row in rows {
            if !grants.contains(&row.grant_id) {
                grants.push(row.grant_id);
            }
        }
    }
    let mut out = Vec::with_capacity(grants.len());
    for grant in grants {
        out.push(DataPractice {
            letters: letters(db, "grant_id", &grant).await?,
            drawings: drawings(db, "grant_id", &grant).await?,
            grant,
        });
    }
    Ok(out)
}

/// Deletes the practice kept for the grant `grant`, which stays or starts
/// again: the program the educator set stays.
#[must_use]
pub fn clear(grant: &str) -> [Write; 2] {
    [&LETTERS, &DRAWINGS].map(|table| Delete::rows(table).filter("grant_id", Op::Eq, grant).into())
}

/// Deletes what goes with the grant `grant`: the practice it kept and
/// the program the educator set.
#[must_use]
pub fn delete_grant(grant: &str) -> [Write; 3] {
    delete_where(&[("grant_id", grant)])
}

/// Deletes every row that goes with a grant ([`delete_grant`]) matching
/// all of `filters`.
#[must_use]
pub fn delete_where(filters: &[(&str, &str)]) -> [Write; 3] {
    [&LETTERS, &DRAWINGS, &GRANT_PROGRAMS].map(|table| {
        filters
            .iter()
            .fold(Delete::rows(table), |delete, (column, value)| {
                delete.filter(column, Op::Eq, *value)
            })
            .into()
    })
}
