//! jimhillr/gate, the merge gate (forge decision 0001, point 2).
//!
//! Phase 0 runs it only under `wrangler dev` against the sandbox project:
//! nothing is deployed and it holds no production secret. The rules live
//! in pure modules that `cargo test` checks natively; `glue` is the
//! Worker, built only for wasm.

pub mod budget;
pub mod gitlab;
pub mod policy;
pub mod reviewers;

#[cfg(target_arch = "wasm32")]
mod glue;
