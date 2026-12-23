//! The Feedback and Support inbox of a product's management app
//! ([plan](../../../standards/docs/plans/2026-11-user-feedback.md#how-it-is-built),
//! phase 5): staff list the feedback people sent and their support
//! requests by state, open a request, answer it and close it. The answer
//! shows on the person's private link (FDBK-010).
//!
//! - [`wire`]: the paths and the JSON both halves exchange, and the
//!   sentences staff read.
//! - `server` (feature `server`): what each staff request means and the
//!   `product_db` queries and writes it makes, with no Workers types.
//! - `handle_staff` (feature `worker`, wasm32): the routes in the
//!   product's Worker, behind the product's own staff sign-in.
//! - `ui` (feature `ui`): [`FeedbackInbox`](ui::FeedbackInbox) and
//!   [`SupportInbox`](ui::SupportInbox) for the app's Dioxus 0.7 build,
//!   each with a view that does no I/O.
//! - Agent access (feedback decision 0001): `handle_agent_admin` and
//!   [`AgentAccess`](ui::AgentAccess), where the product's admin approves,
//!   denies or revokes an agent's hour of read-only access.
//!
//! Who counts as staff is the product's own decision: its Worker verifies
//! the access token and checks its own permission (the admin, or a level
//! it gives support, `auth_sdk` decisions 0002 and 0006), then passes the
//! answer in. Nobody else gets past a 403, which is sent before the body
//! is read.

pub mod wire;

#[cfg(feature = "server")]
pub mod server;

#[cfg(all(feature = "worker", target_arch = "wasm32"))]
mod glue;

#[cfg(all(feature = "worker", target_arch = "wasm32"))]
pub use glue::{handle_agent_admin, handle_staff};

#[cfg(feature = "ui")]
pub mod ui;
