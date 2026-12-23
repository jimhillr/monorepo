//! `forge/lfs_worker`: forge's Git LFS store as a Cloudflare Worker (forge
//! decision 0021 points 2 to 6), on `forge-lfs.jimhillr.com` with an R2
//! bucket bound as `LFS`, so the Worker holds no storage key.
//!
//! The batch API itself is [`forge_lfs`]. This crate adds who may use it
//! ([`doors`]: Jim through Cloudflare Access, CI jobs with their OIDC
//! token, read only), the status paths ([`status`]) and, on wasm, the
//! fetch handler and the gate's `has_object` RPC method.

pub mod doors;
pub mod oidc;
pub mod status;

#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod oidc_glue;
#[cfg(target_arch = "wasm32")]
mod rpc;
