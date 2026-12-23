//! `psy-ents art book`, the last pipeline step (`psy_ents` decision 0002
//! point 1): lay the powers, eggs and words over the approved paint layers
//! as vector, add the covers and the two back pages, and set the three
//! PDFs of a book. It replaces the version 3 books' Node and Chrome build
//! and keeps their page sizes and order.
//!
//! Everything here works on values; `commands/art/book.rs` reads and writes
//! the files.

pub mod covers;
pub mod endpages;
pub mod layers;
pub mod lettering;
pub mod pdf;
pub mod pictures;
pub mod sheets;
pub mod verse;

/// The spread in the book's units, a hundredth of an inch: two pages with
/// bleed, 13.25 x 6.75 inches.
pub const SPREAD_W: f64 = 1325.0;
/// A page with its bleed, 6.75 inches square.
pub const PAGE: f64 = 675.0;
/// The bleed on every side: what is cut off after printing.
pub const BLEED: f64 = 12.5;
/// Where the right page starts on the spread. The pages overlap at the fold
/// by their bleed.
pub const RIGHT: f64 = SPREAD_W - PAGE;
/// The fold.
pub const FOLD: f64 = SPREAD_W / 2.0;

/// One page of a spread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// Where the page starts on its spread.
    #[must_use]
    pub const fn x(self) -> f64 {
        match self {
            Self::Left => 0.0,
            Self::Right => RIGHT,
        }
    }
}
