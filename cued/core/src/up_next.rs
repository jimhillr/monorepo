//! Up next: the rest of the shows and film series a person started, and
//! nothing else ([the rule](../../docs/plans/2026-12-mvp.md#the-up-next-rule)).
//!
//! It is given only that person's own watched records and public facts
//! about titles, so nothing else can change its answer.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{Day, Episode, EpisodeId, FilmId, FilmSeries, SeriesId, Show, ShowId, Watched};

/// One thing to watch next.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Suggested {
    /// A show they are partway through.
    Show {
        show: ShowId,
        /// The earliest released episode they haven't watched.
        next: EpisodeId,
        /// The seasons with a released episode left, in order.
        seasons_left: Vec<u32>,
    },
    /// A film left in a series they started.
    Film { film: FilmId, series: SeriesId },
}

/// What a person can watch next, most recently watched show or series
/// first, then by title, then by ID.
#[must_use]
pub fn up_next(
    watched: &Watched,
    shows: &[Show],
    series: &[FilmSeries],
    today: Day,
) -> Vec<Suggested> {
    let mut started: Vec<Started> = Vec::new();
    started.extend(shows.iter().filter_map(|show| {
        let last = watched.last_of_show(show)?;
        Some(Started::new(last, &show.title, Source::Show(show)))
    }));
    started.extend(series.iter().filter_map(|series| {
        let last = watched.last_of_series(series)?;
        Some(Started::new(last, &series.title, Source::Series(series)))
    }));
    started.sort_by_key(|started| started.order);

    let mut films_seen = BTreeSet::new();
    let mut suggested = Vec::new();
    for Started { source, .. } in started {
        match source {
            Source::Show(show) => suggested.extend(rest_of_show(show, watched, today)),
            Source::Series(series) => suggested.extend(
                rest_of_series(series, watched, today)
                    .into_iter()
                    .filter(|film| films_seen.insert(*film))
                    .map(|film| Suggested::Film {
                        film,
                        series: series.id,
                    }),
            ),
        }
    }
    suggested
}

/// A show or series with something watched, and its place in the list.
struct Started<'a> {
    order: (Reverse<Day>, &'a str, u8, u64),
    source: Source<'a>,
}

enum Source<'a> {
    Show(&'a Show),
    Series(&'a FilmSeries),
}

impl<'a> Started<'a> {
    fn new(last: Day, title: &'a str, source: Source<'a>) -> Self {
        // Shows and series are numbered apart, so the kind settles a tie
        // between two with the same title and number.
        let (kind, id) = match source {
            Source::Show(show) => (0, show.id.0),
            Source::Series(series) => (1, series.id.0),
        };
        Self {
            order: (Reverse(last), title, kind, id),
            source,
        }
    }
}

/// One episode or film of a show or series, as far as the rule cares.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub watched: bool,
    pub out: bool,
    pub special: bool,
}

/// The rule itself: the places left in one show or series. None are unless
/// something in it was watched; then every one that is out, isn't a special
/// and wasn't watched.
pub(crate) fn left(places: &[Place]) -> impl Iterator<Item = usize> + '_ {
    let started = places.iter().any(|place| place.watched);
    places
        .iter()
        .enumerate()
        .filter(move |(_, place)| started && !place.watched && place.out && !place.special)
        .map(|(at, _)| at)
}

fn rest_of_show(show: &Show, watched: &Watched, today: Day) -> Option<Suggested> {
    let mut episodes: Vec<&Episode> = show.episodes.iter().collect();
    episodes.sort_by_key(|episode| episode.place());
    let places: Vec<Place> = episodes
        .iter()
        .map(|episode| Place {
            watched: watched.episode(episode.id),
            out: episode.is_out(today),
            special: episode.is_special(),
        })
        .collect();
    let left: Vec<&Episode> = left(&places).map(|at| episodes[at]).collect();
    let mut seasons_left: Vec<u32> = left.iter().map(|episode| episode.season).collect();
    seasons_left.dedup();
    Some(Suggested::Show {
        show: show.id,
        next: left.first()?.id,
        seasons_left,
    })
}

fn rest_of_series(series: &FilmSeries, watched: &Watched, today: Day) -> Vec<FilmId> {
    let places: Vec<Place> = series
        .films
        .iter()
        .map(|film| Place {
            watched: watched.film(film.id),
            out: film.is_out(today),
            special: false,
        })
        .collect();
    left(&places).map(|at| series.films[at].id).collect()
}

#[cfg(test)]
#[path = "up_next_tests.rs"]
pub(crate) mod tests;
