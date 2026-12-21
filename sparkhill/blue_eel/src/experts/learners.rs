//! The Learners page (sparkhill decision 0005): the learners whose
//! grown-ups shared their practice with the signed-in expert, by code,
//! never by name. Each shows how they did on every letter and word since
//! they shared, and on request the newest drawings of each. A learner
//! appears only after an adult on their device types this expert's email
//! in Blue Eel's settings; removing the expert there takes them off at
//! once.

pub(crate) mod client;
pub mod drawing;
pub mod held;
mod view;
pub mod wire;

pub use view::LearnersView;

#[cfg(test)]
mod tests;
