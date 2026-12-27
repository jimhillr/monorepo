//! Admins as rows in the app ([decision 0006](../../../docs/decisions/0006-admin-is-an-in-app-role.md)
//! items 1 to 4, 6 and 7): who is one, how the first one is made, how the
//! owner gets back in, and why there is never none.

use crate::grants::SUBJECT_TYPE;
use crate::levels::ADMIN;
use crate::{Error, Object, Relationship};

use super::service::subject;
use super::{
    Access, AccessError, AccessStore, Appointment, Change, HistoryEntry, STALE_REQUEST_SECS,
};

/// The history reason of the row that makes an app's first admin.
pub const BOOTSTRAP_REASON: &str = "bootstrap";

/// The history reason of the row that makes the owner an admin while others
/// are admins ([`Access::recover`]).
pub const RECOVER_REASON: &str = "owner-recovery";

/// How long every admin sees a notice about a change to who is an admin:
/// 14 days, in seconds.
pub const ADMIN_NOTICE_SECS: u64 = 14 * 24 * 60 * 60;

/// What [`Access::bootstrap`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "log Bootstrap::problem, or a wrong secret stays unnoticed"]
pub enum Bootstrap {
    /// This person is now the app's first admin.
    Made,
    /// Nothing changed: they aren't the owner, or there is an admin.
    Nobody,
    /// The secret holds something that isn't an email, so it names nobody.
    NotAnEmail,
}

impl Bootstrap {
    /// What to write in the log when the secret can never name anyone. It
    /// never holds the secret's value.
    #[must_use]
    pub fn problem(self) -> Option<&'static str> {
        matches!(self, Self::NotAnEmail).then_some(
            "AUTHZ_BOOTSTRAP_ADMIN doesn't hold an email, so it names nobody (standards/docs/runbooks/bootstrap-first-admin.md)",
        )
    }
}

/// Whether `verified_email` is the owner's, `expected` (the
/// `AUTHZ_BOOTSTRAP_ADMIN` Worker secret). Case doesn't count, as in Auth0;
/// an unset secret or a sign-in without a verified email never matches.
fn is_owner(expected: &str, verified_email: Option<&str>) -> bool {
    let expected = expected.trim();
    expected.contains('@')
        && verified_email.is_some_and(|email| email.trim().eq_ignore_ascii_case(expected))
}

/// Where an app's admins are kept.
#[derive(Debug, Clone)]
pub(super) enum Admins {
    /// The opened sealed grant (decision 0002), until the app moves.
    Sealed(Vec<Relationship>),
    /// Rows in the app's own store, and nowhere else.
    InApp,
}

impl Admins {
    pub(super) fn sealed(&self) -> &[Relationship] {
        match self {
            Self::Sealed(admins) => admins,
            Self::InApp => &[],
        }
    }
}

/// Refuses anything but `<resource>#admin@user:...`.
pub(super) fn only_admins(admins: &[Relationship], resource: &Object) -> Result<(), Error> {
    for admin in admins {
        if admin.resource() != resource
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
    Ok(())
}

impl<S: AccessStore> Access<S> {
    /// Whether this app's admins are rows in its own store
    /// ([`Access::in_app`]) rather than a sealed grant.
    #[must_use]
    pub fn admins_in_app(&self) -> bool {
        matches!(self.admins, Admins::InApp)
    }

    /// The sealed admins' account IDs, so the Flags page can offer the
    /// admin themselves when picking a person. Empty when admins are in the
    /// app: they are among [`Access::appointments`] then.
    pub fn sealed_admin_subs(&self) -> impl Iterator<Item = &str> {
        self.admins.sealed().iter().map(|a| a.subject().id())
    }

    /// Whether `sub` is an admin set in the repo.
    #[must_use]
    pub fn is_sealed_admin(&self, sub: &str) -> bool {
        self.sealed_admin_subs().any(|a| a == sub)
    }

    /// Whether `sub` is an admin. A store error counts as no.
    pub async fn is_admin(&self, sub: &str) -> bool {
        self.is_sealed_admin(sub)
            || (self.admins_in_app()
                && matches!(self.store.appointment(sub).await, Ok(Some(row)) if row.relation == ADMIN))
    }

    /// Makes the signed-in `sub` the app's first admin (decision 0006
    /// item 4), and says whether it did. Only when all of these hold:
    ///
    /// - the app's admins are in the app, and it has none;
    /// - their `verified_email` is `expected`, the owner's email in the
    ///   `AUTHZ_BOOTSTRAP_ADMIN` Worker secret (an unset or empty one
    ///   matches nobody). It must come from a token the Worker verified for
    ///   the management API's audience, which carries an email only when it
    ///   is verified (`auth_sdk_token_check`'s `User`); never from a
    ///   request.
    ///
    /// Call it for a signed-in person before checking what they may do. It
    /// reads the store only for the owner.
    ///
    /// # Errors
    ///
    /// [`AccessError::BadSubject`] or [`AccessError::Store`]; nobody is an
    /// admin because of the call then.
    pub async fn bootstrap(
        &self,
        expected: &str,
        sub: &str,
        verified_email: Option<&str>,
        now: u64,
    ) -> Result<Bootstrap, AccessError> {
        let named = expected.trim();
        if !named.is_empty() && !named.contains('@') {
            return Ok(Bootstrap::NotAnEmail);
        }
        if !is_owner(expected, verified_email) {
            return Ok(Bootstrap::Nobody);
        }
        let email = verified_email.map_or_default(str::trim);
        Ok(if self.first_admin(sub, email, now).await? {
            Bootstrap::Made
        } else {
            Bootstrap::Nobody
        })
    }

    /// Whether [`Access::recover`] would make `sub` an admin: the app's
    /// admins are in the app, `verified_email` is the owner's, and `sub`
    /// isn't an admin already. Reads the store only for the owner.
    ///
    /// # Errors
    ///
    /// [`AccessError::Store`].
    pub async fn may_recover(
        &self,
        expected: &str,
        sub: &str,
        verified_email: Option<&str>,
    ) -> Result<bool, AccessError> {
        if !self.admins_in_app() || !is_owner(expected, verified_email) {
            return Ok(false);
        }
        let row = self.store.appointment(sub).await?;
        Ok(row.is_none_or(|row| row.relation != ADMIN))
    }

    /// Makes the owner an admin while the app has others, for when none of
    /// them can sign in (decision 0006 item 7): the app can't tell that
    /// from its rows, so the owner says so, by pressing a button. Everyone
    /// else keeps what they have, and every admin sees the change for
    /// [`ADMIN_NOTICE_SECS`]. `expected` and `verified_email` are as in
    /// [`Access::bootstrap`].
    ///
    /// Call it only for a deliberate press, never on a visit: an owner
    /// another admin removed would come back without anyone meaning it.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] when [`Access::may_recover`] says no,
    /// [`AccessError::BadSubject`] or [`AccessError::Store`].
    pub async fn recover(
        &self,
        expected: &str,
        sub: &str,
        verified_email: Option<&str>,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        if !self.may_recover(expected, sub, verified_email).await? {
            return Err(AccessError::Forbidden);
        }
        let email = verified_email.map_or_default(str::trim);
        self.own_admin_row(sub, email, RECOVER_REASON, now).await
    }

    /// Makes the admin named by an opened sealed grant the app's first
    /// admin row, and says whether it did: how an app moves from
    /// [`Access::new`] to [`Access::in_app`] without locking its admin out
    /// (decision 0006 item 5). Only while the app has no admin row, and only
    /// the first of `sealed`; an empty list does nothing. The row has no
    /// email until that person next opens the app ([`Access::signed_in`]).
    ///
    /// # Errors
    ///
    /// [`AccessError::BadSubject`] when `sealed` holds anything but this
    /// app's admin, or [`AccessError::Store`].
    pub async fn seed_from_sealed(
        &self,
        sealed: &[Relationship],
        now: u64,
    ) -> Result<bool, AccessError> {
        only_admins(sealed, self.resource()).map_err(AccessError::BadSubject)?;
        match sealed.first() {
            Some(admin) => self.first_admin(admin.subject().id(), "", now).await,
            None => Ok(false),
        }
    }

    /// Changes to who is an admin in the last [`ADMIN_NOTICE_SECS`], newest
    /// first, for the notice every admin sees.
    ///
    /// # Errors
    ///
    /// [`AccessError::Forbidden`] or [`AccessError::Store`].
    pub async fn admin_changes(
        &self,
        actor: &str,
        now: u64,
    ) -> Result<Vec<HistoryEntry>, AccessError> {
        let mut changes = self.history(actor).await?;
        changes.retain(|e| e.changes_an_admin() && e.at >= now.saturating_sub(ADMIN_NOTICE_SECS));
        changes.reverse();
        Ok(changes)
    }

    async fn first_admin(&self, sub: &str, email: &str, now: u64) -> Result<bool, AccessError> {
        if !self.admins_in_app() || self.has_admin().await? {
            return Ok(false);
        }
        match self.own_admin_row(sub, email, BOOTSTRAP_REASON, now).await {
            Ok(_) => Ok(true),
            // An app's first page makes several calls at once: another one
            // may have made the row first.
            Err(_) if self.has_admin().await? => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Gives `sub` the admin level by their own act, whatever they had.
    async fn own_admin_row(
        &self,
        sub: &str,
        email: &str,
        reason: &str,
        now: u64,
    ) -> Result<HistoryEntry, AccessError> {
        subject(sub)?;
        let before = self.store.appointment(sub).await?;
        let change = match before {
            Some(_) => Change::ChangeLevel {
                sub: sub.to_owned(),
                relation: ADMIN.to_owned(),
            },
            None => Change::Appoint(Appointment {
                sub: sub.to_owned(),
                relation: ADMIN.to_owned(),
                email: email.to_owned(),
                appointed_by: sub.to_owned(),
                appointed_at: now,
            }),
        };
        let level_before = before.as_ref().map(|row| row.relation.as_str());
        self.record(change, sub, sub, level_before, Some(ADMIN), reason, now)
            .await
    }

    async fn has_admin(&self) -> Result<bool, AccessError> {
        let rows = self.store.appointments().await?;
        Ok(rows.iter().any(|row| row.relation == ADMIN))
    }

    /// Refuses to take `admin` from `row` when nobody else in the app has
    /// it. A second change made at the same moment can't get past this: both
    /// would write the same history id, and only one lands.
    pub(super) async fn keeps_an_admin(&self, row: &Appointment) -> Result<(), AccessError> {
        if !self.admins_in_app() || row.relation != ADMIN {
            return Ok(());
        }
        let rows = self.store.appointments().await?;
        if rows.iter().any(|r| r.relation == ADMIN && r.sub != row.sub) {
            return Ok(());
        }
        Err(AccessError::LastAdmin)
    }

    /// `sub`'s own request with `email`, still waiting.
    pub(super) async fn waiting_request(
        &self,
        sub: &str,
        email: &str,
        now: u64,
    ) -> Result<(), AccessError> {
        let cutoff = now.saturating_sub(STALE_REQUEST_SECS);
        let requests = self.store.requests().await?;
        if requests
            .iter()
            .any(|r| r.sub == sub && r.email == email && r.requested_at >= cutoff)
        {
            return Ok(());
        }
        Err(AccessError::NoRequest)
    }
}

impl HistoryEntry {
    /// Whether this row made someone an admin or took it away.
    #[must_use]
    pub fn changes_an_admin(&self) -> bool {
        let is_admin = |level: &Option<String>| level.as_deref() == Some(ADMIN);
        is_admin(&self.level_before) != is_admin(&self.level_after)
    }
}
