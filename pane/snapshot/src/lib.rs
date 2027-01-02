//! Builds pane's `snapshot.json` from a checkout of the monorepo.
//!
//! [`parse`] holds pure parsers over file contents; [`repo`] walks a checkout
//! and assembles a [`pane_model::Snapshot`] from them; [`evals`] reads the
//! `evals-results` branch; [`decks`] checks the built review decks.

pub mod blame;
pub mod decks;
pub mod evals;
pub mod halves;
pub mod merged;
pub mod parse;
pub mod priorities;
pub mod repo;
pub mod resources;
pub mod scale;
pub mod settings;
pub mod system_map;
pub mod time;
