//! Cued's own copy of the titles anyone has opened. Everything but a search
//! and a title's first opening reads this copy, so the pages work while a
//! source is down.

use std::collections::BTreeMap;

use auth_sdk_account::product::Store;
use cued_catalog::{FilmFacts, ShowFacts, Source, Transport};
use cued_core::{Day, Film, FilmId, FilmSeries, SeriesId, Show, ShowId};
use cued_wire::{Card, TitleId};
use product_db::{Insert, MAX_ANY_OF, Select, Table, Write};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::{App, Fault, column};
use crate::tables::{FILM_SERIES, FILMS, SHOWS};

const DAY_MS: u64 = 24 * 60 * 60 * 1000;

/// The facts kept in a row of [`SHOWS`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredShow {
    pub show: Show,
    pub year: Option<u16>,
    pub ended: bool,
}

impl StoredShow {
    pub(super) fn card(&self) -> Card {
        Card {
            id: TitleId::Show(self.show.id),
            title: self.show.title.clone(),
            year: self.year,
        }
    }
}

/// The facts kept in a row of [`FILMS`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredFilm {
    pub film: Film,
    pub series: Vec<SeriesId>,
}

/// What we know of a title, of either kind.
pub(super) enum Facts {
    Show(StoredShow),
    Film(StoredFilm),
}

impl Facts {
    pub fn card(&self) -> Card {
        match self {
            Self::Show(show) => show.card(),
            Self::Film(film) => film_card(&film.film),
        }
    }

    pub fn id(&self) -> TitleId {
        match self {
            Self::Show(show) => TitleId::Show(show.show.id),
            Self::Film(film) => TitleId::Film(film.film.id),
        }
    }
}

pub(super) fn film_card(film: &Film) -> Card {
    Card {
        id: TitleId::Film(film.id),
        title: film.title.clone(),
        year: film.released.map(Day::year),
    }
}

#[derive(Deserialize)]
struct Row {
    facts: String,
}

/// How long a copy is good for. A show still running is read again every
/// day, and a film not out yet every week; the rest hardly change.
fn show_lasts(show: &StoredShow) -> u64 {
    if show.ended { 30 * DAY_MS } else { DAY_MS }
}

fn film_lasts(film: &Film, today: Day) -> u64 {
    if film.is_out(today) {
        90 * DAY_MS
    } else {
        7 * DAY_MS
    }
}

/// A series gets a new film now and then, whatever the others' dates.
const SERIES_LASTS: u64 = 7 * DAY_MS;

impl<S: Store, T: Transport> App<'_, S, T> {
    /// The rows of `table` with these IDs, in lots D1 can take.
    async fn stored<F: DeserializeOwned>(
        &self,
        table: &'static Table,
        ids: impl IntoIterator<Item = u64>,
    ) -> Result<Vec<F>, Fault> {
        let mut ids: Vec<i64> = ids.into_iter().map(column).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut found = Vec::new();
        for lot in ids.chunks(MAX_ANY_OF) {
            let query = Select::all(table).any_of("id", lot.iter().copied());
            let rows: Vec<Row> = self.store.all(&query).await?;
            // A row that can't be read is treated as not there, and is
            // read again from its source.
            found.extend(
                rows.iter()
                    .filter_map(|row| serde_json::from_str(&row.facts).ok()),
            );
        }
        Ok(found)
    }

    pub(super) async fn shows(
        &self,
        ids: impl IntoIterator<Item = ShowId>,
    ) -> Result<BTreeMap<ShowId, StoredShow>, Fault> {
        let shows: Vec<StoredShow> = self.stored(&SHOWS, ids.into_iter().map(|id| id.0)).await?;
        Ok(shows.into_iter().map(|show| (show.show.id, show)).collect())
    }

    pub(super) async fn films(
        &self,
        ids: impl IntoIterator<Item = FilmId>,
    ) -> Result<BTreeMap<FilmId, StoredFilm>, Fault> {
        let films: Vec<StoredFilm> = self.stored(&FILMS, ids.into_iter().map(|id| id.0)).await?;
        Ok(films.into_iter().map(|film| (film.film.id, film)).collect())
    }

    /// Our copies of these titles. One we have no copy of is left out.
    pub(super) async fn facts(
        &self,
        ids: impl Iterator<Item = TitleId> + Clone,
    ) -> Result<BTreeMap<TitleId, Facts>, Fault> {
        let shows = ids.clone().filter_map(|id| match id {
            TitleId::Show(show) => Some(show),
            TitleId::Film(_) => None,
        });
        let films = ids.filter_map(|id| match id {
            TitleId::Film(film) => Some(film),
            TitleId::Show(_) => None,
        });
        let shows = self.shows(shows).await?.into_values().map(Facts::Show);
        let films = self.films(films).await?.into_values().map(Facts::Film);
        Ok(shows
            .chain(films)
            .map(|facts| (facts.id(), facts))
            .collect())
    }

    /// The title, from our copy, or from its source the first time.
    pub(super) async fn facts_of(&self, id: TitleId) -> Result<Facts, Fault> {
        Ok(match id {
            TitleId::Show(show) => Facts::Show(self.show(show).await?),
            TitleId::Film(film) => Facts::Film(self.film(film).await?),
        })
    }

    /// Every series these films are in, by ID.
    pub(super) async fn series_of(
        &self,
        films: impl IntoIterator<Item = &StoredFilm>,
    ) -> Result<Vec<FilmSeries>, Fault> {
        let ids = films.into_iter().flat_map(|film| &film.series);
        self.stored(&FILM_SERIES, ids.map(|id| id.0)).await
    }

    fn copy(
        &self,
        table: &'static Table,
        id: u64,
        facts: &impl Serialize,
        lasts: u64,
    ) -> Result<Write, Fault> {
        let facts = serde_json::to_string(facts)
            .map_err(|_| Fault::Refused(500, "Something went wrong. Try again."))?;
        let row = Insert::row(table)
            .value("id", column(id))
            .value("facts", facts)
            .value("read_at_ms", column(self.now_ms))
            .value("due_at_ms", column(self.now_ms + lasts))
            .or_update(&["facts", "read_at_ms", "due_at_ms"]);
        Ok(row.into())
    }

    /// The show, from our copy, or from its source the first time.
    pub(super) async fn show(&self, id: ShowId) -> Result<StoredShow, Fault> {
        match self.shows([id]).await?.remove(&id) {
            Some(show) => Ok(show),
            None => self.read_show(id).await,
        }
    }

    /// Reads the show from its source and keeps it.
    pub(super) async fn read_show(&self, id: ShowId) -> Result<StoredShow, Fault> {
        let answer = self.sources().show(id, self.now()).await;
        let ShowFacts {
            show, year, ended, ..
        } = answer.map_err(|why| Fault::Source(Source::Tvmaze, why))?;
        let show = StoredShow { show, year, ended };
        let copy = self.copy(&SHOWS, id.0, &show, show_lasts(&show))?;
        self.store.write(&[copy]).await?;
        Ok(show)
    }

    /// The film, as [`App::show`].
    pub(super) async fn film(&self, id: FilmId) -> Result<StoredFilm, Fault> {
        match self.films([id]).await?.remove(&id) {
            Some(film) => Ok(film),
            None => self.read_film(id).await,
        }
    }

    /// Reads the film and any of its series we don't have, and keeps them
    /// together: a film kept without its series would never suggest the
    /// rest of it.
    pub(super) async fn read_film(&self, id: FilmId) -> Result<StoredFilm, Fault> {
        let answer = self.sources().film(id, self.now()).await;
        let FilmFacts { film, series } =
            answer.map_err(|why| Fault::Source(Source::Wikidata, why))?;
        let film = StoredFilm { film, series };
        let have = self.series_of([&film]).await?;
        let missing: Vec<SeriesId> = film
            .series
            .iter()
            .filter(|id| have.iter().all(|series| series.id != **id))
            .copied()
            .collect();
        let mut writes = self.read_series(&missing).await?;
        let lasts = film_lasts(&film.film, self.today);
        writes.push(self.copy(&FILMS, id.0, &film, lasts)?);
        self.store.write(&writes).await?;
        Ok(film)
    }

    /// The writes that keep these series as their source has them now.
    pub(super) async fn read_series(&self, ids: &[SeriesId]) -> Result<Vec<Write>, Fault> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let answer = self.sources().film_series(ids, self.now()).await;
        let series = answer.map_err(|why| Fault::Source(Source::Wikidata, why))?;
        series
            .iter()
            .map(|series| self.copy(&FILM_SERIES, series.id.0, series, SERIES_LASTS))
            .collect()
    }
}
