//! The Tracings page (plan section 4, item 3): an expert uploads tracing
//! files they saved in Blue Eel's `compare` mode, labeled right or wrong,
//! and sees every uploaded tracing with its letters, label, lettering
//! version. They stay in Blue Eel's database, never copied to the repo
//! (Jim, 2026-12-15). Only adults' own tracings, with no names: the page
//! says so, and the Worker refuses any file with more than the format.
//! The [`scorecard`] counts how often each tracing check agrees with them.

mod scorecard;
mod view;
pub mod wire;

pub use view::TracingsView;

use crate::experts::feedback::version_label;

/// The lettering version, `v2 (ideal)`, with `aligned` when it was.
fn letters_words(version: &str, aligned: bool) -> String {
    let version = version_label(version);
    if aligned {
        format!("{version} aligned")
    } else {
        version
    }
}

#[cfg(test)]
mod tests;
