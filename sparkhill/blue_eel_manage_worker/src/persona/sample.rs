//! The sample family every Blue Eel persona runs on (`sample_family` in
//! `../authz/personas.toml`): a sample guardian, who is the tester's own
//! sample account ([`super::sample_sub`]), with two sample learners kept on
//! the device only (consent level 0), with no progress, drawings, grants
//! or programs. The domain expert also gets sample notes and tracings
//! ([`expert`]) and the educator a sample school and class ([`class`]).
//!
//! [`load`] writes it fresh each time a persona starts, in one batch on
//! sample rows only: the sample learners' rows and links are replaced, the
//! sample account's programs and invite codes go, any sample session ends,
//! and the learner persona's timed session starts. [`unload`] ends the
//! session when the persona stops. The learner history is append-only, so
//! its sample rows stay, as a real learner's do.
//!
//! Both take `db` already pinned to sample rows ([`super::Scoped`]); they
//! refuse a `sub` that isn't a sample account.

use product_db::{Delete, Insert, Op, Write};

use super::{DOMAIN_EXPERT, EDUCATOR, GUARDIAN, LEARNER, is_sample_sub};
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::check::hash;
use crate::guardians::rights::Leaving;
use crate::guardians::tables::{ADULTS, CODES, GUARDIANS, LEARNERS};
use crate::guardians::{at, history};
use crate::programs::tables::LEARNER_PROGRAMS;
use crate::sessions::wire::LENGTHS;
use crate::sessions::{ENDED, STARTED};

/// The sample learners' nicknames and pictures, in order. The learner
/// persona practices as the first.
pub const LEARNERS_: [(&str, &str); 2] = [("Sample Ava", "fox"), ("Sample Ben", "owl")];

/// What the domain expert finds to look at.
mod expert;

/// What the educator finds to look at.
mod class;

/// The learner persona's session: the longest length Blue Eel offers.
#[must_use]
pub fn session_minutes() -> u16 {
    LENGTHS.iter().copied().max().unwrap_or(15)
}

/// The sample learners' IDs for `sub`: the same each time, so a fresh load
/// replaces the last one's rows.
#[must_use]
pub fn learner_ids(sub: &str) -> [String; 2] {
    [0, 1].map(|n| hash(&format!("blue_eel sample learner\n{sub}\n{n}"))[..32].to_owned())
}

/// The ID of `sub`'s sample `what`, the same each time as
/// [`learner_ids`] are, and never another tester's.
fn id(sub: &str, what: &str) -> String {
    hash(&format!("blue_eel sample {what}\n{sub}"))[..32].to_owned()
}

/// Why a load or an unload refused.
#[derive(Debug, Clone, PartialEq)]
pub enum Refused {
    /// `sub` isn't a sample account.
    NotSample,
    /// The database's error.
    Store(product_db::Error),
}

/// Writes the sample family for `sub` (a sample account) as `persona`
/// needs it, at `now`. Returns the learner persona's session end, if it
/// started one.
///
/// # Errors
///
/// [`Refused`]: nothing is written.
pub async fn load<D: Db>(
    db: &D,
    sub: &str,
    persona: &str,
    now: u64,
) -> Result<Option<u64>, Refused> {
    if !is_sample_sub(sub) {
        return Err(Refused::NotSample);
    }
    let cleared = clear(db, sub, now).await?;
    // `once`: a second start in the same second ends the same school again.
    let mut writes: Vec<Write> = cleared.into_iter().map(once).collect();
    writes.extend(expert::clear(sub));
    writes.extend(class::clear(sub));
    let guardian = matches!(persona, GUARDIAN | LEARNER);
    let educator = persona == EDUCATOR;
    // The adult question, answered for the sample account (an adult, by
    // decision 0006 item 2: only admins and testers use personas). The
    // domain expert holds neither role.
    if guardian || educator {
        let notice = crate::guardians::consent::Notice::committed().map_or(0, |n| n.version);
        writes.push(
            Insert::row(&ADULTS)
                .value("sub", sub)
                .value("guardian", i64::from(guardian))
                .value("educator", i64::from(educator))
                .value("blocked", 0)
                .value("notice", i64::from(notice))
                .value("confirmed_at", at(now))
                .value("consent_method", "")
                .value("consent_at", 0)
                .into(),
        );
    }
    let ids = learner_ids(sub);
    for (id, (nickname, avatar)) in ids.iter().zip(LEARNERS_) {
        writes.push(
            Insert::row(&LEARNERS)
                .value("learner_id", id.as_str())
                .value("nickname", nickname)
                .value("avatar", avatar)
                .value("consent_level", 0)
                .value("created_by", sub)
                .value("created_at", at(now))
                .value("paused", 0)
                .into(),
        );
        // The educator and the domain expert look after no learner: the
        // learners are only there for the guardian to set up, and for a
        // program or a share to name.
        if guardian {
            writes.push(
                Insert::row(&GUARDIANS)
                    .value("learner_id", id.as_str())
                    .value("guardian_sub", sub)
                    .value("since", at(now))
                    .into(),
            );
        }
    }
    match persona {
        DOMAIN_EXPERT => writes.extend(expert::load(sub, now)),
        EDUCATOR => writes.extend(class::load(sub, now)),
        _ => {}
    }
    let mut ends_at = None;
    if persona == LEARNER {
        let end = now + u64::from(session_minutes()) * 60;
        writes.push(once(history(
            &ids[0],
            sub,
            STARTED,
            &format!("ends {end}"),
            now,
        )));
        ends_at = Some(end);
    }
    db.write(&writes).await.map_err(Refused::Store)?;
    Ok(ends_at)
}

/// Ends any sample session for `sub` (a sample account) at `now`, for
/// Stop. Nothing else is deleted: the next start loads afresh.
///
/// # Errors
///
/// [`Refused`].
pub async fn unload<D: Db>(db: &D, sub: &str, now: u64) -> Result<(), Refused> {
    if !is_sample_sub(sub) {
        return Err(Refused::NotSample);
    }
    db.write(&ended(sub, now)).await.map_err(Refused::Store)
}

/// The rows a fresh load replaces: the sample learners, their guardian
/// links, programs and invite codes, the sample account's adult answer and
/// programs, and an end to any session still running.
async fn clear<D: Db>(db: &D, sub: &str, now: u64) -> Result<Vec<Write>, Refused> {
    let mut writes = ended(sub, now.saturating_sub(1));
    for id in learner_ids(sub) {
        writes.push(
            Delete::rows(&LEARNERS)
                .filter("learner_id", Op::Eq, id.as_str())
                .into(),
        );
        writes.push(
            Delete::rows(&GUARDIANS)
                .filter("learner_id", Op::Eq, id.as_str())
                .into(),
        );
        writes.push(
            Delete::rows(&CODES)
                .filter("learner_id", Op::Eq, id.as_str())
                .into(),
        );
        writes.push(
            Delete::rows(&LEARNER_PROGRAMS)
                .filter("learner_id", Op::Eq, id.as_str())
                .into(),
        );
    }
    writes.push(Delete::rows(&ADULTS).filter("sub", Op::Eq, sub).into());
    writes.push(
        Delete::rows(&GUARDIANS)
            .filter("guardian_sub", Op::Eq, sub)
            .into(),
    );
    writes.push(Delete::rows(&CODES).filter("made_by", Op::Eq, sub).into());
    let programs = crate::programs::delete_owned(db, sub).await.map_err(|_| {
        Refused::Store(product_db::Error::Database {
            message: "the sample account's programs couldn't be read".to_owned(),
        })
    })?;
    writes.extend(programs);
    let schools = crate::schools::delete_for_educator(db, sub, Leaving::ForGood, now)
        .await
        .map_err(|_| {
            Refused::Store(product_db::Error::Database {
                message: "the sample account's schools couldn't be read".to_owned(),
            })
        })?;
    writes.extend(schools);
    Ok(writes)
}

/// An end to each sample learner's session, written whether one runs or
/// not: a session is live only while no end follows its start.
fn ended(sub: &str, now: u64) -> Vec<Write> {
    learner_ids(sub)
        .iter()
        .map(|id| once(history(id, sub, ENDED, "persona", now)))
        .collect()
}

/// A history row written at most once: a second start or stop in the same
/// second makes the same row (its ID is a hash of what it says), so the
/// second keeps the first instead of failing the batch.
fn once(row: Write) -> Write {
    match row {
        Write::Insert(insert) => Write::Insert(insert.or_update(&[])),
        other => other,
    }
}
