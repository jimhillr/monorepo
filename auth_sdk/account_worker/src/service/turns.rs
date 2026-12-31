//! Whose turn it is to ask Auth0 about somebody. The Free plan answers
//! about two calls a second and sells no more than 1,000 tokens a month,
//! both for the whole tenant, so lookups take turns a second apart, each
//! product has a daily limit, and so do the tokens bought for them.
//!
//! What is kept is counts and times, never who was looked up.

use product_db::budget::day;
use product_db::{Column, Delete, Error, Insert, Kind, Op, Order, Select, Table, Write};
use serde::Deserialize;

use super::ask::int;
use super::{Db, Products, Service};
use crate::vendor::Vendor;

/// Lookups one product may make in a UTC day.
pub const LOOKUPS_PER_DAY: u64 = 200;

/// Tokens all lookups together may buy in a UTC day. At most 620 a month,
/// which leaves the rest of the 1,000 for deletions and Infra's own runs.
pub const TOKENS_PER_DAY: u64 = 20;

/// Between two lookups, whichever products they are for.
pub const APART_MS: u64 = 1000;

/// The longest a lookup waits for its turn. The product asks again later.
pub const LONGEST_WAIT_MS: u64 = 5 * APART_MS;

/// How long an old turn is kept, so a slow Worker can't take it again.
const KEEP_TURNS_MS: u64 = 60 * 1000;

/// How often a lookup tries for a turn that others keep taking.
const TRIES: u32 = 5;

/// The `product` that tokens are counted under; no product can have it.
const TOKEN: &str = "(token)";

/// Lookups made today, by product and reason.
pub static LOOKUPS: Table = Table {
    name: "lookups",
    columns: &[
        // The UTC day number.
        Column::new("day", Kind::Integer),
        Column::new("product", Kind::Text),
        Column::new("reason", Kind::Text),
        Column::new("n", Kind::Integer),
    ],
    key: &["day", "product", "reason"],
    indexes: &[],
};

/// The latest turns. The key lets only one lookup have each.
pub static TURNS: Table = Table {
    name: "turns",
    columns: &[
        Column::new("n", Kind::Integer),
        // When it may call Auth0 (unix ms).
        Column::new("at", Kind::Integer),
    ],
    key: &["n"],
    indexes: &[],
};

/// Why a lookup has no answer yet. None of them says anything about the
/// person.
#[derive(Debug, PartialEq, Eq)]
pub enum LookupError {
    /// A daily limit is reached: ask again tomorrow (UTC).
    Full,
    /// Too many are waiting: ask again in a minute.
    Busy,
    /// Auth0 didn't answer, or refused.
    Vendor(String),
    /// The database's error.
    Database(Error),
}

impl From<Error> for LookupError {
    fn from(e: Error) -> Self {
        Self::Database(e)
    }
}

#[derive(Deserialize)]
struct Turn {
    n: u64,
    at: u64,
}

#[derive(Deserialize)]
struct Count {
    product: String,
    reason: String,
    n: u64,
}

impl<D: Db, V: Vendor, P: Products> Service<'_, D, V, P> {
    /// Takes the next turn and waits for it. Answers how many lookups
    /// `product` has now made today for `reason`.
    pub(super) async fn turn(&self, product: &str, reason: &str) -> Result<u64, LookupError> {
        let today = int(day(self.now));
        for _ in 0..TRIES {
            // The turn is read before the counts, so a lookup that lands in
            // between takes this turn and the counts are read again.
            let last = Select::all(&TURNS).order_by("n", Order::Desc).limit(1);
            let last = self.db.all::<Turn>(&last).await?.into_iter().next();
            let (n, at) = last.map_or((1, self.now), |t| (t.n + 1, self.now.max(t.at + APART_MS)));
            if at - self.now > LONGEST_WAIT_MS {
                return Err(LookupError::Busy);
            }

            let counts = Select::all(&LOOKUPS).filter("day", Op::Eq, today.clone());
            let counts = self.db.all::<Count>(&counts).await?;
            let made = |product: &str| -> u64 {
                let its = counts.iter().filter(|c| c.product == product);
                its.map(|c| c.n).sum()
            };
            let buys = !self.vendor.has_token();
            if made(product) >= LOOKUPS_PER_DAY || (buys && made(TOKEN) >= TOKENS_PER_DAY) {
                return Err(LookupError::Full);
            }

            let count = |product: &str, reason: &str| -> Write {
                Insert::row(&LOOKUPS)
                    .value("day", today.clone())
                    .value("product", product)
                    .value("reason", reason)
                    .value("n", int(1))
                    .or_add(&["n"])
                    .into()
            };
            let mut writes: Vec<Write> = vec![
                Insert::row(&TURNS)
                    .value("n", int(n))
                    .value("at", int(at))
                    .into(),
                count(product, reason),
                Delete::rows(&TURNS)
                    .filter("at", Op::Lt, int(self.now.saturating_sub(KEEP_TURNS_MS)))
                    .into(),
                Delete::rows(&LOOKUPS)
                    .filter("day", Op::Lt, today.clone())
                    .into(),
            ];
            if buys {
                writes.push(count(TOKEN, TOKEN));
            }
            match self.db.write(&writes).await {
                Ok(()) => {
                    self.vendor.wait(at - self.now).await;
                    let before = counts
                        .iter()
                        .find(|c| c.product == product && c.reason == reason);
                    return Ok(before.map_or(0, |c| c.n) + 1);
                }
                Err(Error::Database { message }) if message.contains("UNIQUE") => {}
                Err(e) => return Err(e.into()),
            }
        }
        Err(LookupError::Busy)
    }
}
