//! What Cued's app and its Worker say to each other, as JSON under `/api/`.
//!
//! Every answer about a title carries a [`Card`], whose [`Credit`] is the
//! line that says where its facts come from.

use std::fmt;
use std::str::FromStr;

use cued_catalog::Credited;
use cued_core::{Day, EpisodeId, FilmId, ShowId};
use serde::{Deserialize, Serialize};

/// The header the app says its own calendar day in, since "released" and
/// "watched today" are about the person's day and not the server's.
pub const DAY_HEADER: &str = "x-cued-day";

/// A show or a film. Written `show-2913` in addresses, in JSON and in the
/// database.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum TitleId {
    Show(ShowId),
    Film(FilmId),
}

/// The text names no title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotATitle;

impl fmt::Display for NotATitle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a title's ID")
    }
}

impl std::error::Error for NotATitle {}

impl fmt::Display for TitleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Show(show) => write!(f, "show-{}", show.0),
            Self::Film(film) => write!(f, "film-{}", film.0),
        }
    }
}

impl FromStr for TitleId {
    type Err = NotATitle;

    fn from_str(text: &str) -> Result<Self, NotATitle> {
        let (kind, number) = text.split_once('-').ok_or(NotATitle)?;
        // `parse` alone would also take `+7` and `007`, and one title would
        // then have several names.
        let id = number.parse::<u64>().map_err(|_| NotATitle)?;
        if id.to_string() != number {
            return Err(NotATitle);
        }
        match kind {
            "show" => Ok(Self::Show(ShowId(id))),
            "film" => Ok(Self::Film(FilmId(id))),
            _ => Err(NotATitle),
        }
    }
}

impl TryFrom<String> for TitleId {
    type Error = NotATitle;

    fn try_from(text: String) -> Result<Self, NotATitle> {
        text.parse()
    }
}

impl From<TitleId> for String {
    fn from(id: TitleId) -> Self {
        id.to_string()
    }
}

/// Where a title's facts come from, and its page there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credit {
    pub source: String,
    pub url: String,
}

impl Credit {
    /// `None` for an ID that no source has.
    #[must_use]
    pub fn of(title: TitleId) -> Option<Self> {
        let (source, url) = match title {
            TitleId::Show(show) => (show.source_id()?, show.credit_url()?),
            TitleId::Film(film) => (film.source_id()?, film.credit_url()?),
        };
        Some(Self {
            source: source.source.name().into(),
            url,
        })
    }
}

/// A title as every list shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub id: TitleId,
    pub title: String,
    /// The year it first came out.
    pub year: Option<u16>,
}

/// Where a title stands with the person asking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// Neither listed nor finished.
    #[default]
    Neither,
    /// On their watchlist, with something left to watch.
    Listed,
    /// The film, or every released episode of the show, is watched.
    Watched,
}

/// How far along a show is, counting released episodes and no specials.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub watched: usize,
    pub released: usize,
}

/// One title of `GET /api/watchlist`, the latest added first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub card: Card,
    /// `None` for a film.
    pub progress: Option<Progress>,
}

/// `POST /api/watchlist`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Add {
    pub id: TitleId,
}

/// `GET /api/search?q=`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Search {
    pub found: Vec<FoundTitle>,
    /// The sources that gave no answer, by name.
    pub unanswered: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundTitle {
    pub card: Card,
    /// `Watched` is only said of films here: a search doesn't read every
    /// show's episodes.
    pub standing: Standing,
}

/// `GET /api/titles/<id>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitlePage {
    pub card: Card,
    pub credit: Credit,
    pub standing: Standing,
    pub detail: Detail,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Detail {
    Show {
        ended: bool,
        progress: Progress,
        seasons: Vec<Season>,
        /// Kept out of every season and never suggested.
        specials: Vec<EpisodeLine>,
    },
    Film {
        released: Option<Day>,
        /// It is out, so it can be marked.
        out: bool,
        watched: Option<Day>,
        series: Vec<SeriesLine>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Season {
    pub number: u32,
    /// Every episode of it is watched.
    pub watched: bool,
    pub episodes: Vec<EpisodeLine>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpisodeLine {
    pub id: EpisodeId,
    pub number: Option<u32>,
    pub name: String,
    pub released: Option<Day>,
    pub out: bool,
    pub watched: bool,
}

/// A series a film is in, with its films in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesLine {
    pub title: String,
    pub films: Vec<SeriesFilm>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeriesFilm {
    pub card: Card,
    pub watched: bool,
}

/// `POST /api/watched`: one tap, and its undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    #[serde(flatten)]
    pub what: What,
    /// `false` takes the mark off.
    pub watched: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum What {
    Film { film: FilmId },
    Episode { show: ShowId, episode: EpisodeId },
    Season { show: ShowId, season: u32 },
    Show { show: ShowId },
}

impl What {
    /// The title the mark is on.
    #[must_use]
    pub fn title(self) -> TitleId {
        match self {
            Self::Film { film } => TitleId::Film(film),
            Self::Episode { show, .. } | Self::Season { show, .. } | Self::Show { show } => {
                TitleId::Show(show)
            }
        }
    }
}

/// One title of `GET /api/watched`, the latest watched first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchedTitle {
    pub card: Card,
    /// The last day they watched any of it.
    pub on: Day,
    /// `None` for a film.
    pub progress: Option<Progress>,
}

/// One title of `GET /api/up-next`, in the order of the rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Next {
    pub card: Card,
    pub listed: bool,
    pub why: Why,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Why {
    /// The rest of a show.
    Show {
        next: EpisodeLine,
        /// The season `next` is in.
        season: u32,
        seasons_left: Vec<u32>,
    },
    /// A film left in a series they started.
    Series { series: String },
}

/// What went wrong, in words to show.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub problem: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_reads_back_as_it_was_written() -> Result<(), NotATitle> {
        for text in ["show-2913", "film-2430466"] {
            assert_eq!(text.parse::<TitleId>()?.to_string(), text);
        }
        Ok(())
    }

    #[test]
    fn what_is_not_a_title_is_refused() {
        for text in [
            "",
            "show",
            "show-",
            "show-x",
            "show-+7",
            "show-007",
            "show--7",
            "book-7",
            "film-99999999999999999999",
        ] {
            assert_eq!(text.parse::<TitleId>(), Err(NotATitle), "{text}");
        }
    }

    #[test]
    fn a_mark_is_flat_json() -> Result<(), serde_json::Error> {
        let mark = Mark {
            what: What::Season {
                show: ShowId(2913),
                season: 3,
            },
            watched: true,
        };
        let json = r#"{"what":"season","show":2913,"season":3,"watched":true}"#;
        assert_eq!(serde_json::to_string(&mark)?, json);
        assert_eq!(serde_json::from_str::<Mark>(json)?, mark);
        Ok(())
    }

    #[test]
    fn cued_016_a_credit_links_to_the_title_at_its_source() {
        let credit = Credit::of(TitleId::Show(ShowId(182 * 16 + 1)));
        let url = "https://www.tvmaze.com/shows/182".into();
        let source = "TVmaze".into();
        assert_eq!(credit, Some(Credit { source, url }));
        assert_eq!(Credit::of(TitleId::Film(FilmId(7))), None);
    }
}
