//! The listing and seller files: what a seller sells and the chain of hops
//! behind it, read from TOML.
//!
//! The shape is the one in the [product brief]. Unknown fields are refused,
//! so a typo or a field Bogan doesn't support (a checkout, a payment) fails
//! instead of being ignored.
//!
//! [product brief]: ../../docs/plans/2026-11-product-brief.md

use serde::Deserialize;

/// What one hop of a chain does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Material,
    Component,
    Making,
    Finishing,
    Packing,
    Shipping,
    Selling,
}

impl Stage {
    /// Whether this hop is the one that reaches the buyer, which must end
    /// every chain (BOGN-002).
    #[must_use]
    pub fn reaches_buyer(self) -> bool {
        matches!(self, Self::Shipping | Self::Selling)
    }
}

/// How well a hop's claim is backed (BOGN-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Evidence {
    /// The seller says so.
    Declared,
    /// A curator checked proof the seller showed.
    Documented,
    /// A curator checked it directly.
    Verified,
}

/// Who checked a `documented` hop's proof, and when (`YYYY-MM-DD`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub by: String,
    pub on: String,
}

/// Which curator verified a hop directly, when (`YYYY-MM-DD`) and how.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub by: String,
    pub on: String,
    pub note: String,
}

/// The price shown on a listing, in the currency's smallest unit (cents).
/// It is only shown: Bogan has no checkout (BOGN-006).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Price {
    pub amount: u64,
    pub currency: String,
}

/// One party doing one thing in one place.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hop {
    pub stage: Stage,
    pub what: String,
    /// The person, workshop or company, or `unknown` when the seller
    /// doesn't know (never left out).
    pub who: String,
    #[serde(rename = "where")]
    pub place: String,
    pub evidence: Evidence,
    /// For a `documented` hop: a short description of the proof seen. The
    /// proof file itself is never committed (BOGN-007).
    pub proof: Option<String>,
    pub checked: Option<Check>,
    pub verified: Option<Verification>,
}

impl Hop {
    /// Whether the seller doesn't know who did this hop.
    #[must_use]
    pub fn is_unknown(&self) -> bool {
        self.who.trim().eq_ignore_ascii_case("unknown")
    }

    /// Whether a curator backed this hop (`documented` or `verified`).
    #[must_use]
    pub fn is_backed(&self) -> bool {
        self.evidence != Evidence::Declared
    }
}

/// One item and its chain, from `listings/<seller>/<id>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    pub id: String,
    pub seller: String,
    pub title: String,
    /// A sample listing, shown as an example and never as a real item.
    #[serde(default)]
    pub example: bool,
    pub price: Option<Price>,
    /// Where the buyer buys: a page the seller controls (BOGN-006).
    pub buy_url: String,
    /// Photo file names, next to the listing file.
    #[serde(default)]
    pub photos: Vec<String>,
    #[serde(rename = "hop", default)]
    pub hops: Vec<Hop>,
}

impl Listing {
    /// Read a listing from its TOML text.
    ///
    /// # Errors
    ///
    /// When the text isn't a listing: a missing or unknown field, or a stage
    /// or evidence level Bogan doesn't know.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.message().to_string())
    }
}

/// A seller, from `listings/<seller>/seller.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seller {
    pub id: String,
    /// The name shown on the seller's page.
    pub name: String,
    /// The town and region shown on the seller's page.
    pub town: String,
    /// A sample seller, never a real one.
    #[serde(default)]
    pub example: bool,
    /// The date (`YYYY-MM-DD`) the seller agreed to publish the names and
    /// places in their files (BOGN-011).
    pub consent_on: String,
}

impl Seller {
    /// Read a seller from its TOML text.
    ///
    /// # Errors
    ///
    /// When the text isn't a seller file.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.message().to_string())
    }
}
