//! The Learners page: the learners guardians share with the signed-in
//! expert through grants they approve (sparkhill decision 0006 item 5,
//! rights phase 3), each by the nickname and picture the guardian gave
//! them, and the follow link the expert hands to a family. Opening one
//! shows the practice the grant kept since it went live: the progress
//! table and the newest drawings (`practice.rs`). Decision 0005's
//! device-keyed sharing, where an adult on a tablet typed the expert's
//! email, is retired.

pub(crate) mod client;
pub mod drawing;
pub mod held;
pub mod practice;
mod view;
pub mod wire;

pub use view::LearnersView;
