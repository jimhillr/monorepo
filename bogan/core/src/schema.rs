//! The shape of Bogan's listing and seller files, as the
//! [product brief](../../docs/plans/2026-11-product-brief.md) proposes them.
//!
//! Parsing only checks the shape (known fields, known stages and evidence
//! levels). What makes a listing honest is checked in [`crate::rules`].

use std::fmt;

use serde::Deserialize;

/// One item for sale and the chain of hops that brought it to the buyer:
/// `listings/<seller>/<id>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    /// Kebab-case, the same as the file name; `example-` for a sample.
    pub id: String,
    /// The seller's id, the same as the listing's folder name.
    pub seller: String,
    pub title: String,
    /// A sample listing, shown as an example and never as a real item.
    #[serde(default)]
    pub example: bool,
    /// Shown only: Bogan has no checkout (BOGN-006).
    pub price: Price,
    /// The page the seller controls where a buyer buys the item.
    pub buy_url: String,
    /// Photo file names in the listing's folder.
    #[serde(default)]
    pub photos: Vec<String>,
    /// The chain, from raw material to the buyer, in order.
    #[serde(rename = "hop", default)]
    pub hops: Vec<Hop>,
}

/// A price in the currency's smallest unit (cents for USD).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Price {
    pub amount: u64,
    /// ISO 4217 code, such as `USD`.
    pub currency: String,
}

/// One party doing one thing in one place.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hop {
    pub stage: Stage,
    pub what: String,
    /// The person or business, or `unknown` when the seller doesn't know.
    pub who: String,
    /// The place, or `unknown`.
    #[serde(rename = "where")]
    pub place: String,
    pub evidence: Evidence,
    /// What proof a curator saw for a `documented` hop. Never the file.
    pub proof: Option<String>,
    /// Who checked the proof of a `documented` hop, and when.
    pub checked: Option<Check>,
    /// Who checked a `verified` hop directly, when and how.
    pub verified: Option<Verification>,
}

impl Hop {
    /// Whether the seller doesn't know who did this hop.
    pub fn is_unknown(&self) -> bool {
        is_unknown(&self.who)
    }
}

/// Whether a `who` or `where` is the word `unknown`.
pub(crate) fn is_unknown(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case("unknown")
}

/// What a hop does, from raw material to the buyer.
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
    /// Whether this stage hands the item to the buyer, so a chain may end
    /// with it (BOGN-002).
    pub fn reaches_buyer(self) -> bool {
        matches!(self, Self::Shipping | Self::Selling)
    }
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Material => "material",
            Self::Component => "component",
            Self::Making => "making",
            Self::Finishing => "finishing",
            Self::Packing => "packing",
            Self::Shipping => "shipping",
            Self::Selling => "selling",
        })
    }
}

/// How well a hop's claim is backed (BOGN-003).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Evidence {
    /// The seller says so.
    Declared,
    /// A curator checked proof the seller showed.
    Documented,
    /// A curator checked it directly.
    Verified,
}

impl fmt::Display for Evidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Declared => "declared",
            Self::Documented => "documented",
            Self::Verified => "verified",
        })
    }
}

/// A curator's check of proof: `checked = { by, on }`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub by: String,
    /// `YYYY-MM-DD`.
    pub on: String,
}

/// A curator's direct check: `verified = { by, on, note }`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    pub by: String,
    /// `YYYY-MM-DD`.
    pub on: String,
    /// How it was checked, such as a video call of the workshop.
    pub note: String,
}

/// A seller: `listings/<id>/seller.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seller {
    /// Kebab-case, the same as the folder name; `example-` for a sample.
    pub id: String,
    pub name: String,
    /// The town and region published with the seller's consent.
    #[serde(rename = "where")]
    pub place: String,
    /// The seller's own site, if any.
    pub url: Option<String>,
    /// A sample seller, shown as an example and never as a real one.
    #[serde(default)]
    pub example: bool,
    /// When the seller agreed to publish the names and places shown
    /// (BOGN-011). Every real seller needs it.
    pub consent: Option<Consent>,
}

/// A seller's consent to publish their names and places.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consent {
    /// `YYYY-MM-DD`.
    pub on: String,
}

/// Parses a listing file.
///
/// # Errors
///
/// When the text isn't TOML of the listing's shape: an unknown field, a
/// missing one, or an unknown stage or evidence level.
pub fn parse_listing(text: &str) -> Result<Listing, toml::de::Error> {
    toml::from_str(text)
}

/// Parses a `seller.toml` file.
///
/// # Errors
///
/// When the text isn't TOML of the seller's shape.
pub fn parse_seller(text: &str) -> Result<Seller, toml::de::Error> {
    toml::from_str(text)
}
