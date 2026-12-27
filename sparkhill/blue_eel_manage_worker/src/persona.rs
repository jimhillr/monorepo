//! Blue Eel's personas ([`auth_sdk` decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
//! items 4 to 8; `../issues/flags-personas-4-blue-eel.md`). The admin, or
//! a tester the admin appointed, turns one on for their own account and
//! sees Blue Eel as a guardian, a learner, a domain expert or an educator,
//! on the sample family only (sparkhill decision 0006 stands unchanged):
//!
//! - **The personas** are `../authz/personas.toml`, compiled in
//!   ([`declared`]), checked against the flags and levels.
//! - **Who a call acts as** ([`Acting`]): with no persona, the account as
//!   it is; with one, a sample account that is the tester's alone
//!   ([`sample_sub`], `sample|<hash>`), so a sample row never takes the
//!   key of a real one (the adult question, the expert agreement).
//! - **Which rows** ([`Scoped`]): every query on the tables in
//!   [`SAMPLE_TABLES`] is pinned to `sample = 1` while a persona is on and
//!   to `sample = 0` otherwise (`product_db::Scope`), so a persona never
//!   reads or writes a real person's row and a real session never sees a
//!   sample one. `../migrations/0022_blue_eel_personas.sql` is [`migration`].
//! - **What a persona may do** ([`refusal`]): never give or change consent
//!   or grants, never delete the account, and never start inside a real
//!   learner session ([`route`]).
//! - **What it may see as an expert** ([`stand_in`]): a persona with a
//!   level gets a stand-in access with that one appointment for its sample
//!   account, and only if the real account holds the permission at that
//!   level too, so it only narrows.
//! - **The sample family** ([`sample`]): loaded fresh each time a persona
//!   starts, and the learner persona's timed session with it.

pub mod route;
pub mod sample;

pub use auth_sdk_access_ui::wire::flags::PERSONAS_PATH;

use std::fmt::Write as _;

use auth_sdk_authz::access::{
    Access, AccessRequest, AccessStore, Appointment, Change, HistoryEntry, StoreError,
};
use auth_sdk_authz::flags::{
    ActivePersona, FlagService, FlagStore, Flags, Personas, SAMPLE_COLUMN,
};
use auth_sdk_authz::levels::Levels;
use auth_sdk_authz::{Relationship, Schema};
use auth_sdk_token_check::User;
use product_db::{Error, Scope, Select, Write};
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::access::{LEVELS, SCHEMA, TUNE};
use crate::feedback::store::FeedbackDb as Db;
use crate::flags::FLAGS;

/// The personas, compiled in so the Worker and the repo can't disagree.
pub const PERSONAS: &str = include_str!("../../authz/personas.toml");

/// The guardian of the sample family.
pub const GUARDIAN: &str = "guardian";
/// Sample Ava, in a timed learner session.
pub const LEARNER: &str = "learner";
/// An appointed domain expert, at that level.
pub const DOMAIN_EXPERT: &str = "domain_expert";
/// A teacher on My class.
pub const EDUCATOR: &str = "educator";

/// The one sample set every persona runs on.
pub const SAMPLE_FAMILY: &str = "sample_family";

/// What a persona is told when it tries something only a real account
/// may do.
pub const NOT_AS_PERSONA: &str = "a persona can't do this: it never gives or changes consent or sharing, or deletes an account; stop the persona first";

/// Every table a persona can reach: migration 0022 gives each `sample`.
/// `product_db_usage` and `blue_eel_mail_days` are the Worker's own
/// counters and stay out.
pub const SAMPLE_TABLES: &[&str] = &[
    "blue_eel_adults",
    "blue_eel_learners",
    "blue_eel_guardians",
    "blue_eel_learner_codes",
    "blue_eel_learner_history",
    "blue_eel_feedback",
    "blue_eel_feedback_replies",
    "blue_eel_feedback_history",
    "blue_eel_tracings",
    "blue_eel_tracings_history",
    "blue_eel_expert_asks",
    "blue_eel_access_grants",
    "blue_eel_grant_requests",
    "blue_eel_consent_forms",
    "blue_eel_grant_letters",
    "blue_eel_grant_drawings",
    "blue_eel_programs",
    "blue_eel_learner_programs",
    "blue_eel_adult_seen",
    "blue_eel_mail_outbox",
    "blue_eel_grant_reminders",
    "blue_eel_schools",
    "blue_eel_school_educators",
    "blue_eel_classes",
    "blue_eel_school_learners",
    "blue_eel_question_answers",
    "blue_eel_question_replies",
    "blue_eel_question_outcomes",
];

/// The tables left out of [`SAMPLE_TABLES`] on purpose: the day's mail
/// count, and those whose keys keep a persona off every real row: when each
/// expert last opened a view, keyed by their own sub (a persona's is its
/// sample account's), a class's progress and picture codes, keyed by a
/// learner or a class a persona only finds among the sample ones, and what
/// the checks said of each tracing, found only through the tracings a call
/// may read (`crate::scorecard`).
pub const OUTSIDE: &[&str] = &[
    "blue_eel_mail_days",
    "blue_eel_expert_opened",
    "blue_eel_class_letters",
    "blue_eel_class_picture_codes",
    "blue_eel_tracing_scores",
];

/// The SQL that adds `sample` to every table in [`SAMPLE_TABLES`], for the
/// committed migration.
#[must_use]
pub fn migration() -> String {
    let mut sql = String::from(
        "-- The `sample` row rule for Blue Eel's personas (auth_sdk decision 0007
-- item 6; sparkhill issues/flags-personas-4-blue-eel.md), from
-- persona::migration. Every table a persona can reach gets `sample`, 0 for
-- every row there is today. The Worker pins every query on these tables to
-- one value (product_db::Scope): 1 while a persona is on, 0 otherwise, so a
-- persona session never reads or writes a real row and a real session
-- never sees a sample one. product_db_usage and blue_eel_mail_days are
-- the Worker's own counters and stay out.
",
    );
    for table in SAMPLE_TABLES {
        let _ = writeln!(
            sql,
            "ALTER TABLE {table} ADD COLUMN {SAMPLE_COLUMN} INTEGER NOT NULL DEFAULT 0;"
        );
    }
    sql
}

/// Blue Eel's personas, checked against its flags and levels, or none when
/// a file doesn't parse (the audit's PER rules keep that off `main`), so
/// nobody can start one.
#[must_use]
pub fn declared() -> Personas {
    let parsed = || {
        let flags = Flags::parse(FLAGS).ok()?;
        let schema = Schema::parse(SCHEMA).ok()?;
        let levels = Levels::parse(LEVELS, &schema).ok()?;
        Personas::parse(PERSONAS, &flags, Some(&levels)).ok()
    };
    parsed().unwrap_or_default()
}

/// The pin for a persona session (`sample = 1`) or a real one
/// (`sample = 0`).
#[must_use]
pub fn scope(persona: bool) -> Scope {
    Scope::new(SAMPLE_COLUMN, i64::from(persona), SAMPLE_TABLES)
}

/// The sample account a tester's persona acts as: theirs alone, never a
/// real Auth0 `sub` (those are `provider|id`, and no provider is
/// `sample`), and the same each time, so their sample rows stay theirs.
#[must_use]
pub fn sample_sub(sub: &str) -> String {
    let digest = Sha256::digest(format!("blue_eel persona\n{sub}").as_bytes());
    format!("sample|{}", crate::guardians::check::hex(&digest[..16]))
}

/// Whether `sub` is a sample account.
#[must_use]
pub fn is_sample_sub(sub: &str) -> bool {
    sub.starts_with("sample|")
}

/// Blue Eel's database with every query pinned by a [`Scope`].
pub struct Scoped<'a, D> {
    db: &'a D,
    scope: Scope,
}

impl<'a, D: Db> Scoped<'a, D> {
    #[must_use]
    pub fn new(db: &'a D, persona: bool) -> Self {
        Self {
            db,
            scope: scope(persona),
        }
    }

    /// The same database pinned to sample rows, whatever this one is: only
    /// for deleting what an account left as a persona ([`sample::erase`]).
    #[must_use]
    pub fn sample(&self) -> Self {
        Self::new(self.db, true)
    }
}

impl<D: Db> Db for Scoped<'_, D> {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        self.db.all(&self.scope.select(query)).await
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        self.db.write(&self.scope.writes(writes)).await
    }
}

/// Who one signed-in call acts as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acting {
    /// The account the token belongs to.
    pub real: User,
    /// Their persona, while one is on.
    pub persona: Option<ActivePersona>,
    /// Whether the real account previews the runway bar
    /// ([`crate::flags::RUNWAY_BAR`]).
    pub runway_bar: bool,
    /// Whether the real account sees the seasonal touch
    /// ([`crate::flags::SEASONAL_TOUCHES`]).
    pub seasonal_touches: bool,
}

impl Acting {
    /// The account as it is, with no persona.
    #[must_use]
    pub fn real(user: User) -> Self {
        Self {
            real: user,
            persona: None,
            runway_bar: false,
            seasonal_touches: false,
        }
    }

    /// Whether a persona is on.
    #[must_use]
    pub fn is_persona(&self) -> bool {
        self.persona.is_some()
    }

    /// The persona's key, while one is on.
    #[must_use]
    pub fn key(&self) -> Option<&str> {
        self.persona.as_ref().map(|p| p.key.as_str())
    }

    /// Who the routes see: the account itself, or its sample account with
    /// the account's verified email (decision 0006 item 2 asks for one).
    /// Mail is never sent for a sample row: the hourly send reads real
    /// rows only.
    #[must_use]
    pub fn user(&self) -> User {
        if self.is_persona() {
            User {
                sub: sample_sub(&self.real.sub),
                email: self.real.email.clone(),
            }
        } else {
            self.real.clone()
        }
    }

    /// `db` pinned to this call's rows.
    #[must_use]
    pub fn db<'a, D: Db>(&self, db: &'a D) -> Scoped<'a, D> {
        Scoped::new(db, self.is_persona())
    }
}

/// Who `user` acts as at `now`: their persona if one is on and declared.
/// No store, or one that can't be read, means no persona.
pub async fn acting<F: FlagStore>(flags: Option<&FlagService<F>>, user: User, now: u64) -> Acting {
    let Some(flags) = flags else {
        return Acting::real(user);
    };
    let resolved = flags.resolve(Some(&user.sub), now).await;
    Acting {
        real: user,
        persona: resolved.persona().cloned(),
        runway_bar: resolved.is_on(crate::flags::RUNWAY_BAR),
        seasonal_touches: resolved.is_on(crate::flags::SEASONAL_TOUCHES),
    }
}

/// Why a persona may not make this call, if it may not: any change to
/// sharing, consent (the adult question records the notice and its
/// consent fields) or deleting the account.
#[must_use]
pub fn refusal(
    acting: &Acting,
    route: crate::api::Route,
    method: &str,
    body: &str,
) -> Option<&'static str> {
    use crate::api::Route;
    if !acting.is_persona() || method != "POST" {
        return None;
    }
    match route {
        Route::Grants => Some(NOT_AS_PERSONA),
        Route::Guardian => {
            let action: serde_json::Value = serde_json::from_str(body).ok()?;
            let kind = action.get("action").and_then(serde_json::Value::as_str)?;
            matches!(kind, "confirm_adult" | "agree_notice" | "delete_account")
                .then_some(NOT_AS_PERSONA)
        }
        _ => None,
    }
}

/// The access a persona's sample account has: for a persona with a level,
/// one appointment at that level, and only if the real account holds
/// `tune` at that level too (decision 0007 item 6: it only narrows). With
/// no level, nothing: the persona is no expert. Never an admin.
pub async fn stand_in<A: AccessStore>(
    access: &Access<A>,
    acting: &Acting,
    now: u64,
) -> Option<Access<StandIn>> {
    let persona = acting.persona.as_ref()?;
    let schema = Schema::parse(SCHEMA).ok()?;
    let levels = Levels::parse(LEVELS, &schema).ok()?;
    let appointment = match persona.level.as_deref() {
        Some(level)
            if matches!(
                access.check_as(&acting.real.sub, TUNE, Some(level)).await,
                Ok(true)
            ) =>
        {
            Some(Appointment {
                sub: sample_sub(&acting.real.sub),
                relation: level.to_owned(),
                label: None,
                email: None,
                appointed_by: acting.real.sub.clone(),
                appointed_at: now,
            })
        }
        _ => None,
    };
    let admins: Vec<Relationship> = Vec::new();
    Access::new(schema, levels, admins, StandIn(appointment)).ok()
}

/// The stand-in access store: at most the persona's own appointment, and
/// nothing can be written to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandIn(Option<Appointment>);

const READ_ONLY: &str = "a persona's access can't be changed";

// The trait's signatures: nothing here waits.
#[allow(clippy::unused_async_trait_impl)]
impl AccessStore for StandIn {
    async fn appointment(&self, sub: &str) -> Result<Option<Appointment>, StoreError> {
        Ok(self.0.clone().filter(|a| a.sub == sub))
    }

    async fn appointments(&self) -> Result<Vec<Appointment>, StoreError> {
        Ok(self.0.clone().into_iter().collect())
    }

    async fn requests(&self) -> Result<Vec<AccessRequest>, StoreError> {
        Ok(Vec::new())
    }

    async fn put_request(&self, _: &AccessRequest) -> Result<(), StoreError> {
        Err(StoreError(READ_ONLY.to_owned()))
    }

    async fn delete_request(&self, _: &str) -> Result<(), StoreError> {
        Err(StoreError(READ_ONLY.to_owned()))
    }

    async fn delete_requests_before(&self, _: u64) -> Result<(), StoreError> {
        Err(StoreError(READ_ONLY.to_owned()))
    }

    async fn set_label(&self, _: &str, _: Option<&str>) -> Result<(), StoreError> {
        Err(StoreError(READ_ONLY.to_owned()))
    }

    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError> {
        Ok(None)
    }

    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError> {
        Ok(Vec::new())
    }

    async fn commit(&self, _: &Change, _: &HistoryEntry) -> Result<(), StoreError> {
        Err(StoreError(READ_ONLY.to_owned()))
    }
}

#[cfg(test)]
mod tests;
