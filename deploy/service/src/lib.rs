//! `deploy/service`: puts one version at a time live on each target, in the
//! order commits landed
//! ([deploy decision 0001](../../docs/decisions/0001-deploy-domain.md)).
//!
//! - [`target`]: one target's lease, order and pin.
//! - [`run`]: one deploy, step by step, and how it is undone.
//! - [`landed`]: the event hub's signed word that commits landed.
//! - [`targets`]: which files each target is built from.
//! - [`bundle`]: which built bundle Push Main may hand over.
//! - [`name`]: the small checked types.
//! - [`status`]: the status paths.
//!
//! The workers-rs glue (`glue`, `object`, `cloud`, `keep`) only builds for wasm.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod bundle;
pub mod landed;
pub mod name;
pub mod run;
pub mod status;
pub mod target;
pub mod targets;

#[cfg(target_arch = "wasm32")]
mod cloud;
#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod keep;
#[cfg(target_arch = "wasm32")]
mod object;

#[cfg(test)]
mod tests;
