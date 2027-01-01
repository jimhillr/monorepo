//! Finds movies and shows for Cued: shows from `TVmaze`, films and film series
//! from Wikidata
//! ([decision 0001](../../docs/decisions/0001-title-data-from-tvmaze-and-wikidata.md)).
//!
//! [`Catalog`] is the one way in, so a source can be swapped without
//! touching the rules or the pages. It learns only the words of a search or
//! the ID of a title, never who asks. The caller sends the requests
//! ([`Transport`]), says what time it is and keeps the [`Paces`].

mod pace;
mod source;
mod transport;
mod tvmaze;
mod wikidata;
mod words;

use std::cell::RefCell;

use cued_core::{Day, FilmId, FilmSeries, SeriesId, ShowId};
use serde::{Deserialize, Serialize};

pub use pace::{Limit, Paces};
pub use source::{Credited, Source, SourceId};
pub use transport::{NoAnswer, Request, Response, Transport};
pub use tvmaze::ShowFacts;
pub use wikidata::FilmFacts;
pub use words::clean as clean_words;

/// A title a search found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    #[serde(flatten)]
    pub kind: Kind,
    pub title: String,
    /// The year it first came out, to tell two of the same name apart.
    pub year: Option<u16>,
    pub poster: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Kind {
    Show {
        show: ShowId,
    },
    Film {
        film: FilmId,
        released: Option<Day>,
        /// What to ask [`Catalog::film_series`] about.
        series: Vec<SeriesId>,
    },
}

/// What a search found, and which sources gave no answer: "nothing found"
/// and "couldn't look" are different things to tell a person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Searched {
    pub found: Vec<Found>,
    pub unanswered: Vec<(Source, Unanswered)>,
}

/// Why a source gave no usable answer.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unanswered {
    /// We are at the source's limit, or it told us to stop.
    #[error("ask again in {seconds} seconds")]
    Wait { seconds: u64 },
    #[error("the source has no such title")]
    NoSuchTitle,
    #[error("the source answered with status {0}")]
    Status(u16),
    #[error("{0}")]
    Unreachable(#[from] NoAnswer),
    #[error("the answer can't be read: {0}")]
    Unreadable(String),
}

impl Unanswered {
    fn unreadable(why: &impl ToString) -> Self {
        Self::Unreadable(why.to_string())
    }
}

/// The title sources behind one port.
pub struct Catalog<T> {
    transport: T,
    client: String,
    paces: RefCell<Paces>,
}

impl<T: Transport> Catalog<T> {
    /// `client` names the app to the sources, with an address where they can
    /// reach whoever runs it, as Wikimedia asks. `paces` is what
    /// [`Catalog::paces`] gave last time.
    pub fn new(transport: T, client: impl Into<String>, paces: Paces) -> Self {
        Self {
            transport,
            client: client.into(),
            paces: RefCell::new(paces),
        }
    }

    /// Who asked us to stay away, for the caller to keep.
    pub fn paces(&self) -> Paces {
        self.paces.borrow().clone()
    }

    /// Shows and films by name, from both sources at once. Titles that are
    /// exactly the words come first, then each source's own best matches.
    pub async fn search(&self, typed: &str, now: u64) -> Searched {
        let Some(words) = words::clean(typed) else {
            return Searched::default();
        };
        let (shows, films) = futures_util::join!(
            self.ask(Source::Tvmaze, tvmaze::search_url(&words), now),
            self.ask(Source::Wikidata, wikidata::search_url(&words), now),
        );
        let answers = [
            (Source::Tvmaze, shows.and_then(|b| tvmaze::read_search(&b))),
            (
                Source::Wikidata,
                films.and_then(|b| wikidata::read_search(&b)),
            ),
        ];
        let mut ranked = Vec::new();
        let mut unanswered = Vec::new();
        for (source, answer) in answers {
            match answer {
                Ok(found) => ranked.extend(found.into_iter().enumerate()),
                Err(why) => unanswered.push((source, why)),
            }
        }
        // A stable sort, so a show stays ahead of a film with its rank.
        ranked.sort_by_key(|(rank, found)| {
            let exact = words::clean(&found.title).as_deref() == Some(&words);
            (!exact, *rank)
        });
        Searched {
            found: ranked.into_iter().map(|(_, found)| found).collect(),
            unanswered,
        }
    }

    /// A show with all its seasons and episodes.
    ///
    /// # Errors
    ///
    /// When `TVmaze` gives no usable answer, or the show isn't from there.
    pub async fn show(&self, show: ShowId, now: u64) -> Result<ShowFacts, Unanswered> {
        let number = match show.source_id() {
            Some(id) if id.source == Source::Tvmaze => id.number,
            _ => return Err(Unanswered::NoSuchTitle),
        };
        let (facts, episodes) = futures_util::join!(
            self.ask(Source::Tvmaze, tvmaze::show_url(number), now),
            self.ask(Source::Tvmaze, tvmaze::episodes_url(number), now),
        );
        tvmaze::read_show(&facts?, &episodes?)
    }

    /// A film, and which series it is in.
    ///
    /// # Errors
    ///
    /// When Wikidata gives no usable answer, or the film isn't from there.
    pub async fn film(&self, film: FilmId, now: u64) -> Result<FilmFacts, Unanswered> {
        let number = match film.source_id() {
            Some(id) if id.source == Source::Wikidata => id.number,
            _ => return Err(Unanswered::NoSuchTitle),
        };
        let url = wikidata::film_url(number);
        wikidata::read_film(&self.ask(Source::Wikidata, url, now).await?)
    }

    /// These film series, each with its films in order. One that Wikidata no
    /// longer has, or that is a collection and not a series, is left out.
    ///
    /// # Errors
    ///
    /// When Wikidata gives no usable answer.
    pub async fn film_series(
        &self,
        series: &[SeriesId],
        now: u64,
    ) -> Result<Vec<FilmSeries>, Unanswered> {
        match wikidata::series_url(series) {
            Some(url) => wikidata::read_series(&self.ask(Source::Wikidata, url, now).await?),
            None => Ok(Vec::new()),
        }
    }

    async fn ask(&self, source: Source, url: String, now: u64) -> Result<String, Unanswered> {
        let limit = match source {
            Source::Tvmaze => tvmaze::LIMIT,
            Source::Wikidata => wikidata::LIMIT,
        };
        let wait = |seconds| Unanswered::Wait { seconds };
        self.paces
            .borrow_mut()
            .of(source)
            .check(now)
            .map_err(wait)?;
        self.transport.turn(source, limit).await.map_err(wait)?;
        let headers = vec![
            ("user-agent", self.client.clone()),
            ("accept", "application/json".into()),
        ];
        let answer = self.transport.send(Request { url, headers }).await?;
        match answer.status {
            200 => Ok(answer.body),
            404 => Err(Unanswered::NoSuchTitle),
            // 429 is "too many". A 503 that says when to come back asks the
            // same.
            status if status == 429 || (status == 503 && answer.retry_after.is_some()) => {
                let mut paces = self.paces.borrow_mut();
                let seconds = paces.of(source).pause(answer.retry_after.as_deref(), now);
                Err(Unanswered::Wait { seconds })
            }
            status => Err(Unanswered::Status(status)),
        }
    }
}
