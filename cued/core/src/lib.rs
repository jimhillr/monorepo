//! Cued's rules ([MVP plan](../../docs/plans/2026-12-mvp.md)), with no
//! network, storage or clock: callers pass in what they read and what day
//! it is, so the same input always gives the same answer.
//!
//! - [`title`]: shows, episodes, films and film series, as facts
//! - [`watched`]: what one person watched
//! - [`progress`]: how far along a show is, and what one tap marks
//! - [`up_next`](mod@up_next): the rest of what a person started, and
//!   nothing else
//! - [`access`]: who may read whose list
//! - [`pairing`]: invite links and partnerships
//! - [`suggestion`]: a title one partner suggests to the other
//! - [`together`]: titles two partners save to watch together

pub mod access;
pub mod day;
pub mod pairing;
pub mod progress;
pub mod suggestion;
pub mod title;
pub mod together;
pub mod up_next;
pub mod watched;

#[cfg(kani)]
mod verification;

pub use day::Day;
pub use title::{Episode, EpisodeId, Film, FilmId, FilmSeries, SeriesId, Show, ShowId};
pub use up_next::{Suggested, up_next};
pub use watched::Watched;
