//! Titles as public facts: nothing here is about a person.
//!
//! The ID types are the catalog's own numbers. Which source a title came
//! from, and its ID there, is the catalog's to know.

use serde::{Deserialize, Serialize};

use crate::Day;

macro_rules! id {
    ($(#[$doc:meta] $name:ident)*) => {$(
        #[$doc]
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub u64);
    )*};
}

id! {
    /// A show in the catalog.
    ShowId
    /// An episode in the catalog, unique across every show.
    EpisodeId
    /// A film in the catalog.
    FilmId
    /// A film series in the catalog.
    SeriesId
}

/// One episode of a show.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Episode {
    pub id: EpisodeId,
    /// 0 for specials that belong to no season.
    pub season: u32,
    /// Its place in the season. A special inside a season has none.
    pub number: Option<u32>,
    pub name: String,
    /// `None` when no release date is known.
    pub released: Option<Day>,
}

impl Episode {
    /// Specials are never suggested and never hold up a season.
    #[must_use]
    pub fn is_special(&self) -> bool {
        self.season == 0 || self.number.is_none()
    }

    #[must_use]
    pub fn is_out(&self, today: Day) -> bool {
        is_out(self.released, today)
    }

    /// Sorts episodes into season and episode order.
    pub(crate) fn place(&self) -> (u32, Option<u32>, EpisodeId) {
        (self.season, self.number, self.id)
    }
}

/// A show and every episode known of it, in any order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Show {
    pub id: ShowId,
    pub title: String,
    pub episodes: Vec<Episode>,
}

impl Show {
    /// The episodes that aren't specials, in season and episode order.
    #[must_use]
    pub fn in_order(&self) -> Vec<&Episode> {
        let mut episodes: Vec<&Episode> = self
            .episodes
            .iter()
            .filter(|episode| !episode.is_special())
            .collect();
        episodes.sort_by_key(|episode| episode.place());
        episodes
    }
}

/// One film.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Film {
    pub id: FilmId,
    pub title: String,
    /// `None` when no release date is known.
    pub released: Option<Day>,
}

impl Film {
    #[must_use]
    pub fn is_out(&self, today: Day) -> bool {
        is_out(self.released, today)
    }
}

/// Films that belong together, such as a trilogy, in the series' own order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilmSeries {
    pub id: SeriesId,
    pub title: String,
    pub films: Vec<Film>,
}

/// Out from its release day on. With no known day, it isn't out.
fn is_out(released: Option<Day>, today: Day) -> bool {
    released.is_some_and(|released| released <= today)
}
