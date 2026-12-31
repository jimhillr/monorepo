//! [`FlagService`]: the flags and personas logic, the same on every store.

use std::cell::RefCell;

use crate::access::HistoryStart;
use crate::access::{Access, AccessStore};
use crate::grants::SUBJECT_TYPE;
use crate::levels::APPOINT;
use crate::{Error, Object};

use super::decl::{Flags, Personas};
use super::{
    ChainBreak, Change, EVERYONE, FlagError, FlagStore, HistoryEntry, PERSONA_FLAG, PERSONA_SECS,
    Resolved, STATES_CACHE_SECS, State, StateRow, UserSetting, chain,
};

/// The reason written for a persona turned on or off.
const PERSONA_WHY: &str = "persona";

/// One app's flags and personas and their store. A Worker keeps one per
/// isolate, so the states for everyone are read at most once a minute.
#[derive(Debug)]
pub struct FlagService<S> {
    flags: Flags,
    personas: Personas,
    store: S,
    cache: RefCell<Option<(u64, Vec<StateRow>)>>,
}

impl<S> FlagService<S> {
    /// Ties the parts together.
    #[must_use]
    pub fn new(flags: Flags, personas: Personas, store: S) -> Self {
        Self {
            flags,
            personas,
            store,
            cache: RefCell::new(None),
        }
    }

    /// The declared flags, for the Flags page.
    #[must_use]
    pub fn flags(&self) -> &Flags {
        &self.flags
    }

    /// The declared personas, for the Personas page and switcher.
    #[must_use]
    pub fn personas(&self) -> &Personas {
        &self.personas
    }

    /// The store, so an app's tests can make a memory store fail.
    #[must_use]
    pub fn store(&self) -> &S {
        &self.store
    }
}

impl<S: FlagStore> FlagService<S> {
    /// `sub`'s choices (or a signed-out visitor's, with `None`): one read
    /// of their own settings, and the states for everyone from memory if
    /// read in the last 60 seconds. A store error leaves its layer out, so
    /// the worst case is the code defaults.
    pub async fn resolve(&self, sub: Option<&str>, now: u64) -> Resolved {
        if self.flags.is_empty() && self.personas.personas().is_empty() {
            return Resolved::defaults(&self.flags);
        }
        let states = self.states(now).await;
        let mine = match sub {
            Some(sub) => self.store.user_settings(sub).await.ok(),
            None => None,
        };
        Resolved::resolve(
            &self.flags,
            &self.personas,
            states.as_deref(),
            mine.as_deref(),
            now,
        )
    }

    /// Whether `sub` has `permission`, narrowed by their persona: with a
    /// persona that views as a level, they need the permission both from
    /// their real access and from that level alone (decision 0007 item 6).
    /// A persona never adds a permission.
    ///
    /// # Errors
    ///
    /// As [`Access::check`]: asking for a permission the schema doesn't
    /// define.
    pub async fn check<A: AccessStore>(
        &self,
        access: &Access<A>,
        sub: &str,
        permission: &str,
        resolved: &Resolved,
    ) -> Result<bool, Error> {
        let level = resolved.persona().and_then(|p| p.level.as_deref());
        access.check_as(sub, permission, level).await
    }

    /// Sets `flag`'s state for everyone.
    ///
    /// # Errors
    ///
    /// [`FlagError`] when the actor isn't an admin, the flag isn't
    /// declared or can't be on for everyone yet, there's no reason, or the
    /// store fails (nothing changes).
    pub async fn set_state<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
        flag: &str,
        state: State,
        why: &str,
        now: u64,
    ) -> Result<HistoryEntry, FlagError> {
        self.may_set(access, actor, why).await?;
        if let Some(until) = &self.declared(flag)?.people_only
            && state == State::On
        {
            return Err(FlagError::PeopleOnly {
                flag: flag.to_owned(),
                until: until.clone(),
            });
        }
        let before = self
            .store
            .states()
            .await?
            .into_iter()
            .find(|s| s.flag == flag)
            .map(|s| s.state);
        let change = Change::SetState(StateRow {
            flag: flag.to_owned(),
            state: state.as_str().to_owned(),
            set_by: actor.to_owned(),
            set_at: now,
        });
        let entry = Row {
            actor,
            sub: EVERYONE,
            flag,
            before: before.as_deref(),
            after: Some(state.as_str()),
            why,
            now,
        };
        let entry = self.record(change, entry).await?;
        *self.cache.borrow_mut() = None;
        Ok(entry)
    }

    /// Sets one person's choice for `flag`, until `ends_at` if given.
    ///
    /// # Errors
    ///
    /// As [`FlagService::set_state`], or a choice the flag doesn't have,
    /// a bad subject, or an end date already past.
    #[allow(clippy::too_many_arguments)] // One setting's fields.
    pub async fn set_for<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
        sub: &str,
        flag: &str,
        choice: &str,
        why: &str,
        ends_at: Option<u64>,
        now: u64,
    ) -> Result<HistoryEntry, FlagError> {
        self.may_set(access, actor, why).await?;
        let declared = self.declared(flag)?;
        if !declared.has(choice) {
            return Err(FlagError::UnknownChoice {
                flag: flag.to_owned(),
                choice: choice.to_owned(),
            });
        }
        subject(sub)?;
        if ends_at.is_some_and(|end| end <= now) {
            return Err(FlagError::EndsInThePast);
        }
        let before = self.current(sub, flag).await?;
        let change = Change::SetUser(UserSetting {
            sub: sub.to_owned(),
            flag: flag.to_owned(),
            choice: choice.to_owned(),
            expires_at: ends_at,
            set_by: actor.to_owned(),
            set_at: now,
            why: why.to_owned(),
        });
        let entry = Row {
            actor,
            sub,
            flag,
            before: before.as_deref(),
            after: Some(choice),
            why,
            now,
        };
        self.record(change, entry).await
    }

    /// Clears one person's choice for `flag`, so the state for everyone
    /// applies to them again.
    ///
    /// # Errors
    ///
    /// As [`FlagService::set_state`].
    pub async fn clear_for<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
        sub: &str,
        flag: &str,
        why: &str,
        now: u64,
    ) -> Result<HistoryEntry, FlagError> {
        self.may_set(access, actor, why).await?;
        self.declared(flag)?;
        let before = self.current(sub, flag).await?;
        let change = Change::ClearUser {
            sub: sub.to_owned(),
            flag: flag.to_owned(),
        };
        let entry = Row {
            actor,
            sub,
            flag,
            before: before.as_deref(),
            after: None,
            why,
            now,
        };
        self.record(change, entry).await
    }

    /// Turns `persona` on for the actor themselves, for 8 hours (decision
    /// 0007 item 5). There is no way to turn one on for anyone else.
    ///
    /// # Errors
    ///
    /// [`FlagError::Forbidden`] for someone who is neither an admin nor a
    /// tester, an unknown persona, or the store.
    pub async fn start_persona<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
        persona: &str,
        now: u64,
    ) -> Result<HistoryEntry, FlagError> {
        if !access.may_use_personas(actor).await {
            return Err(FlagError::Forbidden);
        }
        if self.personas.get(persona).is_none() {
            return Err(FlagError::UnknownPersona(persona.to_owned()));
        }
        let before = self.current(actor, PERSONA_FLAG).await?;
        let change = Change::SetUser(UserSetting {
            sub: actor.to_owned(),
            flag: PERSONA_FLAG.to_owned(),
            choice: persona.to_owned(),
            expires_at: Some(now + PERSONA_SECS),
            set_by: actor.to_owned(),
            set_at: now,
            why: PERSONA_WHY.to_owned(),
        });
        let entry = Row {
            actor,
            sub: actor,
            flag: PERSONA_FLAG,
            before: before.as_deref(),
            after: Some(persona),
            why: PERSONA_WHY,
            now,
        };
        self.record(change, entry).await
    }

    /// Turns the actor's own persona off: the banner's **Stop**, and at
    /// sign-out. Anyone may stop their own; with none on it does nothing.
    ///
    /// # Errors
    ///
    /// [`FlagError::Store`].
    pub async fn stop_persona(
        &self,
        actor: &str,
        now: u64,
    ) -> Result<Option<HistoryEntry>, FlagError> {
        let Some(before) = self.current(actor, PERSONA_FLAG).await? else {
            return Ok(None);
        };
        let change = Change::ClearUser {
            sub: actor.to_owned(),
            flag: PERSONA_FLAG.to_owned(),
        };
        let entry = Row {
            actor,
            sub: actor,
            flag: PERSONA_FLAG,
            before: Some(&before),
            after: None,
            why: PERSONA_WHY,
            now,
        };
        Ok(Some(self.record(change, entry).await?))
    }

    /// Every state for everyone, for the admin's Flags page.
    ///
    /// # Errors
    ///
    /// [`FlagError::Forbidden`] or [`FlagError::Store`].
    pub async fn states_for_admin<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
    ) -> Result<Vec<StateRow>, FlagError> {
        self.may_read(access, actor).await?;
        Ok(self.store.states().await?)
    }

    /// Every per-user setting, for the admin's Flags page.
    ///
    /// # Errors
    ///
    /// [`FlagError::Forbidden`] or [`FlagError::Store`].
    pub async fn user_settings<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
    ) -> Result<Vec<UserSetting>, FlagError> {
        self.may_read(access, actor).await?;
        Ok(self.store.all_user_settings().await?)
    }

    /// The history, oldest first, for the admin.
    ///
    /// # Errors
    ///
    /// [`FlagError::Forbidden`] or [`FlagError::Store`].
    pub async fn history<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
    ) -> Result<Vec<HistoryEntry>, FlagError> {
        self.may_read(access, actor).await?;
        Ok(self.store.history().await?)
    }

    /// Checks the history's hash chain, for the weekly check.
    ///
    /// # Errors
    ///
    /// [`FlagError::Store`] when it can't be read; the inner result is the
    /// first [`ChainBreak`].
    pub async fn verify_history(&self) -> Result<Result<(), ChainBreak>, FlagError> {
        let start = self.store.history_start().await?;
        Ok(chain::verify(&start, &self.store.history().await?))
    }

    async fn states(&self, now: u64) -> Option<Vec<StateRow>> {
        if let Some((at, rows)) = &*self.cache.borrow()
            && now >= *at
            && now < at + STATES_CACHE_SECS
        {
            return Some(rows.clone());
        }
        let rows = self.store.states().await.ok()?;
        *self.cache.borrow_mut() = Some((now, rows.clone()));
        Some(rows)
    }

    async fn current(&self, sub: &str, flag: &str) -> Result<Option<String>, FlagError> {
        Ok(self
            .store
            .user_settings(sub)
            .await?
            .into_iter()
            .find(|s| s.flag == flag)
            .map(|s| s.choice))
    }

    fn declared(&self, flag: &str) -> Result<&super::Flag, FlagError> {
        self.flags
            .get(flag)
            .ok_or_else(|| FlagError::UnknownFlag(flag.to_owned()))
    }

    async fn may_read<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
    ) -> Result<(), FlagError> {
        match access.check(actor, APPOINT).await {
            Ok(true) => Ok(()),
            _ => Err(FlagError::Forbidden),
        }
    }

    async fn may_set<A: AccessStore>(
        &self,
        access: &Access<A>,
        actor: &str,
        why: &str,
    ) -> Result<(), FlagError> {
        self.may_read(access, actor).await?;
        if why.trim().is_empty() {
            return Err(FlagError::NeedsWhy);
        }
        Ok(())
    }

    async fn record(&self, change: Change, row: Row<'_>) -> Result<HistoryEntry, FlagError> {
        let before = match self.store.last_entry().await? {
            Some(last) => HistoryStart {
                id: last.id,
                hash: last.hash,
            },
            None => self.store.history_start().await?,
        };
        let mut entry = HistoryEntry {
            id: before.id + 1,
            at: row.now,
            actor_sub: row.actor.to_owned(),
            sub: row.sub.to_owned(),
            flag: row.flag.to_owned(),
            before: row.before.map(str::to_owned),
            after: row.after.map(str::to_owned),
            why: row.why.to_owned(),
            prev_hash: before.hash,
            hash: String::new(),
        };
        entry.hash = chain::hash(&entry);
        self.store.commit(&change, &entry).await?;
        Ok(entry)
    }
}

/// A history row's fields before its id and hashes.
struct Row<'a> {
    actor: &'a str,
    sub: &'a str,
    flag: &'a str,
    before: Option<&'a str>,
    after: Option<&'a str>,
    why: &'a str,
    now: u64,
}

fn subject(sub: &str) -> Result<Object, FlagError> {
    Object::new(SUBJECT_TYPE, sub).map_err(FlagError::BadSubject)
}
