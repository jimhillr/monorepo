//! Moves an account as far along as it can go now.

use product_db::{Delete, Error, Insert, Op, Order, Select, Update, Value};
use serde::Deserialize;

use super::ask::int;
use super::record::{ACCOUNTS, ANSWERS, Phase, Row};
use super::{DRAIN_MS, Db, Products, RECORD_MS, RETRY_MS, SWEEP_LIMIT, Service};
use crate::vendor::Vendor;

/// What one cron run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Swept {
    /// Accounts looked at.
    pub looked_at: usize,
    /// What went wrong, to log: never an account ID.
    pub failures: Vec<String>,
}

impl<D: Db, V: Vendor, P: Products> Service<'_, D, V, P> {
    /// The hourly cron: moves on the accounts whose time has come.
    ///
    /// # Errors
    ///
    /// The database's, before any account was looked at.
    pub async fn sweep(&self) -> Result<Swept, Error> {
        let due = Select::all(&ACCOUNTS)
            .filter("next_at", Op::Le, int(self.now))
            .order_by("next_at", Order::Asc)
            .limit(SWEEP_LIMIT);
        let mut swept = Swept::default();
        for row in self.db.all::<Row>(&due).await? {
            swept.looked_at += 1;
            let phase = row.phase.name();
            match self.advance(row).await {
                Ok(Some(after)) if after.next_at == self.now + RETRY_MS => {
                    let late = after.phase.name();
                    swept.failures.push(format!("{late}: trying again"));
                }
                Ok(_) => {}
                Err(e) => swept.failures.push(format!("{phase}: {e}")),
            }
        }
        Ok(swept)
    }

    /// Moves `row` on until it has to wait, and answers the row as it is
    /// then: `None` once there is nothing left to keep.
    pub(super) async fn advance(&self, mut row: Row) -> Result<Option<Row>, Error> {
        loop {
            let hash = row.sub_hash.clone();
            let (phase, rev) = (row.phase, row.rev);
            let wait_until = match phase {
                Phase::Deleted if self.now >= row.erase_at => {
                    self.move_to(&row, Phase::Blocked).await?;
                    None
                }
                Phase::Deleted => Some(
                    self.tell_products(&row)
                        .await?
                        .or_retry(self.now, row.erase_at),
                ),
                Phase::Kept => match self.tell_products(&row).await? {
                    Told::All => return self.forget(&row).await.map(|()| None),
                    Told::Some => Some(self.now + RETRY_MS),
                },
                Phase::Blocked => self.block(&row).await?,
                Phase::Erasing => self.erase(&row).await?,
                Phase::Erased if self.now >= row.next_at => {
                    return self.forget(&row).await.map(|()| None);
                }
                Phase::Erased => return Ok(Some(row)),
            };
            if let Some(at) = wait_until {
                self.wait(&row, at).await?;
            }
            match self.row_by_hash(&hash).await? {
                None => return Ok(None),
                // Nothing moved, so there is nothing more to do now.
                Some(after) if (after.phase, after.rev) == (phase, rev) => {
                    return Ok(Some(after));
                }
                Some(after) => row = after,
            }
        }
    }

    /// Blocks the sign-in, closes every product, and once their last token
    /// has run out moves on to erasing. Answers when to look again.
    async fn block(&self, row: &Row) -> Result<Option<u64>, Error> {
        let Some(blocked_at) = row.blocked_at else {
            let sub = row.sub.as_deref().unwrap_or_default();
            let blocked = self.vendor.block(sub).await;
            // Products close even when Auth0 is down.
            let told = self.tell_products(row).await?;
            if blocked.is_err() {
                return Ok(Some(self.now + RETRY_MS));
            }
            let blocked = this_rev(row).set("blocked_at", int(self.now));
            self.db.write(&[blocked.into()]).await?;
            return Ok(Some(told.or_retry(self.now, self.now + DRAIN_MS)));
        };
        let drained = blocked_at + DRAIN_MS;
        if self.now < drained {
            let told = self.tell_products(row).await?;
            return Ok(Some(told.or_retry(self.now, drained)));
        }
        self.move_to(row, Phase::Erasing).await?;
        Ok(None)
    }

    /// Has every product erase its rows, then deletes the Auth0 user, then
    /// drops the account ID. Answers when to look again.
    async fn erase(&self, row: &Row) -> Result<Option<u64>, Error> {
        let sub = row.sub.as_deref().unwrap_or_default();
        if self.tell_products(row).await? != Told::All || self.vendor.delete(sub).await.is_err() {
            return Ok(Some(self.now + RETRY_MS));
        }
        let erased = self
            .update(row, Phase::Erased, self.now + RECORD_MS)
            .set("sub", Value::Null)
            .set("erased_at", int(self.now));
        self.db.write(&[erased.into(), no_answers(row)]).await?;
        Ok(None)
    }

    /// Tells every product that hasn't applied this revision, and records
    /// the ones that now have.
    async fn tell_products(&self, row: &Row) -> Result<Told, Error> {
        let Some(sub) = row.sub.as_deref() else {
            return Ok(Told::Some);
        };
        let mut told = Told::All;
        let mut writes = Vec::new();
        for name in self.behind(row).await? {
            match self.products.changed(&name, sub).await {
                Ok(applied) if applied.rev == row.rev => writes.push(
                    Insert::row(&ANSWERS)
                        .value("sub_hash", row.sub_hash.as_str())
                        .value("product", name)
                        .value("rev", int(row.rev))
                        .or_update(&["rev"])
                        .into(),
                ),
                _ => told = Told::Some,
            }
        }
        if !writes.is_empty() {
            self.db.write(&writes).await?;
        }
        Ok(told)
    }

    /// The products that haven't applied this revision.
    pub(super) async fn behind(&self, row: &Row) -> Result<Vec<String>, Error> {
        #[derive(Deserialize)]
        struct Answer {
            product: String,
        }
        let answered = Select::all(&ANSWERS)
            .columns(&["product"])
            .filter("sub_hash", Op::Eq, row.sub_hash.as_str())
            .filter("rev", Op::Eq, int(row.rev));
        let answered = self.db.all::<Answer>(&answered).await?;
        let mut names = self.products.names();
        names.retain(|name| !answered.iter().any(|a| a.product == *name));
        Ok(names)
    }

    async fn move_to(&self, row: &Row, phase: Phase) -> Result<(), Error> {
        self.db
            .write(&[self.update(row, phase, self.now).into()])
            .await
    }

    async fn wait(&self, row: &Row, until: u64) -> Result<(), Error> {
        let wait = this_rev(row).set("next_at", int(until));
        self.db.write(&[wait.into()]).await
    }

    async fn forget(&self, row: &Row) -> Result<(), Error> {
        let account = Delete::rows(&ACCOUNTS)
            .filter("sub_hash", Op::Eq, row.sub_hash.as_str())
            .filter("rev", Op::Eq, int(row.rev));
        self.db.write(&[account.into(), no_answers(row)]).await
    }
}

/// Whether every product has applied a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Told {
    All,
    Some,
}

impl Told {
    /// When to look again: at `at`, or sooner if a product is behind.
    fn or_retry(self, now: u64, at: u64) -> u64 {
        match self {
            Self::All => at,
            Self::Some => at.min(now + RETRY_MS),
        }
    }
}

/// An update of `row` that keeps its phase and revision.
fn this_rev(row: &Row) -> Update {
    Update::rows(&ACCOUNTS)
        .filter("sub_hash", Op::Eq, row.sub_hash.as_str())
        .filter("rev", Op::Eq, int(row.rev))
}

fn no_answers(row: &Row) -> product_db::Write {
    Delete::rows(&ANSWERS)
        .filter("sub_hash", Op::Eq, row.sub_hash.as_str())
        .into()
}
