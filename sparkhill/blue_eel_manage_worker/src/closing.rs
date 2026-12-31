//! **Delete my account** for the adults on Blue Eel, with 90 days to undo
//! it (risk decision 0004; sparkhill decision 0006 item 7). The account
//! service (`auth_sdk/account_worker`) says when; [`Closing`] is what Blue
//! Eel does each time:
//!
//! - **close**, at once: everything about a child goes for good
//!   ([`children_rows`]: learners only they look after, shares with the
//!   practice they kept), because a child's data
//!   has no undo window (PRIV-305). Everything of the adult's own is
//!   hidden: their part in learners others stay with, their programs, their notes and tracings as an expert, and their
//!   appointment. An account that held nothing but such learners has
//!   nothing left to undo, so its rows go for good too.
//!   Blue Eel always has an admin (`auth_sdk` decision 0006 item 3), so
//!   the only admin's appointment stays where it is. It lets nobody in:
//!   the account is closed.
//! - **open**, when they keep their account: the adult's own things come
//!   back.
//! - **erase**, 90 days on or after **Erase now instead**: the rest goes,
//!   and so does what they left as a persona ([`sample::erase`]). The only
//!   admin's appointment stays and names [`NOBODY`].
//!
//! While an account is closed, [`closed`] is true and the Worker refuses
//! every signed-in call it makes. The history keeps that each of the three
//! happened, for three years, as the record of consent (decision 0006 item
//! 9); `restore/replay-deletes.sql` reads it after a restore.

pub mod copy;
pub mod tables;
#[cfg(test)]
mod tests;

use auth_sdk_account::product::Handler;
use product_db::deletion::{self, Erase};
use product_db::{Delete, Error, Insert, Op, Select, Table, Update, Write};
use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer, Serialize};

use auth_sdk_authz::levels::ADMIN;

use crate::api::ApiResponse;

use crate::feedback::check::id as row_id;
use crate::feedback::store::FeedbackDb as Db;
use crate::feedback::tables::{FEEDBACK, REPLIES};
use crate::guardians::rights::{self, Leaving, children_rows};
use crate::guardians::tables::GUARDIANS;
use crate::guardians::wire::MAX_GUARDIANS;
use crate::guardians::{count, guardians_of, history};
use crate::persona::{Scoped, sample, sample_sub};
use crate::programs::tables::{GRANT_PROGRAMS, LEARNER_PROGRAMS, PROGRAMS};
use crate::questions::tables::{ANSWERS, REPLIES as ANSWER_REPLIES};
use crate::retention::tables::OUTBOX;

use crate::tracings::tables::TRACINGS;
use crate::whats_new::tables::OPENED;
use tables::{ACCESS_REQUESTS, APPOINTMENTS, FLAG_USERS, OWNED, PARKED};

/// Blue Eel's name in the account service's `PRODUCTS`.
pub const PRODUCT: &str = "blue_eel";

/// Whose the only admin's appointment is once their account is erased. No
/// sign-in has this account ID: each has a `|` in it.
pub const NOBODY: &str = "deleted-admin";

/// The history events this module writes, each with an empty learner ID.
/// The last erase also writes [`rights::event::ACCOUNT_DELETED`].
pub mod event {
    /// They deleted their account and can still keep it.
    pub const CLOSED: &str = "account_closed";
    /// They kept it.
    pub const KEPT: &str = "account_kept";
    /// The detail of `account_deleted` when only children's data was there.
    pub const ONLY_LEARNERS: &str = "only learners";
}

/// What the account service asks of Blue Eel, at one moment.
pub struct Closing<'a, D> {
    /// The adult's own rows: everything here but [`Self::sample`] is
    /// pinned to real ones.
    db: Scoped<'a, D>,
    /// What they left as a persona.
    sample: Scoped<'a, D>,
    /// A fresh random ID for the deletion record.
    pub record_id: &'a str,
    /// Seconds since the Unix epoch, as all of Blue Eel's times.
    pub now: u64,
}

impl<'a, D: Db> Closing<'a, D> {
    #[must_use]
    pub fn new(db: &'a D, record_id: &'a str, now: u64) -> Self {
        Self {
            db: Scoped::new(db, false),
            sample: Scoped::new(db, true),
            record_id,
            now,
        }
    }
}

/// One access row taken out of `auth_sdk`'s tables, to put back. Rows parked
/// before 2027 may hold an email, which is never read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Parked {
    Appointment {
        relation: String,
        #[serde(default)]
        label: Option<String>,
        /// Always empty: a version from before 2027 needs the key.
        #[serde(default, deserialize_with = "nothing")]
        email: String,
        appointed_by: String,
        appointed_at: i64,
    },
    /// Somebody's request to join, from before 2027. Closing the account
    /// closes the request (standards decision 0056), so none is parked any
    /// more and one found isn't put back.
    Request {},
    Flag {
        flag: String,
        choice: String,
        expires_at: Option<i64>,
        set_by: String,
        set_at: i64,
        why: String,
    },
}

/// An empty string, whatever is kept.
fn nothing<'de, D: Deserializer<'de>>(kept: D) -> Result<String, D::Error> {
    IgnoredAny::deserialize(kept).map(|_| String::new())
}

#[derive(Deserialize)]
struct RecordId {
    id: String,
}

#[derive(Deserialize)]
struct Sub {
    sub: String,
}

#[derive(Deserialize)]
struct LearnerId {
    learner_id: String,
}

#[derive(Deserialize)]
struct ProgramId {
    program_id: String,
}

#[derive(Deserialize)]
struct ParkedRow {
    row: String,
}

/// The record of `sub`'s delete while it can still be undone.
async fn record<D: Db>(db: &D, sub: &str) -> Result<Option<String>, Error> {
    let rows: Vec<RecordId> = db.all(&deletion::pending(sub)).await?;
    Ok(rows.into_iter().next().map(|row| row.id))
}

/// Whether `sub`'s account is closed. The Worker refuses every signed-in
/// call of one that is, and of one it can't tell.
///
/// # Errors
///
/// The database's.
pub async fn closed<D: Db>(db: &D, sub: &str) -> Result<bool, Error> {
    Ok(record(db, sub).await?.is_some())
}

/// What an expert, or anyone who asked to be one, keeps on Blue Eel:
/// their notes, tracings and answers, their request and appointment, and the flags
/// the admin chose for them. For a delete of only their Blue Eel data, so
/// an admin stays one, without the label on their appointment.
#[must_use]
pub fn expert_rows(sub: &str) -> Vec<Write> {
    let mut writes = vec![
        Delete::rows(&FEEDBACK)
            .filter("author_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&REPLIES)
            .filter("author_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&TRACINGS)
            .filter("uploaded_by", Op::Eq, sub)
            .into(),
        Delete::rows(&ANSWERS)
            .filter("author_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&ANSWER_REPLIES)
            .filter("author_sub", Op::Eq, sub)
            .into(),
        Delete::rows(&crate::asks::tables::ASKS)
            .filter("sub", Op::Eq, sub)
            .into(),
    ];
    writes.push(
        Delete::rows(&APPOINTMENTS)
            .filter("sub", Op::Eq, sub)
            .filter("relation", Op::Ne, ADMIN)
            .into(),
    );
    writes.push(
        Update::rows(&APPOINTMENTS)
            .set("label", None::<String>)
            .set("email", "")
            .filter("sub", Op::Eq, sub)
            .into(),
    );
    writes.extend(other_access_rows(sub));
    writes
}

/// `sub`'s appointment, deleted.
fn appointment(sub: &str) -> Write {
    Delete::rows(&APPOINTMENTS)
        .filter("sub", Op::Eq, sub)
        .into()
}

/// `sub`'s other rows in `auth_sdk`'s access tables, and when they last
/// opened Questions and Feedback, deleted. The last isn't kept to bring
/// back: what came in while they were away is new to them.
fn other_access_rows(sub: &str) -> Vec<Write> {
    [&ACCESS_REQUESTS, &FLAG_USERS, &OPENED]
        .into_iter()
        .map(|table| Delete::rows(table).filter("sub", Op::Eq, sub).into())
        .collect()
}

/// A refusal's status as the database error the account service retries.
fn unreadable(refusal: &ApiResponse) -> Error {
    Error::Database {
        message: format!("Blue Eel's rows could not be read ({})", refusal.status),
    }
}

impl<D: Db> Closing<'_, D> {
    async fn try_close(&self, sub: &str) -> Result<(), Error> {
        if closed(&self.db, sub).await? {
            return Ok(());
        }
        let (mut writes, learners) = children_rows(&self.db, sub, Leaving::ForNow, self.now)
            .await
            .map_err(|refusal| unreadable(&refusal))?;
        let only_admin = self.only_admin(sub).await?;
        let mut parked = self.parked(sub).await?;
        if only_admin {
            parked.retain(|row| !matches!(row, Parked::Appointment { .. }));
        }
        let only_learners = !only_admin
            && learners.deleted > 0
            && learners.shared == 0
            && parked.is_empty()
            && !self.has_own(sub).await?;
        writes.push(Delete::rows(&OUTBOX).filter("to_sub", Op::Eq, sub).into());
        if !only_admin {
            writes.push(appointment(sub));
        }
        writes.extend(other_access_rows(sub));
        // Their open request closed with it, so the note on it goes too.
        writes.push(
            Update::rows(&crate::asks::tables::ASKS)
                .set("note", None::<String>)
                .filter("sub", Op::Eq, sub)
                .into(),
        );
        for (n, row) in parked.iter().enumerate() {
            writes.push(park(sub, n, row)?);
        }
        writes.push(history("", sub, event::CLOSED, "", self.now));
        // The record too, whatever is left: it is what keeps them out.
        writes.extend(deletion::soft_delete(
            &OWNED,
            sub,
            self.record_id,
            self.now * 1000,
            Erase::AfterUndoWindow,
        )?);
        if only_learners {
            for table in OWNED {
                let Some(owner) = table.owner() else { continue };
                writes.push(Delete::rows(table).filter(owner, Op::Eq, sub).into());
            }
            let deleted = rights::event::ACCOUNT_DELETED;
            writes.push(history("", sub, deleted, event::ONLY_LEARNERS, self.now));
        }
        self.db.write(&writes).await
    }

    async fn try_open(&self, sub: &str) -> Result<(), Error> {
        if !closed(&self.db, sub).await? {
            return Ok(());
        }
        let mut writes = Vec::new();
        for learner in self.hidden_learners(sub).await? {
            // Another guardian was invited meanwhile: two is the most.
            if count(&self.db, guardians_of(&learner)).await? >= MAX_GUARDIANS {
                writes.push(
                    Delete::rows(&GUARDIANS)
                        .filter("learner_id", Op::Eq, learner.as_str())
                        .filter("guardian_sub", Op::Eq, sub)
                        .into(),
                );
                let left = rights::event::GUARDIAN_LEFT;
                writes.push(history(&learner, sub, left, "", self.now));
            }
        }
        writes.extend(deletion::undo(&OWNED, sub)?);
        // They came back, so a warning from before is void.
        writes.push(crate::retention::unopened::opened(sub, self.now));
        let rows: Vec<ParkedRow> = self
            .db
            .all(
                &Select::all(&PARKED)
                    .columns(&["row"])
                    .filter("sub", Op::Eq, sub),
            )
            .await?;
        for parked in rows {
            writes.extend(unpark(sub, &parked.row)?);
        }
        writes.push(Delete::rows(&PARKED).filter("sub", Op::Eq, sub).into());
        writes.push(history("", sub, event::KEPT, "", self.now));
        self.db.write(&writes).await
    }

    async fn try_erase(&self, sub: &str) -> Result<(), Error> {
        self.try_close(sub).await?;
        // First, and in its own batch: if either fails, the record is still
        // there, so the account service asks again.
        sample::erase(&self.sample, &sample_sub(sub), self.now)
            .await
            .map_err(|refused| Error::Database {
                message: format!("the sample rows couldn't be erased ({refused:?})"),
            })?;
        let Some(record) = record(&self.db, sub).await? else {
            return Err(Error::Database {
                message: "the deletion record is missing".to_owned(),
            });
        };
        let mut writes = Vec::new();
        for learner in self.hidden_learners(sub).await? {
            let left = rights::event::GUARDIAN_LEFT;
            writes.push(history(&learner, sub, left, "", self.now));
        }
        let programs: Vec<ProgramId> = self
            .db
            .all(
                &Select::all(&PROGRAMS)
                    .including_deleted()
                    .columns(&["program_id"])
                    .filter("owner_sub", Op::Eq, sub),
            )
            .await?;
        for program in programs {
            for table in [&LEARNER_PROGRAMS, &GRANT_PROGRAMS] {
                writes.push(
                    Delete::rows(table)
                        .filter("program_id", Op::Eq, program.program_id.as_str())
                        .into(),
                );
            }
        }
        writes.push(Delete::rows(&PARKED).filter("sub", Op::Eq, sub).into());
        writes.push(Delete::rows(&OUTBOX).filter("to_sub", Op::Eq, sub).into());
        writes.push(if self.only_admin(sub).await? {
            Update::rows(&APPOINTMENTS)
                .set("sub", NOBODY)
                .set("label", None::<String>)
                .set("email", "")
                .set("appointed_by", NOBODY)
                .filter("sub", Op::Eq, sub)
                .into()
        } else {
            appointment(sub)
        });
        writes.extend(other_access_rows(sub));
        writes.extend(deletion::erase(&OWNED, &record, sub, self.now * 1000)?);
        let deleted = rights::event::ACCOUNT_DELETED;
        writes.push(history("", sub, deleted, "", self.now));
        self.db.write(&writes).await
    }

    /// The learners `sub`'s hidden part is in.
    async fn hidden_learners(&self, sub: &str) -> Result<Vec<String>, Error> {
        let rows: Vec<LearnerId> = self
            .db
            .all(
                &Select::all(&GUARDIANS)
                    .including_deleted()
                    .columns(&["learner_id"])
                    .filter("guardian_sub", Op::Eq, sub),
            )
            .await?;
        Ok(rows.into_iter().map(|row| row.learner_id).collect())
    }

    /// Whether `sub` has anything of their own that isn't about a learner
    /// only they look after. The adult question's answer alone isn't.
    async fn has_own(&self, sub: &str) -> Result<bool, Error> {
        let own: [(&'static Table, &str); 7] = [
            (&PROGRAMS, "owner_sub"),
            (&FEEDBACK, "author_sub"),
            (&REPLIES, "author_sub"),
            (&TRACINGS, "uploaded_by"),
            (&ANSWERS, "author_sub"),
            (&ANSWER_REPLIES, "author_sub"),
            (&crate::asks::tables::ASKS, "sub"),
        ];
        for (table, owner) in own {
            if count(&self.db, Select::all(table).filter(owner, Op::Eq, sub)).await? > 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether `sub` is an admin and nobody else is. If another admin goes
    /// at the same moment, migration 0037 stops one of the two writes, and
    /// the account service asks again.
    async fn only_admin(&self, sub: &str) -> Result<bool, Error> {
        let admins: Vec<Sub> = self
            .db
            .all(
                &Select::all(&APPOINTMENTS)
                    .columns(&["sub"])
                    .filter("relation", Op::Eq, ADMIN),
            )
            .await?;
        Ok(matches!(admins.as_slice(), [only] if only.sub == sub))
    }

    /// `sub`'s appointment and flags in `auth_sdk`'s access tables, to park.
    /// An open request isn't: it is deleted.
    async fn parked(&self, sub: &str) -> Result<Vec<Parked>, Error> {
        let mut found = Vec::new();
        let appointment = ["relation", "label", "appointed_by", "appointed_at"];
        let flag = ["flag", "choice", "expires_at", "set_by", "set_at", "why"];
        for (table, kind, columns) in [
            (&APPOINTMENTS, "appointment", appointment.as_slice()),
            (&FLAG_USERS, "flag", flag.as_slice()),
        ] {
            let rows: Vec<serde_json::Value> = self
                .db
                .all(
                    &Select::all(table)
                        .columns(columns)
                        .filter("sub", Op::Eq, sub),
                )
                .await?;
            for mut row in rows {
                row["kind"] = kind.into();
                found.push(serde_json::from_value(row).map_err(|e| broken(&e))?);
            }
        }
        Ok(found)
    }
}

fn broken(error: &serde_json::Error) -> Error {
    Error::Database {
        message: format!("an access row: {error}"),
    }
}

fn park(sub: &str, n: usize, row: &Parked) -> Result<Write, Error> {
    Ok(Insert::row(&PARKED)
        .value("id", row_id(&["parked", sub, &n.to_string()]))
        .value("sub", sub)
        .value("row", serde_json::to_string(row).map_err(|e| broken(&e))?)
        .into())
}

/// Puts a parked row back, unless the admin made a newer one meanwhile, or
/// it is a request.
fn unpark(sub: &str, row: &str) -> Result<Option<Write>, Error> {
    let insert = match serde_json::from_str(row).map_err(|e| broken(&e))? {
        Parked::Appointment {
            relation,
            label,
            email,
            appointed_by,
            appointed_at,
        } => Insert::row(&APPOINTMENTS)
            .value("relation", relation)
            .value("label", label)
            .value("email", email)
            .value("appointed_by", appointed_by)
            .value("appointed_at", appointed_at),
        Parked::Request {} => return Ok(None),
        Parked::Flag {
            flag,
            choice,
            expires_at,
            set_by,
            set_at,
            why,
        } => Insert::row(&FLAG_USERS)
            .value("flag", flag)
            .value("choice", choice)
            .value("expires_at", expires_at)
            .value("set_by", set_by)
            .value("set_at", set_at)
            .value("why", why),
    };
    Ok(Some(insert.value("sub", sub).or_update(&[]).into()))
}

impl<D: Db> Handler for Closing<'_, D> {
    async fn close(&self, sub: &str) -> Result<(), String> {
        self.try_close(sub).await.map_err(|e| e.to_string())
    }

    async fn open(&self, sub: &str) -> Result<(), String> {
        self.try_open(sub).await.map_err(|e| e.to_string())
    }

    async fn erase(&self, sub: &str) -> Result<(), String> {
        self.try_erase(sub).await.map_err(|e| e.to_string())
    }
}
