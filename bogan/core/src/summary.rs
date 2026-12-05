//! A listing's transparency summary (BOGN-004): counts of what is known and
//! what is only claimed, never a single score or a label of Bogan's own.

use std::fmt;

use crate::schema::{Evidence, Listing, Stage};

/// What a buyer can tell from a listing's chain at a glance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// How many hops the chain has.
    pub hops: usize,
    /// How many of them are `documented` or `verified`.
    pub backed: usize,
    /// How many name `unknown` as who did them.
    pub unknown: usize,
    /// The best evidence level among the `making` hops, if there is one.
    pub making: Option<Evidence>,
}

impl Summary {
    /// Derives the summary from a listing's chain.
    #[must_use]
    pub fn of(listing: &Listing) -> Self {
        let hops = &listing.hops;
        Self {
            hops: hops.len(),
            backed: hops
                .iter()
                .filter(|hop| hop.evidence >= Evidence::Documented)
                .count(),
            unknown: hops
                .iter()
                .filter(|hop| hop.who.trim().eq_ignore_ascii_case("unknown"))
                .count(),
            making: hops
                .iter()
                .filter(|hop| hop.stage == Stage::Making)
                .map(|hop| hop.evidence)
                .max(),
        }
    }

    /// `true` when the `making` hop is at least `documented`.
    #[must_use]
    pub fn making_backed(&self) -> bool {
        self.making
            .is_some_and(|level| level >= Evidence::Documented)
    }
}

impl fmt::Display for Summary {
    /// Such as "3 hops: 2 documented or verified, 0 unknown. Making hop:
    /// verified."
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plural = if self.hops == 1 { "" } else { "s" };
        let making = match self.making {
            Some(Evidence::Declared) => "declared by the seller only",
            Some(level) => level.as_str(),
            None => "none",
        };
        write!(
            f,
            "{} hop{plural}: {} documented or verified, {} unknown. Making hop: {making}.",
            self.hops, self.backed, self.unknown
        )
    }
}
