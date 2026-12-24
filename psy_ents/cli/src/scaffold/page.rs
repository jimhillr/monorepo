//! Which picture of a book something is about: a spread of the story, or
//! one of the two covers.

use std::fmt;
use std::str::FromStr;

use anyhow::{Context, Error, Result};
use serde::{Deserialize, Serialize};

const FRONT: &str = "cover-front";
const BACK: &str = "cover-back";
const SPREAD: &str = "spread-";

/// One picture of a book. It is written as its item id: `spread-02`,
/// `cover-front` or `cover-back`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum Page {
    /// A spread of the story, counted from 1.
    Spread(usize),
    Front,
    Back,
}

impl Page {
    /// The two covers.
    pub const COVERS: [Self; 2] = [Self::Front, Self::Back];

    /// The drawing kit's file for it, named like the kit's art files.
    #[must_use]
    pub fn kit_file(self) -> String {
        match self {
            Self::Spread(n) => format!("{n:02}-spread.svg"),
            Self::Front => "00-front-cover.svg".into(),
            Self::Back => "13-back-cover.svg".into(),
        }
    }

    /// What a prompt or checklist calls it.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Spread(_) => "one spread",
            Self::Front => "the front cover",
            Self::Back => "the back cover",
        }
    }
}

impl fmt::Display for Page {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spread(n) => write!(f, "{SPREAD}{n:02}"),
            Self::Front => f.write_str(FRONT),
            Self::Back => f.write_str(BACK),
        }
    }
}

impl FromStr for Page {
    type Err = Error;

    /// An item id, or the short form people type: `2`, `front`, `back`.
    fn from_str(text: &str) -> Result<Self> {
        match text.trim() {
            "front" | FRONT => Ok(Self::Front),
            "back" | BACK => Ok(Self::Back),
            other => other
                .strip_prefix(SPREAD)
                .unwrap_or(other)
                .parse()
                .map(Self::Spread)
                .with_context(|| {
                    format!("{text:?} is no page: use a spread's number, front or back")
                }),
        }
    }
}

impl From<Page> for String {
    fn from(page: Page) -> Self {
        page.to_string()
    }
}

impl TryFrom<String> for Page {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        text.parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes_and_the_short_forms() -> Result<()> {
        for page in [Page::Spread(2), Page::Spread(12), Page::Front, Page::Back] {
            assert_eq!(page.to_string().parse::<Page>()?, page);
        }
        assert_eq!("2".parse::<Page>()?, Page::Spread(2));
        assert_eq!("front".parse::<Page>()?, Page::Front);
        assert_eq!("back".parse::<Page>()?, Page::Back);
        assert!("cover".parse::<Page>().is_err());
        assert_eq!(Page::Spread(2).kit_file(), "02-spread.svg");
        Ok(())
    }
}
