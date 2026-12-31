//! What one person watched.

use std::collections::BTreeMap;

use crate::{Day, EpisodeId, FilmId, FilmSeries, Show};

/// One person's watched records: each episode and film they ticked, with
/// the day.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Watched {
    pub episodes: BTreeMap<EpisodeId, Day>,
    pub films: BTreeMap<FilmId, Day>,
}

impl Watched {
    #[must_use]
    pub fn episode(&self, id: EpisodeId) -> bool {
        self.episodes.contains_key(&id)
    }

    #[must_use]
    pub fn film(&self, id: FilmId) -> bool {
        self.films.contains_key(&id)
    }

    /// The last day they watched any of this show. `None`: never started.
    #[must_use]
    pub fn last_of_show(&self, show: &Show) -> Option<Day> {
        let days = show.episodes.iter().map(|e| self.episodes.get(&e.id));
        days.flatten().max().copied()
    }

    /// The last day they watched a film of this series. `None`: never
    /// started.
    #[must_use]
    pub fn last_of_series(&self, series: &FilmSeries) -> Option<Day> {
        let days = series.films.iter().map(|film| self.films.get(&film.id));
        days.flatten().max().copied()
    }
}
