//! Bogan's listing and seller schema, the rules that keep a listing's chain
//! honest, and its transparency summary.
//!
//! The rules and the schema come from the
//! [product brief](../../docs/plans/2026-11-product-brief.md) and the
//! requirements in `bogan/docs/requirements.md` (BOGN-001 to BOGN-007,
//! BOGN-011). Each rule's tests are named for its requirement, so they are
//! its `cargo` evals. The catalog under `bogan/listings/` is checked by
//! `tests/listings.rs`, so `mise run ci` fails on a listing that breaks one.
//!
//! The crate does no I/O except [`catalog::load`].

pub mod catalog;
pub mod rules;
pub mod schema;
pub mod summary;

#[cfg(test)]
mod testing;

pub use catalog::{Catalog, Finding, FindingKind, load};
pub use rules::{Problem, check_listing, check_seller};
pub use schema::{Evidence, Hop, Listing, Seller, Stage, parse_listing, parse_seller};
pub use summary::Summary;
