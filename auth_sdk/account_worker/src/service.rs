//! The deletion flow, from one person's ask to the last erased row.
//!
//! An account has a row only while something is happening to it:
//!
//! ```mermaid
//! stateDiagram-v2
//!     [*] --> Deleted: delete
//!     [*] --> Blocked: erase now
//!     Deleted --> Kept: keep my account
//!     Kept --> [*]: every product opened it
//!     Deleted --> Blocked: erase now, or day 90
//!     Blocked --> Erasing: two hours on
//!     Erasing --> Erased: every product erased it, then Auth0
//!     Erased --> [*]: 400 days on
//! ```
//!
//! Every change is written before anything is done about it, and only if
//! the row hasn't changed since it was read. What is then left to do is
//! read off the row, so a crash or a product that is down only means the
//! hourly cron does it later ([`Service::sweep`]).

mod advance;
mod ask;
mod lookup;
mod record;
mod stuck;
#[cfg(test)]
mod tests;
mod turns;

pub use advance::Swept;
pub use ask::AskError;
pub use lookup::Looked;
pub use record::{ACCOUNTS, ANSWERS, Phase, Row};
pub use stuck::{STUCK_LIMIT, STUCK_MS};
pub use turns::{
    APART_MS, LONGEST_WAIT_MS, LOOKUPS, LOOKUPS_PER_DAY, LookupError, TOKENS_PER_DAY, TURNS,
};

use auth_sdk_account::wire::{Applied, Current};
use product_db::{Error, Select, Write};
use serde::de::DeserializeOwned;

use crate::vendor::Vendor;

/// How long after blocking somebody their rows are erased. Their last
/// access token lives an hour, so by then nothing can write a new row.
pub const DRAIN_MS: u64 = 2 * 60 * 60 * 1000;

/// How long until something that failed is tried again.
pub const RETRY_MS: u64 = 60 * 60 * 1000;

/// How long the record that an account was erased is kept: a hash and
/// dates, so a backup restored in that time can be cleaned again.
pub const RECORD_MS: u64 = 400 * 24 * 60 * 60 * 1000;

/// Accounts one cron run moves on, so one run stays short. The rest go next hour.
pub const SWEEP_LIMIT: u32 = 10;

/// The service's own database.
#[allow(async_fn_in_trait)] // Workers run on one thread.
pub trait Db {
    /// Every row `query` matches.
    ///
    /// # Errors
    ///
    /// A query that can't be built, or the database's error.
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error>;

    /// `writes` as one transaction.
    ///
    /// # Errors
    ///
    /// Past the day's budget (nothing is kept), or the database's error.
    async fn write(&self, writes: &[Write]) -> Result<(), Error>;
}

/// Every product that takes part.
#[allow(async_fn_in_trait)] // Workers run on one thread.
pub trait Products {
    /// Their names.
    fn names(&self) -> Vec<String>;

    /// Tells one that `sub`'s standing changed. It asks
    /// [`Service::standing`] what to do, does it, and answers the revision
    /// it applied.
    ///
    /// # Errors
    ///
    /// Why it couldn't, with no account ID in it.
    async fn changed(&self, name: &str, sub: &str) -> Result<Applied, String>;
}

/// One moment of the service.
pub struct Service<'a, D, V, P> {
    pub db: &'a D,
    pub vendor: &'a V,
    pub products: &'a P,
    /// Unix milliseconds.
    pub now: u64,
}

impl<D: Db, V: Vendor, P: Products> Service<'_, D, V, P> {
    /// How a product must treat `sub` now.
    ///
    /// # Errors
    ///
    /// The database's.
    pub async fn standing(&self, sub: &str) -> Result<Current, Error> {
        let row = self.row(sub).await?;
        Ok(Current {
            rev: row.as_ref().map_or(0, |r| r.rev),
            standing: record::standing(row.as_ref()),
        })
    }
}
