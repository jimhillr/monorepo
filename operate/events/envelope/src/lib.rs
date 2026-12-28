//! What the event hub and everyone who talks to it share
//! ([operate decision 0004](../../../docs/decisions/0004-event-hub.md)).
//!
//! - [`event`]: the envelope, with the `CloudEvents` field names, and one
//!   Rust type for each event type. No field can hold text a person typed.
//! - [`field`]: the small checked types those are made of.
//! - [`paths`]: the files a landing changed, short enough for an event.
//! - [`webhook`]: signing and checking a delivery by the Standard Webhooks
//!   rules.
//! - [`subscription`]: what a `<project>/subscriptions/<name>.toml` says.
//!
//! Pure Rust with no Workers dependency, so a sender, the hub, a
//! subscriber and `chores` all build it.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod event;
pub mod field;
pub mod paths;
pub mod subscription;
pub mod time;
pub mod webhook;

pub use event::{Data, Event, EventType, Source};
pub use field::{Branch, CommitId, EventId, Link};
pub use paths::Paths;
pub use subscription::{Batch, Deliver, Subscription};
pub use time::Time;
