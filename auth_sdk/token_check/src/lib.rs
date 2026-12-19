//! The Auth0 access-token check every management app Worker shares
//! (decision 0018: one management app per project). A Worker names its
//! tenant, API and permission in a [`Policy`], and [`check`] answers with
//! the [`User`] the token belongs to or the [`Rejection`] to send back.
//!
//! The rules are in [`token`], plain Rust that `cargo test` checks
//! natively. [`webcrypto`] (wasm only) fetches the tenant's keys and checks
//! the RS256 signature with the Workers runtime's WebCrypto, so no RSA
//! crate comes in. Moved out of `cookbook/manage_worker` so Blue Eel's
//! management app reuses one copy (sparkhill's management app plan,
//! section 1).

pub mod token;

#[cfg(feature = "test-identities")]
pub mod test_identities;

#[cfg(target_arch = "wasm32")]
pub mod webcrypto;

pub use token::{EMAIL_CLAIM, LEEWAY_SECONDS, Policy, Rejection, User};

#[cfg(target_arch = "wasm32")]
pub use webcrypto::check;
