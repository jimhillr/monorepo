//! `auth_sdk_access_ui`: the People and access page every management app
//! mounts, and the Worker half that answers it
//! ([`auth_sdk` decision 0002](../../docs/decisions/0002-one-admin-appoints-access-levels.md)
//! items 4 and 5, phase 2 of its migration).
//!
//! - [`wire`] (always): the JSON both halves exchange, and every sentence a
//!   person reads.
//! - `server` (feature `server`): the `/api/access` handler for a
//!   management Worker, on `auth_sdk_authz`'s appointments logic.
//! - `ui` (feature `ui`): the Dioxus page and the "no access" page.

#[cfg(feature = "server")]
pub mod server;
#[cfg(feature = "ui")]
pub mod ui;
pub mod wire;
