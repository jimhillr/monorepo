//! The Tracings page (plan section 4, item 3): an expert uploads tracing
//! files they saved in Blue Eel's `compare` mode, labeled right or wrong,
//! and sees every uploaded tracing with its letters, label, lettering
//! version. They stay in Blue Eel's database, never copied to the repo
//! (Jim, 2026-12-15). Only adults' own tracings, with no names: the page
//! says so, and the Worker refuses any file with more than the format.

mod view;
pub mod wire;

pub use view::TracingsView;

#[cfg(test)]
mod tests;
