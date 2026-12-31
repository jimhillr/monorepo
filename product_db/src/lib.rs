//! A product's own D1 database
//! ([decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md),
//! as Jim amended it on 2026-12-13: one database per product, no product
//! ever shares a table).
//!
//! Each product's Worker binds only its own database, so the binding is
//! the isolation between products. This library keeps what runs in that
//! database safe and inside the free plan:
//!
//! - A product declares its [`Table`]s and commits the [`migration`] that
//!   makes them.
//! - Queries are built with [`Select`], [`Insert`], [`Update`] and
//!   [`Delete`], never raw SQL: names are checked against the table and
//!   every value is a bound parameter. [`check_statement`] refuses anything
//!   but one plain statement on one table, before every query.
//! - A [`Scope`] pins every statement on some tables to one value of a
//!   column they carry, such as the `sample` row rule for personas.
//! - Writes go in one batch behind a [`budget`] row whose `CHECK` refuses
//!   the batch past the product's daily budget of rows written, so one
//!   product can't spend the account's shared 100,000 rows a day.
//! - A table with an owner column gets soft delete, undo and a daily
//!   sweep ([`deletion`], risk decision 0004).
//! - An email or phone number is kept only on an open request or
//!   invitation, and erased when it closes ([`requests`], standards
//!   decision 0056).
//!
//! In a Worker, the `d1` feature adds `ProductDb::open(env)`, which uses
//! the Worker's `DB` binding.

mod batch;
pub mod budget;
mod contact;
pub mod deletion;
mod error;
mod query;
pub mod requests;
mod schema;
mod scope;
mod statement;
mod value;

#[cfg(all(feature = "d1", target_arch = "wasm32"))]
mod d1;

pub use batch::{Write, WriteBatch};
pub use error::Error;
pub use query::{Delete, Insert, MAX_ANY_OF, Op, Order, Select, Update};
pub use schema::{Column, DELETED_AT, Index, Kind, Table, add_soft_delete, migration};
pub use scope::Scope;
pub use statement::{Statement, check_statement};
pub use value::Value;

#[cfg(all(feature = "d1", target_arch = "wasm32"))]
pub use d1::ProductDb;

#[cfg(test)]
mod tests;
