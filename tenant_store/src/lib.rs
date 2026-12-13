//! Tenant-scoped tables in the shared `jimhillr-products` D1 database
//! ([decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md)).
//!
//! D1 has no row-level security, so this library is the isolation boundary
//! between products (FDBK-011):
//!
//! - A product declares its [`Table`]s; every table gets `tenant` as its
//!   first column and the first column of its key and of every index.
//! - Products build queries with [`Select`], [`Insert`], [`Update`] and
//!   [`Delete`], never raw SQL. A [`Scope`] turns them into [`Statement`]s
//!   that bind the tenant as `?1`, and [`check_scoped`] refuses any
//!   statement without that condition (the store runs it before every
//!   query, and the tests run it over every shape the builders make).
//! - Writes go in one batch behind a [`budget`] row whose `CHECK` refuses
//!   the batch past the tenant's daily budget of rows written, so one
//!   product can't spend another's share of D1's free 100,000 a day.
//! - [`export`] picks one tenant's tables and rows out of a dump, for
//!   `chores tenant-export`, so a product can move to its own database.
//!
//! In a Worker, the `d1` feature adds `TenantStore::open(env)`, which takes
//! the tenant from the Worker's `TENANT` variable (set at deploy time,
//! never from a request) and the database from its `DB` binding.

mod batch;
pub mod budget;
mod error;
pub mod export;
mod query;
mod schema;
mod scope;
mod tenant;
mod value;

#[cfg(all(feature = "d1", target_arch = "wasm32"))]
mod d1;

pub use batch::{Write, WriteBatch};
pub use error::Error;
pub use query::{Delete, Insert, Op, Order, Select, Update};
pub use schema::{Column, Index, Kind, Table, migration};
pub use scope::{Scope, Statement, check_scoped};
pub use tenant::Tenant;
pub use value::Value;

#[cfg(all(feature = "d1", target_arch = "wasm32"))]
pub use d1::TenantStore;

#[cfg(test)]
mod tests;
