//! A listing's transparency summary (BOGN-004): counts of what is known and
//! what is only claimed, never a single score or a label Bogan adds.

use std::fmt;

use crate::listing::{Listing, Stage};

/// What a buyer can see at a glance about a listing's chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// How many hops the chain has.
    pub hops: usize,
    /// How many are `documented` or `verified`.
    pub backed: usize,
    /// How many name no one (`who = "unknown"`).
    pub unknown: usize,
    /// Whether a `making` hop is at least `documented`.
    pub making_backed: bool,
}

impl Summary {
    /// Count a listing's chain.
    #[must_use]
    pub fn of(listing: &Listing) -> Self {
        let hops = &listing.hops;
        Self {
            hops: hops.len(),
            backed: hops.iter().filter(|hop| hop.is_backed()).count(),
            unknown: hops.iter().filter(|hop| hop.is_unknown()).count(),
            making_backed: hops
                .iter()
                .any(|hop| hop.stage == Stage::Making && hop.is_backed()),
        }
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let making = if self.making_backed {
            "documented or verified"
        } else {
            "declared by the seller"
        };
        write!(
            f,
            "{} of {} hops documented or verified, {} unknown; making hop {making}",
            self.backed, self.hops, self.unknown
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(hops: &str) -> Listing {
        let text = format!(
            "id = \"x\"\nseller = \"s\"\ntitle = \"X\"\nbuy_url = \"https://s.example\"\n{hops}"
        );
        Listing::from_toml(&text).unwrap_or_else(|e| panic!("{e}"))
    }

    const HOP: &str = "[[hop]]\nwhere = \"Here\"\nwhat = \"Did a thing\"\n";

    #[test]
    fn bogn_004_summary_counts_every_level() {
        let l = listing(&format!(
            "{HOP}stage = \"material\"\nwho = \"unknown\"\nevidence = \"declared\"\n\
             {HOP}stage = \"making\"\nwho = \"Sam\"\nevidence = \"documented\"\n\
             proof = \"Invoice\"\nchecked = {{ by = \"jim\", on = \"2026-12-01\" }}\n\
             {HOP}stage = \"shipping\"\nwho = \"USPS\"\nevidence = \"declared\"\n"
        ));
        let summary = Summary::of(&l);
        assert_eq!(
            summary,
            Summary {
                hops: 3,
                backed: 1,
                unknown: 1,
                making_backed: true
            }
        );
        assert_eq!(
            summary.to_string(),
            "1 of 3 hops documented or verified, 1 unknown; making hop documented or verified"
        );
    }

    #[test]
    fn bogn_004_summary_says_a_declared_making_hop_is_only_claimed() {
        let l = listing(&format!(
            "{HOP}stage = \"making\"\nwho = \"Sam\"\nevidence = \"declared\"\n\
             {HOP}stage = \"selling\"\nwho = \"Sam\"\nevidence = \"declared\"\n"
        ));
        let summary = Summary::of(&l);
        assert!(!summary.making_backed);
        assert_eq!(
            summary.to_string(),
            "0 of 2 hops documented or verified, 0 unknown; making hop declared by the seller"
        );
    }

    #[test]
    fn bogn_004_summary_is_counts_not_a_score() {
        let text = Summary::of(&listing("")).to_string();
        for label in ["score", "grade", "ethical", "local", "sustainable", "%"] {
            assert!(!text.to_lowercase().contains(label), "{text}");
        }
    }
}
