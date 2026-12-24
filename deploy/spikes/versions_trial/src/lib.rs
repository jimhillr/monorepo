//! The trial of Cloudflare Worker versions (deploy decision 0004, phase 1).
//!
//! The Worker (`glue`, built only for wasm) says which version answered. The
//! `trial` program (`src/bin/trial.rs`) makes that Worker, moves traffic
//! between two versions of it, counts who answers and deletes it. What is
//! pure is here, so `cargo test` checks it.

#[cfg(target_arch = "wasm32")]
mod glue;
pub mod plan;
pub mod tally;
