//! The Tracings page (plan section 4, item 3): an expert uploads tracing
//! files they saved in Blue Eel's `compare` mode, labelled right or wrong,
//! and sees every uploaded tracing with its letters, label, lettering
//! version and whether the daily sync has copied it to the repo for the
//! tracing scorecard. Only adults' own tracings, with no names: the page
//! says so, and the Worker refuses any file with more than the format.

mod view;
pub mod wire;

pub use view::TracingsView;

#[cfg(test)]
mod tests;
