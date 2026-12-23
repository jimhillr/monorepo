//! `forge/lfs`: our own Git LFS store (forge decision 0021).
//!
//! One Rust library that answers the Git LFS batch API (`basic` transfer)
//! over a small [`Store`] trait, so the same code serves every clone of
//! both forges from a Cloudflare Worker with an R2 binding ([`r2`], wasm
//! only), from any S3 store such as Backblaze B2 or Garage ([`s3`]), or
//! from memory in tests ([`MemoryStore`]).
//!
//! - Objects are keyed `ab/cd/<sha256>` ([`Oid::key`]).
//! - Every upload is checked by SHA-256 and length before the store keeps
//!   it ([`Store::put`]).
//! - Objects over 95 MB and uploads past the 8 GB quota are refused with a
//!   message that says what to do ([`Limits`], `lfs.toml`).
//! - `/locks` answers 404, so clients skip locking.

pub mod batch;
mod limits;
mod memory;
mod oid;
#[cfg(all(feature = "r2", target_arch = "wasm32"))]
pub mod r2;
pub mod s3;
mod serve;
pub mod store;
#[cfg(all(feature = "r2", target_arch = "wasm32"))]
pub mod worker_host;

#[cfg(test)]
mod tests;

pub use batch::Links;
pub use limits::{LFS_TOML, Limits};
pub use memory::MemoryStore;
pub use oid::{Oid, hex};
pub use serve::{LFS_JSON, Lfs, Reply, ReplyBody, Route, route};
pub use store::{PutError, Store, StoreError};
