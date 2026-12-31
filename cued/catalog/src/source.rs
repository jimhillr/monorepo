//! Which source a title came from, and its ID there.

use cued_core::{EpisodeId, FilmId, SeriesId, ShowId};
use serde::{Deserialize, Serialize};

/// Where title facts come from
/// ([decision 0001](../../docs/decisions/0001-title-data-from-tvmaze-and-wikidata.md)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Tvmaze,
    Wikidata,
}

impl Source {
    /// The name to show in a credit line.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Tvmaze => "TVmaze",
            Self::Wikidata => "Wikidata",
        }
    }

    /// Stored inside every catalog ID, so a code never changes or comes back
    /// for another source.
    fn code(self) -> u64 {
        match self {
            Self::Tvmaze => 1,
            Self::Wikidata => 2,
        }
    }
}

/// How many sources catalog IDs have room for.
const CODES: u64 = 16;

/// A source and the number it gives a title. Wikidata's `Q151904` is 151904.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourceId {
    pub source: Source,
    pub number: u64,
}

impl SourceId {
    /// The catalog's own number for it: the source's number with the source's
    /// code as the last hexadecimal digit. Two sources can so never give two
    /// titles one number, and nothing has to be looked up to go either way.
    /// `None` for a number too long to be real.
    #[must_use]
    pub fn catalog_number(self) -> Option<u64> {
        self.number
            .checked_mul(CODES)?
            .checked_add(self.source.code())
    }

    /// Reads a catalog number back. `None` when no source has its code.
    #[must_use]
    pub fn from_catalog_number(number: u64) -> Option<Self> {
        let source = [Source::Tvmaze, Source::Wikidata]
            .into_iter()
            .find(|source| source.code() == number % CODES)?;
        Some(Self {
            source,
            number: number / CODES,
        })
    }
}

/// A title that a page credits with a link to it at its source.
pub trait Credited {
    fn source_id(&self) -> Option<SourceId>;

    /// The title's own page at its source.
    fn credit_url(&self) -> Option<String>;
}

macro_rules! credited {
    ($($id:ident $tvmaze_page:expr;)*) => {$(
        impl Credited for $id {
            fn source_id(&self) -> Option<SourceId> {
                SourceId::from_catalog_number(self.0)
            }

            fn credit_url(&self) -> Option<String> {
                let SourceId { source, number } = self.source_id()?;
                let tvmaze_page: Option<&str> = $tvmaze_page;
                match source {
                    Source::Tvmaze => {
                        tvmaze_page.map(|page| format!("https://www.tvmaze.com/{page}/{number}"))
                    }
                    Source::Wikidata => Some(format!("https://www.wikidata.org/wiki/Q{number}")),
                }
            }
        }
    )*};
}

// TVmaze has no films, so it has no page for one.
credited! {
    ShowId Some("shows");
    EpisodeId Some("episodes");
    FilmId None;
    SeriesId None;
}
