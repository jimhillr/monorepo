//! How far along a person is in a show, and what one tap marks.

use crate::{Day, EpisodeId, Show, Watched};

/// The released episodes a "watched all" tap adds: the whole show, or one
/// season of it. Specials and what is already watched are left out.
#[must_use]
pub fn to_mark(show: &Show, season: Option<u32>, watched: &Watched, today: Day) -> Vec<EpisodeId> {
    show.in_order()
        .into_iter()
        .filter(|episode| season.is_none_or(|season| episode.season == season))
        .filter(|episode| episode.is_out(today) && !watched.episode(episode.id))
        .map(|episode| episode.id)
        .collect()
}

/// Whether every episode of the season is watched, those still to come
/// included. Specials don't count.
#[must_use]
pub fn season_watched(show: &Show, season: u32, watched: &Watched) -> bool {
    let episodes = show.in_order();
    let mut of_season = episodes.iter().filter(|e| e.season == season).peekable();
    of_season.peek().is_some() && of_season.all(|episode| watched.episode(episode.id))
}

/// Whether every released episode is watched, so the show leaves the
/// watchlist. A show with nothing released yet is never caught up.
#[must_use]
pub fn caught_up(show: &Show, watched: &Watched, today: Day) -> bool {
    let episodes = show.in_order();
    let mut out = episodes.iter().filter(|e| e.is_out(today)).peekable();
    out.peek().is_some() && out.all(|episode| watched.episode(episode.id))
}

#[cfg(test)]
#[path = "progress_tests.rs"]
mod tests;
