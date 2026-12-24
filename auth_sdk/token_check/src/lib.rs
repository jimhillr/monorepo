//! The Auth0 access-token check every management app Worker shares
//! (decision 0018: one management app per project). A Worker names its
//! tenant, API and permission in a [`Policy`], and [`check`] answers with
//! the [`User`] the token belongs to or the [`Rejection`] to send back.
//!
//! The rules are in [`token`], plain Rust that `cargo test` checks
//! natively, and [`keys`] says when the tenant is asked for its keys.
//! [`webcrypto`] (wasm only) fetches the tenant's keys and checks
//! the RS256 signature with the Workers runtime's WebCrypto, so no RSA
//! crate comes in. Moved out of `cookbook/manage_worker` so Blue Eel's
//! management app reuses one copy (sparkhill's management app plan,
//! section 1).

pub mod keys;
pub mod sign_in;
pub mod token;

#[cfg(feature = "test-identities")]
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "test-only stand-in tenant (never in a release build): makes a key with openssl in a temp folder and serves its JWKS on 127.0.0.1"
)]
pub mod test_identities;

#[cfg(target_arch = "wasm32")]
pub mod webcrypto;

pub use sign_in::{RECENT_SECONDS, RecentSignIn};
pub use token::{EMAIL_CLAIM, LEEWAY_SECONDS, Policy, Rejection, User};

#[cfg(target_arch = "wasm32")]
pub use webcrypto::{check, check_sign_in};
