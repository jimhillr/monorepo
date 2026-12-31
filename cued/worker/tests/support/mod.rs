//! Cued under `wrangler dev`, with nothing but this machine behind it.

#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "builds the Worker and runs wrangler dev in its own folder"
)]
pub mod local;
#[expect(
    clippy::disallowed_types,
    reason = "serves the stand-in sources on 127.0.0.1"
)]
mod serve;
mod sources;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
