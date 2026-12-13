//! The Guardian page (sparkhill decision 0006, phase 1): where a parent or
//! legal guardian reads the learner notice, answers the neutral adult
//! question, adds the learners they look after (a nickname and a picture,
//! nothing else), and invites or joins as a second guardian. Nothing is
//! tied to a device: learners practice in a timed session a guardian
//! starts in Blue Eel itself (decision 0006 item 4).
//!
//! All of it is off. The page appears only when the Worker answers
//! `GET /api/guardian`, and it answers 503 while `GUARDIAN_SIGN_UP` is off,
//! so until the lawyer review (HUM-EQXE) opens sign-up nobody sees a
//! thing: the app looks exactly as it did.

mod code;
pub mod view;
pub mod wire;

pub use view::{GuardianView, use_guardian};

#[cfg(test)]
mod tests;
