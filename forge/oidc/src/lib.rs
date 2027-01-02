//! Checks the identity token (OIDC) a GitHub Actions or GitLab CI job gets
//! from its forge, so a job proves itself with no shared secret.
//!
//! [`token`] is the rules, in plain Rust. `verify` (wasm only) adds the
//! signature, with `WebCrypto` and the forge's published keys.

pub mod token;

#[cfg(target_arch = "wasm32")]
mod signature;

#[cfg(target_arch = "wasm32")]
pub use signature::verify;
pub use token::{Job, Jwt, Pin, check, parse, pin_for};
