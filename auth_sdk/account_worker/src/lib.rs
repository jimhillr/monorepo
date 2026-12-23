//! The account service
//! ([decision 0008](../../docs/decisions/0008-delete-my-account.md)):
//! deleting from any product closes the account in every product, and
//! only after each one has erased its rows is the Auth0 user deleted.
//!
//! [`service`] is the whole flow with no Workers code, so `cargo test`
//! runs it on `SQLite`. The Worker glue answers products over service
//! bindings and runs the hourly cron; it has no public address.

pub mod registry;
pub mod service;
pub mod vendor;

#[cfg(all(target_arch = "wasm32", not(feature = "stand-in")))]
mod glue;
#[cfg(all(target_arch = "wasm32", feature = "stand-in"))]
mod stand_in;
