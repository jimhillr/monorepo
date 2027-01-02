//! The deploy service under `wrangler dev`, and what stands in for
//! Cloudflare's API and GitHub's identity tokens.

pub mod cloud;
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "signs the test's own tokens with openssl on this machine"
)]
pub mod github;
#[expect(
    clippy::disallowed_types,
    reason = "talks to the Worker under test and serves its stand-in, on 127.0.0.1"
)]
pub mod http;
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "builds the Worker and runs wrangler dev in the test's temporary folder"
)]
pub mod worker;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
