//! Test personas ([decision 0007](../../../docs/decisions/0007-per-user-flags-and-personas.md)
//! item 8), behind the `test-identities` feature: a stand-in Auth0 tenant
//! that signs tokens for synthetic accounts, so an app's end-to-end tests
//! run it as each persona under `wrangler dev` with local D1.
//!
//! - [`TestTenant`] makes an RS256 key with `openssl`, serves its JWKS on
//!   `127.0.0.1` and signs tokens. A Worker under test is pointed at it
//!   with `AUTH0_ISSUER` set to [`TestTenant::issuer`], so it runs the same
//!   [`crate::check`] it runs in production, against a tenant no deployed
//!   Worker trusts.
//!   An app that signs in through a browser finds a whole sign-in there
//!   too ([`TestTenant::signs_in`]).
//! - [`Account`] is a synthetic account: its `sub` starts `test|`, its
//!   email is at `test.invalid`, and its token carries
//!   [`SYNTHETIC_CLAIM`].
//! - [`as_persona`] signs a persona account in, has a synthetic admin
//!   give it the `tester` level, turns the persona on through the app's
//!   own routes and reads `GET /v1/flags` back, so the test then runs as
//!   it with [`PersonaSession::headers`].
//!
//! The `test-tenant` binary wraps the same code for Playwright
//! (`auth_sdk/token_check/playwright/persona.ts`).
//!
//! Never in a release: the build fails if the feature is on for wasm32
//! (every Worker and browser bundle) or in an optimized build (every
//! release, `worker-build --release`, `dx bundle --release` and native
//! apps alike), so only debug test builds on the host can hold it. Every
//! key ID it signs with is [`MARKER`], so a token from it is plain to see.

#[cfg(target_arch = "wasm32")]
compile_error!(
    "auth_sdk_token_check's `test-identities` feature is for tests on the host only; \
     never enable it in a Worker or a browser build (auth_sdk decision 0007 item 8)"
);

#[cfg(not(debug_assertions))]
compile_error!(
    "auth_sdk_token_check's `test-identities` feature never goes in a release build; \
     enable it only under [dev-dependencies] (auth_sdk decision 0007 item 8)"
);

mod account;
mod error;
mod http;
mod key;
mod persona;
mod sign_in;
mod tenant;
#[cfg(test)]
mod tests;

pub use account::{Account, EMAIL_DOMAIN, SUB_PREFIX, SYNTHETIC_CLAIM};
pub use error::Error;
pub use http::{Response, request};
pub use key::SigningKey;
pub use persona::{
    ACCESS_PATH, App, PERSONAS_PATH, PersonaSession, REQUEST_PATH, SYNTHETIC_HEADER, TESTER,
    as_persona,
};
pub use tenant::TestTenant;

/// The key ID the test signer signs with, so its tokens are plain to see
/// in a log or a Worker's refusal.
pub const MARKER: &str = "jimhillr-test-identities-signer";
