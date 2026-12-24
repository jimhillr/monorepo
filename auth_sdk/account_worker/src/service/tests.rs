//! The whole flow on `SQLite`, the engine D1 runs, with two products and
//! an Auth0 that can each be down.
#![allow(clippy::unwrap_used)]
#![allow(clippy::unused_async_trait_impl)] // Everything here answers at once.

mod journey;
mod stuck;
mod world;

use product_db::migration;

use super::{ACCOUNTS, ANSWERS};

#[test]
fn the_committed_migration_is_what_the_tables_need() {
    let committed = include_str!("../../migrations/0001_accounts.sql");
    let needed = migration(&[&ACCOUNTS, &ANSWERS]).unwrap();
    assert_eq!(committed.trim(), needed.trim(), "it should be:\n{needed}");
}
