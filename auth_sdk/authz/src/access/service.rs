//! [`Access`]: the appointments logic, the same on every store.

use crate::grants::{RESOURCE_ID, SUBJECT_TYPE};
use crate::levels::{ADMIN, APPOINT, Levels, TESTER};
use crate::{Authorizer, Error, Object, Relationship, Schema};

use super::chain::{self, ChainBreak, GENESIS};
use super::{
    AccessError, AccessRequest, AccessStore, Appointment, Change, HistoryEntry, STALE_REQUEST_SECS,
};

/// One app's access: its schema and levels, its admin from the sealed
/// grant (the Worker's `AUTHZ_RELATIONSHIPS` secret), and its store.
#[derive(Debug, Clone)]
pub struct Access<S> {
    schema: Schema,
    levels: Levels,
    admins: Vec<Relationship>,
    resource: Object,
    admin_only: Authorizer,
    store: S,
}

impl<S> Access<S> {
    /// The store, so an app's tests can make a [`super::MemoryStore`] fail.
    #[must_use]
    pub fn store(&self) -> &S {
        &self.store
    }
}

impl<S: AccessStore> Access<S> {
    /// Ties the parts together. `admins` are the opened grant's
    /// relationships; only `<main type>:main#admin@user:...` ones are kept
    /// and any other is an error, so a mistaken secret fails the deploy.
    ///
    /// # Errors
    ///
    /// [`Error::NotAllowed`] for a relationship that isn't the admin on the
    /// app's main type.
    pub fn new(
        schema: Schema,
        levels: Levels,
        admins: Vec<Relationship>,
        store: S,
    ) -> Result<Self, Error> {
        let resource = Object::new(levels.resource_type(), RESOURCE_ID)?;
        for admin in &admins {
            if admin.resource() != &resource
                || admin.relation() != ADMIN
                || admin.subject().kind() != SUBJECT_TYPE
            {
                return Err(Error::NotAllowed {
                    relationship: admin.to_string(),
                    message: format!(
                        "the sealed grants hold only `{resource}#admin@{SUBJECT_TYPE}:...`"
                    ),
                });
            }
        }
        let admin_only = Authorizer::new(schema.clone(), admins.clone())?;
        Ok(Self {
            schema,
            levels,
            admins,
            resource,
            admin_only,
            store,
        })
    }

    /// The app's levels, for the People and access page.
    #[must_use]
    pub fn levels(&self) -> &Levels {
        &self.levels
    }

    /// Whether `sub` is an admin, from the sealed grant.
    #[must_use]
    pub fn is_admin(&self, sub: &str) -> bool {
        self.admins.iter().any(|a| a.subject().id() == sub)
    }

    /// Whether `sub` has `permission` on the app (`<main type>:main`).
    /// Reads their row; a store error or a row with a relation that isn't
    /// a level counts as no row, so only the admin's grant is left.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownPermission`] when the code asks for something the
    /// schema doesn't define as a permission: a bug, not a "no".
    pub async fn check(&self, sub: &str, permission: &str) -> Result<bool, Error> {
        let Ok(user) = Object::new(SUBJECT_TYPE, sub) else {
            return Ok(false);
        };
        self.authorizer(sub)
            .await
            .check(&user, permission, &self.resource)
    }

    /// Whether `sub` has `permission`, viewing as `level` when given: then
    /// they need it from their real access ([`Access::check`]) and from
    /// that level alone, so viewing as a level only ever hides powers
    /// (decision 0007 item 6). A `level` that isn't one of the app's
    /// levels grants nothing.
    ///
    /// # Errors
    ///
    /// As [`Access::check`].
    pub async fn check_as(
        &self,
        sub: &str,
        permission: &str,
        level: Option<&str>,
    ) -> Result<bool, Error> {
        if !self.check(sub, permission).await? {
            return Ok(false);
        }
        let Some(level) = level else {
            return Ok(true);
        };
        let (Some(_), Ok(user)) = (self.levels.get(level), Object::new(SUBJECT_TYPE, sub)) else {
            return Ok(false);
        };
        let Ok(held) = self.relationship(sub, level) else {
            return Ok(false);
        };
        let Ok(only_level) = Authorizer::new(self.schema.clone(), vec![held]) else {
            return Ok(false);
        };
        only_level.check(&user, permission, &self.resource)
    }

    /// Whether `sub` holds the [`TESTER`] level (decision 0007 item 5). A
    /// store error counts as no.
    pub async fn is_tester(&self, sub: &str) -> bool {
        matches!(self.store.appointment(sub).await, Ok(Some(row)) if row.relation == TESTER)
    }

    /// Whether `sub` may turn a persona on for themselves: the admin (who
    /// has `appoint`) or a tester. Fails closed.
    pub async fn may_use_personas(&self, sub: &str) -> bool {
        matches!(self.check(sub, APPOINT).await, Ok(true)) || self.is_tester(sub).await
    }

    /// The admins' account IDs, from the sealed grant, so the Flags page
    /// can offer the admin themselves when picking a person.
    pub fn admin_subs(&self) -> impl Iterator<Item = &str> {
        self.admins.iter().map(|a| a.subject().id())
    }

    /// The admin's grant plus `sub`'s own row, if it names a level. A
    /// [`TESTER`] row names no relation in the schema, so it adds nothing.
    pub async fn authorizer(&self, sub: &str) -> Authorizer {
        if let Ok(Some(row)) = self.store.appointment(sub).await
            && self.levels.get(&row.relation).is_some()
            && let Ok(held) = self.relationship(sub, &row.relation)
        {
            let mut relationships = self.admins.clone();
            relationships.push(held);
            if let Ok(authorizer) = Authorizer::new(self.schema.clone(), relationships) {
                return authorizer;
            }
        }
        self.admin_only.clone()
    }

    /// Called when a signed-in person opens the management app: refreshes
    /// an appointee's email. It records nothing for anyone else: someone
    /// without access asks with [`Access::ask`], by pressing "Request
    /// access", so the app keeps no email of people who only looked.
    ///
    /// # Errors
    ///
    /// [`AccessError::Store`].
    pub async fn signed_in(&self, sub: &str, email: &str) -> Result<(), AccessError> {
        if !self.is_admin(sub) && self.store.appointment(sub).await?.is_some() {
            self.store.refresh_email(sub, email).await?;
        }
        Ok(())
    }

    /// `sub` pressed "Request access": records their request, with the
    /// email from their verified token, for the admin's People and access
    /// page. Asking again refreshes it (and its 30 days).
    ///
    /// # Errors
    ///
    /// [`AccessError::IsAdmin`] or [`AccessError::AlreadyAppointed`] for
    /// someone who has access already, [`AccessError::BadSubject`], or
    /// [`AccessError::Store`].
    pub async fn ask(&self, sub: &str, email: &str, now: u64) -> Result<(), AccessError> {
        if self.is_admin(sub) {
            return Err(AccessError::IsAdmin);
        }
        subject(sub)?;
        if self.store.appointment(sub).await?.is_some() {
            return Err(AccessError::AlreadyAppointed);
        }
        self.store
            .put_request(&AccessRequest {
                sub: sub.to_owned(),
                email: email.to_owned(),
                requested_at: now,
            })
            .await?;
        Ok(())
    }

    /// When `sub` last asked for access, if their request is still
    /// waiting: what their own "no access" page shows. It tells them
    /// nothing about anyone else.
    ///
    /// # Errors
    ///
    /// [`AccessError::Store`].
    pub async fn my_request(&self, sub: &str, now: u64) -> Result<Option<u64>, AccessError> {
        let cutoff = now.saturating_sub(STALE_REQUEST_SECS);
        Ok(self
            .store
            .requests()
            .await?
            .into_iter()
            .find(|r| r.sub == sub && r.requested_at >= cutoff)
            .map(|r| r.requested_at))
    }

    /// How many requests are waiting, for the admin's notice in the app.
    /// Stale ones (older than 30 days) don't count.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] or [`AccessError::Store`].
    pub async fn waiting(&self, actor: &str, now: u64) -> Result<usize, AccessError> {
        let cutoff = now.saturating_sub(STALE_REQUEST_SECS);
        Ok(self
            .requests(actor)
            .await?
            .iter()
            .filter(|r| r.requested_at >= cutoff)
            .count())
    }

    /// Gives `sub` the level `relation`. Their request, if any, goes.
    ///
    /// # Errors
    ///
    /// [`AccessError`] when the actor can't appoint, the level or subject
    /// is wrong, they are the admin or already appointed, or the store
    /// fails (nothing is changed then).
    pub async fn appoint(
        &self,
        actor: &str,
        sub: &str,
        relation: &str,
        email: &str,
        reason: &str,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        self.may_change(actor, sub, relation).await?;
        if self.store.appointment(sub).await?.is_some() {
            return Err(AccessError::AlreadyAppointed);
        }
        let change = Change::Appoint(Appointment {
            sub: sub.to_owned(),
            relation: relation.to_owned(),
            email: email.to_owned(),
            appointed_by: actor.to_owned(),
            appointed_at: now,
        });
        self.record(change, actor, sub, None, Some(relation), reason, now)
            .await
    }

    /// Moves `sub` to the level `relation`.
    ///
    /// # Errors
    ///
    /// As [`Access::appoint`], or [`AccessError::NotAppointed`].
    pub async fn change_level(
        &self,
        actor: &str,
        sub: &str,
        relation: &str,
        reason: &str,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        self.may_change(actor, sub, relation).await?;
        let row = self
            .store
            .appointment(sub)
            .await?
            .ok_or(AccessError::NotAppointed)?;
        let change = Change::ChangeLevel {
            sub: sub.to_owned(),
            relation: relation.to_owned(),
        };
        self.record(
            change,
            actor,
            sub,
            Some(&row.relation),
            Some(relation),
            reason,
            now,
        )
        .await
    }

    /// Takes `sub`'s level away; it stops working on their next request.
    ///
    /// # Errors
    ///
    /// As [`Access::change_level`].
    pub async fn remove(
        &self,
        actor: &str,
        sub: &str,
        reason: &str,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        self.may_appoint(actor).await?;
        if self.is_admin(sub) {
            return Err(AccessError::IsAdmin);
        }
        let row = self
            .store
            .appointment(sub)
            .await?
            .ok_or(AccessError::NotAppointed)?;
        let change = Change::Remove {
            sub: sub.to_owned(),
        };
        self.record(change, actor, sub, Some(&row.relation), None, reason, now)
            .await
    }

    /// Deletes `sub`'s request without giving them anything.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] or [`AccessError::Store`].
    pub async fn decline(&self, actor: &str, sub: &str) -> Result<(), AccessError> {
        self.may_appoint(actor).await?;
        Ok(self.store.delete_request(sub).await?)
    }

    /// Deletes requests older than [`STALE_REQUEST_SECS`].
    ///
    /// # Errors
    ///
    /// [`AccessError::Store`].
    pub async fn prune_requests(&self, now: u64) -> Result<(), AccessError> {
        let cutoff = now.saturating_sub(STALE_REQUEST_SECS);
        Ok(self.store.delete_requests_before(cutoff).await?)
    }

    /// Requests waiting, for the admin.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] or [`AccessError::Store`].
    pub async fn requests(&self, actor: &str) -> Result<Vec<AccessRequest>, AccessError> {
        self.may_appoint(actor).await?;
        Ok(self.store.requests().await?)
    }

    /// Everyone with a level, for the admin. The admin isn't a row; the
    /// page shows them from [`Access::is_admin`] as "set in the repo".
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] or [`AccessError::Store`].
    pub async fn appointments(&self, actor: &str) -> Result<Vec<Appointment>, AccessError> {
        self.may_appoint(actor).await?;
        Ok(self.store.appointments().await?)
    }

    /// The history, oldest first, for the admin.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] or [`AccessError::Store`].
    pub async fn history(&self, actor: &str) -> Result<Vec<HistoryEntry>, AccessError> {
        self.may_appoint(actor).await?;
        Ok(self.store.history().await?)
    }

    /// Checks the history's hash chain, for the weekly digest.
    ///
    /// # Errors
    ///
    /// [`AccessError::Store`] when it can't be read; the inner result is
    /// the first [`ChainBreak`].
    pub async fn verify_history(&self) -> Result<Result<(), ChainBreak>, AccessError> {
        Ok(chain::verify(&self.store.history().await?))
    }

    async fn may_appoint(&self, actor: &str) -> Result<(), AccessError> {
        match self.check(actor, APPOINT).await {
            Ok(true) => Ok(()),
            _ => Err(AccessError::Forbidden),
        }
    }

    async fn may_change(&self, actor: &str, sub: &str, relation: &str) -> Result<(), AccessError> {
        self.may_appoint(actor).await?;
        if !self.levels.can_give(relation) {
            return Err(AccessError::UnknownLevel(relation.to_owned()));
        }
        if self.is_admin(sub) {
            return Err(AccessError::IsAdmin);
        }
        subject(sub)?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // One history row's fields.
    async fn record(
        &self,
        change: Change,
        actor: &str,
        sub: &str,
        level_before: Option<&str>,
        level_after: Option<&str>,
        reason: &str,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        let last = self.store.last_entry().await?;
        let mut entry = HistoryEntry {
            id: last.as_ref().map_or(1, |e| e.id + 1),
            at: now,
            actor_sub: actor.to_owned(),
            sub: sub.to_owned(),
            level_before: level_before.map(str::to_owned),
            level_after: level_after.map(str::to_owned),
            reason: reason.to_owned(),
            prev_hash: last.map_or_else(|| GENESIS.to_owned(), |e| e.hash),
            hash: String::new(),
        };
        entry.hash = chain::hash(&entry);
        self.store.commit(&change, &entry).await?;
        Ok(entry)
    }

    fn relationship(&self, sub: &str, relation: &str) -> Result<Relationship, Error> {
        Relationship::new(
            self.resource.clone(),
            relation,
            Object::new(SUBJECT_TYPE, sub)?,
        )
    }
}

fn subject(sub: &str) -> Result<Object, AccessError> {
    Object::new(SUBJECT_TYPE, sub).map_err(AccessError::BadSubject)
}
