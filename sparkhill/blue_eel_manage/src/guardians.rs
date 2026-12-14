//! The Guardian page (sparkhill decision 0006, phase 1): where a parent or
//! legal guardian reads the learner notice, answers the neutral adult
//! question, adds the learners they look after (a nickname and a picture,
//! nothing else), and invites or joins as a second guardian. Nothing is
//! tied to a device: learners practice in a timed session a guardian
//! starts in Blue Eel itself (decision 0006 item 4).
//!
//! The page appears only when the Worker answers `GET /api/guardian`, which
//! it refuses with a 503 while `GUARDIAN_SIGN_UP` is off, so with it off
//! the app looks exactly as it did. It is on since Jim, 2026-12-14, with
//! the lawyer review (HUM-EQXE) pending, not blocking.

mod code;
pub mod view;
pub mod wire;

pub use view::{GuardianView, use_guardian};

#[cfg(test)]
mod tests;
