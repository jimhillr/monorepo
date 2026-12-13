//! Blue Eel's letters and tracing checks, with no user interface in them
//! (phase 10 of the tracing accuracy plan,
//! `../docs/plans/2026-12-tracing-accuracy.md`): the letter files and the
//! demonstration layout, the hand-recorded patterns, the checks and their
//! verdicts, the experts' labelled tracings and the scorecard. The web app
//! (`../blue_eel`) uses it, and so can the Bevy experiment.

pub mod avatars;
pub mod check_mode;
pub mod labelled;
pub mod letters;
pub mod modes;
pub mod pair_link;
pub mod patterns;
pub mod setup_link;
pub mod tracing_check;
#[cfg(test)]
mod tracing_scorecard;
