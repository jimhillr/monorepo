//! The shared model for user feedback, support and review comments
//! ([plan](../../../standards/docs/plans/2026-11-user-feedback.md),
//! [decision 0020](../../../standards/docs/decisions/0020-user-feedback-and-support.md)).
//!
//! Pure logic with no I/O, so it builds the same for a product's Worker,
//! a browser widget, pane and the `evals` engine:
//!
//! - [`scrub`]: emails and phone numbers out of free text (from telemetry).
//! - [`UserFeedback`] (with [`About`], what the page showed), [`Vote`],
//!   [`SupportRequest`], [`SupportReply`] and
//!   [`SupportThread`]:
//!   what a person sends from a product, checked so that only what they
//!   typed or picked is kept (FDBK-003).
//! - [`AccessAsk`], [`AccessPoll`] and [`AccessState`]: an agent asking
//!   the product's admin for an hour of read-only access.
//! - [`agent_view`]: what that agent may see, and nothing else: the
//!   privacy boundary of the agent read API (FDBK-012).
//! - [`review`]: the staff review toolbar's comments and the
//!   `feedback.jsonl` line format shared with pane's ratings.
//! - [`anchor`]: where a review pin lands on a later build.

mod agent;
pub mod agent_view;
pub mod anchor;
mod check;
mod error;
pub mod review;
pub mod scrub;
mod support;
mod user;

pub use agent::{
    ACCESS_KEPT_MS, AccessAsk, AccessPoll, AccessStarted, AccessState, CODE_TTL_MS, GRANT_TTL_MS,
    MAX_ACCESS_BODY, MAX_REASON, POLL_SECONDS, access_code, is_access_code,
};
pub use error::Error;
pub use scrub::clean;
pub use support::{
    CLOSE_AFTER_MS, Created, DELETE_AFTER_MS, From, KEY_LEN, LinkBody, MAX_QUESTION,
    MAX_SUPPORT_BODY, State, SupportReply, SupportRequest, SupportThread, is_key, ms_from_utc,
    utc_from_ms,
};
pub use user::{About, MAX_FEEDBACK_BODY, MAX_NOTE, MAX_VOTE_NOTE, UserFeedback, Vote};
