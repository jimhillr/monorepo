//! A listing's transparency summary (BOGN-004): counts of what is known and
//! what is only claimed, never a single score or a label of Bogan's own.

use std::fmt;

use crate::schema::{Evidence, Listing, Stage};

/// What a buyer sees at a glance about a listing's chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// Every hop in the chain.
    pub hops: usize,
    /// Hops a curator documented or verified.
    pub backed: usize,
    /// Hops whose `who` the seller doesn't know.
    pub unknown: usize,
    /// The best evidence level among the `making` hops, if there is one.
    pub making: Option<Evidence>,
}

impl Summary {
    /// Summarises a listing's chain.
    pub fn of(listing: &Listing) -> Self {
        let hops = &listing.hops;
        Self {
            hops: hops.len(),
            backed: hops
                .iter()
                .filter(|hop| hop.evidence != Evidence::Declared)
                .count(),
            unknown: hops.iter().filter(|hop| hop.is_unknown()).count(),
            making: hops
                .iter()
                .filter(|hop| hop.stage == Stage::Making)
                .map(|hop| hop.evidence)
                .max(),
        }
    }

    /// Whether the making hop is at least documented.
    pub fn making_backed(&self) -> bool {
        self.making
            .is_some_and(|level| level >= Evidence::Documented)
    }
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} of {} hops documented or verified, {} unknown; ",
            self.backed, self.hops, self.unknown
        )?;
        match self.making {
            Some(Evidence::Declared) => f.write_str("making hop only declared by the seller"),
            Some(level) => write!(f, "making hop {level}"),
            None => f.write_str("no making hop"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{hop, listing};

    #[test]
    fn bogn_004_summary_counts_every_level() {
        let mut chain = listing();
        chain.hops = vec![
            hop(Stage::Material, Evidence::Declared, "unknown"),
            hop(Stage::Making, Evidence::Verified, "Ridge Woodshop"),
            hop(Stage::Finishing, Evidence::Documented, "Ridge Woodshop"),
            hop(Stage::Shipping, Evidence::Declared, "USPS"),
        ];
        let summary = Summary::of(&chain);
        assert_eq!(
            summary,
            Summary {
                hops: 4,
                backed: 2,
                unknown: 1,
                making: Some(Evidence::Verified),
            }
        );
        assert!(summary.making_backed());
        assert_eq!(
            summary.to_string(),
            "2 of 4 hops documented or verified, 1 unknown; making hop verified"
        );
    }

    #[test]
    fn bogn_004_summary_says_a_declared_making_hop_is_only_claimed() {
        let mut chain = listing();
        chain.hops = vec![
            hop(Stage::Making, Evidence::Declared, "Ridge Woodshop"),
            hop(Stage::Selling, Evidence::Declared, "Ridge Woodshop"),
        ];
        let summary = Summary::of(&chain);
        assert!(!summary.making_backed());
        assert_eq!(
            summary.to_string(),
            "0 of 2 hops documented or verified, 0 unknown; making hop only declared by the seller"
        );
    }

    #[test]
    fn bogn_004_summary_is_counts_not_a_score_or_label() {
        let text = Summary::of(&listing()).to_string();
        for word in ["score", "grade", "ethical", "local", "sustainable", "%"] {
            assert!(!text.contains(word), "summary {text:?} contains {word:?}");
        }
    }
}
