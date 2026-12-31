//! [`Access`]: the appointments logic, the same on every store.

use crate::grants::{RESOURCE_ID, SUBJECT_TYPE};
use crate::levels::{ADMIN, APPOINT, Levels, TESTER};
use crate::{Authorizer, Error, Object, Relationship, Schema};

use super::admins::Admins;
use super::chain::{self, ChainBreak, HistoryStart};
use super::{
    AccessError, AccessRequest, AccessStore, Appointment, Change, HistoryEntry, Names,
    STALE_REQUEST_SECS,
};

/// One app's access: its schema and levels, where its admins are kept
/// (the app's own store, or the sealed grant), and its store.
#[derive(Debug, Clone)]
pub struct Access<S> {
    schema: Schema,
    pub(super) levels: Levels,
    pub(super) admins: Admins,
    resource: Object,
    admin_only: Authorizer,
    pub(super) store: S,
}

impl<S> Access<S> {
    /// The store, so an app's tests can make a [`super::MemoryStore`] fail.
    #[must_use]
    pub fn store(&self) -> &S {
        &self.store
    }
}

impl<S: AccessStore> Access<S> {
    /// An app whose admins are rows in its own store, like any level
    /// (decision 0006): [`Access::bootstrap`] makes the first one, and from
    /// then on admins make and remove admins in the app. With no admin row,
    /// or a store that can't be read, nobody is an admin.
    ///
    /// The app's D1 migrations hold both [`super::Sql::migration`] and
    /// [`super::Sql::admin_migration`].
    ///
    /// # Errors
    ///
    /// [`Error`] when the levels don't belong to the schema.
    pub fn in_app(schema: Schema, levels: Levels, store: S) -> Result<Self, Error> {
        let resource = Object::new(levels.resource_type(), RESOURCE_ID)?;
        let admin_only = Authorizer::new(schema.clone(), Vec::new())?;
        Ok(Self {
            schema,
            levels,
            admins: Admins::InApp,
            resource,
            admin_only,
            store,
        })
    }

    /// An app whose admin is still the sealed grant (decision 0002), until
    /// it moves to [`Access::in_app`]. `admins` are the opened grant's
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
        super::admins::only_admins(&admins, &resource)?;
        let admin_only = Authorizer::new(schema.clone(), admins.clone())?;
        Ok(Self {
            schema,
            levels,
            admins: Admins::Sealed(admins),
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

    pub(super) fn resource(&self) -> &Object {
        &self.resource
    }

    /// Whether `sub` has `permission` on the app (`<main type>:main`).
    /// Reads their row; a store error or a row with a relation that isn't
    /// a level (or, in the app, `admin`) counts as no row, so only a sealed
    /// admin is left.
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

    /// The sealed admin's grant, if the app still has one, plus `sub`'s own
    /// row, if it names a level (or `admin`, when admins are in the app). A
    /// [`TESTER`] row names no relation in the schema, so it adds nothing.
    pub async fn authorizer(&self, sub: &str) -> Authorizer {
        if let Ok(Some(row)) = self.store.appointment(sub).await
            && (self.levels.get(&row.relation).is_some()
                || (row.relation == ADMIN && self.admins_in_app()))
            && let Ok(held) = self.relationship(sub, &row.relation)
        {
            let mut relationships = self.admins.sealed().to_vec();
            relationships.push(held);
            if let Ok(authorizer) = Authorizer::new(self.schema.clone(), relationships) {
                return authorizer;
            }
        }
        self.admin_only.clone()
    }

    /// `sub` pressed "Request access": records their request, with the
    /// email from their verified token and the `name` they typed (may be
    /// empty), for the admin's People and access page. Asking again
    /// refreshes it (and its 30 days). Nothing is kept of someone who only
    /// looked.
    ///
    /// # Errors
    ///
    /// [`AccessError::IsAdmin`] or [`AccessError::AlreadyAppointed`] for
    /// someone who has access already, [`AccessError::BadSubject`],
    /// [`AccessError::BadName`], or [`AccessError::Store`].
    pub async fn ask(
        &self,
        sub: &str,
        name: &str,
        email: &str,
        now: u64,
    ) -> Result<(), AccessError> {
        if self.is_sealed_admin(sub) {
            return Err(AccessError::IsAdmin);
        }
        subject(sub)?;
        let name = self.store.names().keep(name)?;
        if self.store.appointment(sub).await?.is_some() {
            return Err(AccessError::AlreadyAppointed);
        }
        self.store
            .put_request(&AccessRequest {
                sub: sub.to_owned(),
                name,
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

    /// Gives `sub` the level `relation`, and calls them `label` from then
    /// on (empty for none). Their request, if any, goes, and its email with
    /// it. `admin` needs their waiting request (decision 0006 item 2).
    ///
    /// # Errors
    ///
    /// [`AccessError`] when the actor can't appoint, the level or subject
    /// or label is wrong, they are the admin or already appointed, or the store
    /// fails (nothing is changed then).
    pub async fn appoint(
        &self,
        actor: &str,
        sub: &str,
        relation: &str,
        label: &str,
        reason: &str,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        self.may_change(actor, sub, relation).await?;
        let names = self.store.names();
        let label = names.keep(label)?;
        if self.store.appointment(sub).await?.is_some() {
            return Err(AccessError::AlreadyAppointed);
        }
        let requests = self.store.requests().await?;
        let request = requests.into_iter().find(|r| r.sub == sub);
        let cutoff = now.saturating_sub(STALE_REQUEST_SECS);
        if relation == ADMIN && request.as_ref().is_none_or(|r| r.requested_at < cutoff) {
            return Err(AccessError::NoRequest);
        }
        let change = Change::Appoint(Appointment {
            sub: sub.to_owned(),
            relation: relation.to_owned(),
            label,
            email: match names {
                Names::Labels => None,
                Names::Emails => request.map(|r| r.email),
            },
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
    /// As [`Access::appoint`], or [`AccessError::NotAppointed`], or
    /// [`AccessError::LastAdmin`] for the only admin.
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
        if relation == ADMIN && row.relation == ADMIN {
            return Err(AccessError::AlreadyAppointed);
        }
        self.keeps_an_admin(&row).await?;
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

    /// Calls `sub` `label` from now on, or nothing when it is empty. It
    /// changes nobody's access, so the history has no row for it: a label
    /// goes with the access, and the history stays.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`], [`AccessError::BadName`],
    /// [`AccessError::NotAppointed`] or [`AccessError::Store`].
    pub async fn set_label(&self, actor: &str, sub: &str, label: &str) -> Result<(), AccessError> {
        self.may_appoint(actor).await?;
        let names = self.store.names();
        if names == Names::Emails {
            return Err(AccessError::BadName);
        }
        let label = names.keep(label)?;
        if self.store.appointment(sub).await?.is_none() {
            return Err(AccessError::NotAppointed);
        }
        Ok(self.store.set_label(sub, label.as_deref()).await?)
    }

    /// Whether this app's tables keep a label for each person, rather than
    /// their email ([`Names`]).
    #[must_use]
    pub fn keeps_labels(&self) -> bool {
        self.store.names() == Names::Labels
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
        if self.is_sealed_admin(sub) {
            return Err(AccessError::IsAdmin);
        }
        let row = self
            .store
            .appointment(sub)
            .await?
            .ok_or(AccessError::NotAppointed)?;
        self.keeps_an_admin(&row).await?;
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

    /// Everyone with a level, for the admin. Admins kept in the app are
    /// rows here too; a sealed admin isn't, and the page shows them as "set
    /// in the repo".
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
        let start = self.store.history_start().await?;
        Ok(chain::verify(&start, &self.store.history().await?))
    }

    /// Whether `actor` may appoint: the same answer as [`Access::check`]
    /// with `appoint`, but when admins are in the app it tells a store that
    /// can't be read apart from a "no", so an admin isn't told they aren't
    /// one during an outage.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] or, only when admins are in the app,
    /// [`AccessError::Store`].
    pub async fn may_appoint(&self, actor: &str) -> Result<(), AccessError> {
        if matches!(self.check(actor, APPOINT).await, Ok(true)) {
            return Ok(());
        }
        if self.admins_in_app() {
            self.store.appointment(actor).await?;
        }
        Err(AccessError::Forbidden)
    }

    async fn may_change(&self, actor: &str, sub: &str, relation: &str) -> Result<(), AccessError> {
        self.may_appoint(actor).await?;
        let can_give =
            self.levels.can_give(relation) || (relation == ADMIN && self.admins_in_app());
        if !can_give {
            return Err(AccessError::UnknownLevel(relation.to_owned()));
        }
        if self.is_sealed_admin(sub) {
            return Err(AccessError::IsAdmin);
        }
        subject(sub)?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // One history row's fields.
    pub(super) async fn record(
        &self,
        change: Change,
        actor: &str,
        sub: &str,
        level_before: Option<&str>,
        level_after: Option<&str>,
        reason: &str,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        let before = match self.store.last_entry().await? {
            Some(last) => HistoryStart {
                id: last.id,
                hash: last.hash,
            },
            None => self.store.history_start().await?,
        };
        let mut entry = HistoryEntry {
            id: before.id + 1,
            at: now,
            actor_sub: actor.to_owned(),
            sub: sub.to_owned(),
            level_before: level_before.map(str::to_owned),
            level_after: level_after.map(str::to_owned),
            reason: reason.to_owned(),
            prev_hash: before.hash,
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

pub(super) fn subject(sub: &str) -> Result<Object, AccessError> {
    Object::new(SUBJECT_TYPE, sub).map_err(AccessError::BadSubject)
}
