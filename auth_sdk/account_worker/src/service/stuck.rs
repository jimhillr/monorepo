//! Which accounts are stuck, for pane's health lights: how many and what
//! they wait on, never whose they are.

use std::collections::BTreeMap;

use auth_sdk_account::wire::{Stuck, WaitingOn};
use product_db::{Error, Op, Order, Select};

use super::ask::int;
use super::record::{ACCOUNTS, Phase, Row};
use super::{Db, Products, RETRY_MS, Service};
use crate::vendor::Vendor;

/// How long an account may wait before somebody has to look. Everything
/// but the 90 days takes a few hours at most.
pub const STUCK_MS: u64 = 24 * 60 * 60 * 1000;

/// Accounts one answer looks at, so it stays a few dozen small reads.
pub const STUCK_LIMIT: u32 = 40;

impl<D: Db, V: Vendor, P: Products> Service<'_, D, V, P> {
    /// The accounts that have waited longer than [`STUCK_MS`]. Read from
    /// the rows, not from what the cron did, so a cron that stopped shows
    /// up too.
    ///
    /// # Errors
    ///
    /// The database's.
    pub async fn stuck(&self) -> Result<Stuck, Error> {
        // A revision is the time of the last change, and what failed is
        // tried again within the hour, so this leaves out the accounts
        // that are only waiting for day 90.
        let waiting = Select::all(&ACCOUNTS)
            .filter("next_at", Op::Le, int(self.now + RETRY_MS))
            .filter("rev", Op::Le, int(self.now.saturating_sub(STUCK_MS)))
            .filter("phase", Op::Ne, Phase::Erased.name())
            .order_by("next_at", Order::Asc)
            .limit(STUCK_LIMIT);
        let rows = self.db.all::<Row>(&waiting).await?;
        let or_more = rows.len() >= STUCK_LIMIT as usize;
        let mut accounts = 0;
        let mut waiting_on = BTreeMap::<String, usize>::new();
        for row in &rows {
            let names = self.holding_up(row).await?;
            accounts += usize::from(!names.is_empty());
            for name in names {
                *waiting_on.entry(name).or_default() += 1;
            }
        }
        Ok(Stuck {
            accounts,
            or_more: or_more && accounts > 0,
            waiting_on: waiting_on
                .into_iter()
                .map(|(name, accounts)| WaitingOn { name, accounts })
                .collect(),
        })
    }

    /// What `row`, unchanged for a day and due within the hour, waits on:
    /// nothing when it is on time after all.
    async fn holding_up(&self, row: &Row) -> Result<Vec<String>, Error> {
        // Every product has closed it, and it only reaches its day 90.
        let day_90 = row.phase == Phase::Deleted && row.next_at >= row.erase_at;
        let mut names = if day_90 {
            Vec::new()
        } else {
            self.behind(row).await?
        };
        let auth0 = match row.phase {
            Phase::Blocked => row.blocked_at.is_none(),
            // Auth0 goes last, so it isn't asked while a product is behind.
            Phase::Erasing => names.is_empty(),
            Phase::Deleted | Phase::Kept | Phase::Erased => false,
        };
        if auth0 {
            names.push("auth0".into());
        }
        if names.is_empty() && row.next_at + STUCK_MS <= self.now {
            names.push("the hourly run".into());
        }
        Ok(names)
    }
}
