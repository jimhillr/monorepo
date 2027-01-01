//! Cued's Worker ([MVP plan](../../docs/plans/2026-12-mvp.md)): serves the
//! app and its API, and is the only thing that decides what anyone may do.
//!
//! [`app`] is the whole API with no Workers code, so `cargo test` runs it
//! on `SQLite` against the title sources' recorded answers. The Worker glue
//! checks the sign-in and hands each request over.

pub mod app;
pub mod health;
pub mod help;
pub mod tables;

#[cfg(target_arch = "wasm32")]
mod glue;
