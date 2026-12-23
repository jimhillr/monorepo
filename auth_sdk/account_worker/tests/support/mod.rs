//! Two Workers under `wrangler dev` that call each other over service
//! bindings, and a stand-in for Auth0's Management API.

#[expect(
    clippy::disallowed_types,
    reason = "serves the stand-in on 127.0.0.1 to the Worker under test"
)]
pub mod management;
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "builds the Workers and runs wrangler dev in the test's temporary folder"
)]
pub mod workers;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
