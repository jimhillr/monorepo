//! `deploy/service`: puts one version at a time live on each target, in the
//! order commits landed
//! ([deploy decision 0001](../../docs/decisions/0001-deploy-domain.md)).
//!
//! - [`target`]: one target's lease, order and pin.
//! - [`run`]: one deploy, step by step, and how it is undone.
//! - [`merged`]: the gate's signed word that a commit landed.
//! - [`name`]: the small checked types.
//! - [`status`]: the status paths.
//!
//! The workers-rs glue (`glue`, `object`, `cloud`) only builds for wasm.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod merged;
pub mod name;
pub mod run;
pub mod status;
pub mod target;

#[cfg(target_arch = "wasm32")]
mod cloud;
#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod object;

#[cfg(test)]
mod tests;
