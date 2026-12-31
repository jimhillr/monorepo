//! The whole flow on `SQLite`, the engine D1 runs, with two products and
//! an Auth0 that can each be down.
#![allow(clippy::unwrap_used)]
#![allow(clippy::unused_async_trait_impl)] // Everything here answers at once.

mod journey;
mod lookup;
mod stuck;
mod world;

use product_db::{budget, migration};

use super::{ACCOUNTS, ANSWERS, LOOKUPS, TURNS};

#[test]
fn the_committed_migration_is_what_the_tables_need() {
    let committed = include_str!("../../migrations/0001_accounts.sql");
    let needed = migration(&[&ACCOUNTS, &ANSWERS]).unwrap();
    assert_eq!(committed.trim(), needed.trim(), "it should be:\n{needed}");
}

#[test]
fn the_second_migration_adds_what_lookups_need() {
    let committed = include_str!("../../migrations/0002_lookups.sql");
    let needed = migration(&[&LOOKUPS, &TURNS]).unwrap();
    // The first migration made the usage table.
    let needed = needed.replace(budget::MIGRATION, "");
    assert_eq!(committed.trim(), needed.trim(), "it should be:\n{needed}");
}
