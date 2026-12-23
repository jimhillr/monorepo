//! What a person asks for, and how the row changes.

use auth_sdk_account::wire::{AccountState, Action, UNDO_DAYS};
use product_db::deletion::owner_hash;
use product_db::{Error, Insert, Op, Select, Update, Value};

use super::record::{ACCOUNTS, Phase, Row, state};
use super::{Db, Products, Service};
use crate::vendor::Vendor;

const DAY_MS: u64 = 86_400_000;

/// Why an ask was turned down.
#[derive(Debug, PartialEq, Eq)]
pub enum AskError {
    /// They asked to keep an account that is already being erased.
    TooLate,
    /// The database's error; nothing changed.
    Database(Error),
}

impl From<Error> for AskError {
    fn from(e: Error) -> Self {
        Self::Database(e)
    }
}

impl<D: Db, V: Vendor, P: Products> Service<'_, D, V, P> {
    /// What `sub` sees of their account.
    ///
    /// # Errors
    ///
    /// The database's.
    pub async fn state(&self, sub: &str) -> Result<AccountState, Error> {
        Ok(state(self.row(sub).await?.as_ref()))
    }

    /// Does what `sub` asks, as far as it can be done now: closes or opens
    /// the account in every product that answers, and blocks the sign-in
    /// when there is no undo. The cron finishes the rest. Asking twice is
    /// the same as asking once.
    ///
    /// # Errors
    ///
    /// [`AskError`], when nothing was changed.
    pub async fn ask(&self, sub: &str, action: Action) -> Result<AccountState, AskError> {
        let row = self.row(sub).await?;
        let live = row.as_ref().filter(|r| r.phase != Phase::Erased);
        let next = match (action, live.map(|r| r.phase)) {
            (Action::Keep, Some(Phase::Blocked | Phase::Erasing)) => {
                return Err(AskError::TooLate);
            }
            (Action::Keep, Some(Phase::Deleted)) => Some(Phase::Kept),
            (Action::Delete, None | Some(Phase::Kept)) => Some(Phase::Deleted),
            (Action::EraseNow, None | Some(Phase::Kept | Phase::Deleted)) => Some(Phase::Blocked),
            _ => None,
        };
        if let Some(next) = next {
            match &row {
                Some(row) => self.change(row, sub, next).await?,
                None => self.begin(sub, next).await?,
            }
        }
        let Some(row) = self.row(sub).await? else {
            return Ok(AccountState::Open);
        };
        // Another ask, or the cron, got there first.
        if action == Action::Keep && matches!(row.phase, Phase::Blocked | Phase::Erasing) {
            return Err(AskError::TooLate);
        }
        // The ask is recorded, so a failure from here on is the cron's.
        let after = self.advance(row.clone()).await.unwrap_or(Some(row));
        Ok(state(after.as_ref()))
    }

    /// `sub`'s row, if anything is happening to their account.
    pub(super) async fn row(&self, sub: &str) -> Result<Option<Row>, Error> {
        self.row_by_hash(&owner_hash(sub)).await
    }

    pub(super) async fn row_by_hash(&self, hash: &str) -> Result<Option<Row>, Error> {
        let query = Select::all(&ACCOUNTS)
            .filter("sub_hash", Op::Eq, hash)
            .limit(1);
        Ok(self.db.all::<Row>(&query).await?.into_iter().next())
    }

    /// The first row. A second ask at the same moment fails on the key.
    async fn begin(&self, sub: &str, phase: Phase) -> Result<(), Error> {
        let insert = Insert::row(&ACCOUNTS)
            .value("sub_hash", owner_hash(sub))
            .value("sub", sub)
            .value("phase", phase.name())
            .value("rev", int(self.now))
            .value("requested_at", int(self.now))
            .value("erase_at", int(self.erase_at(phase)))
            .value("next_at", int(self.now));
        self.db.write(&[insert.into()]).await
    }

    /// Moves `row` to `phase`, unless it changed since it was read.
    async fn change(&self, row: &Row, sub: &str, phase: Phase) -> Result<(), Error> {
        let mut update = self
            .update(row, phase, self.now)
            .set("sub", sub)
            .set("erase_at", int(self.erase_at(phase)))
            .set("blocked_at", Value::Null)
            .set("erased_at", Value::Null);
        if row.phase != Phase::Deleted {
            update = update.set("requested_at", int(self.now));
        }
        self.db.write(&[update.into()]).await
    }

    /// An update of `row` to `phase` with the next revision, to look at
    /// again at `next_at`. Revisions are times, so they keep growing even
    /// after a row is removed.
    pub(super) fn update(&self, row: &Row, phase: Phase, next_at: u64) -> Update {
        Update::rows(&ACCOUNTS)
            .set("phase", phase.name())
            .set("rev", int(self.now.max(row.rev + 1)))
            .set("next_at", int(next_at))
            .filter("sub_hash", Op::Eq, row.sub_hash.as_str())
            .filter("rev", Op::Eq, int(row.rev))
    }

    fn erase_at(&self, phase: Phase) -> u64 {
        match phase {
            Phase::Blocked => self.now,
            _ => self.now + UNDO_DAYS * DAY_MS,
        }
    }
}

pub(super) fn int(n: u64) -> Value {
    Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
}
