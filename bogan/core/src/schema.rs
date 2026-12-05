//! The listing and seller files, as the product brief proposes them
//! (`bogan/docs/plans/2026-11-product-brief.md`, "Supply-chain transparency
//! as data"). Parsing only: the rules a parsed file must also meet are in
//! [`crate::rules`].

use serde::Deserialize;

/// One item for sale and its chain: `listings/<seller>/<id>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    /// The file's name without `.toml`.
    pub id: String,
    /// The seller's folder name.
    pub seller: String,
    /// What the buyer sees as the item's name.
    pub title: String,
    /// `true` for the sample listings, which are not for sale.
    #[serde(default)]
    pub example: bool,
    /// The price, shown only: Bogan has no checkout (BOGN-006).
    pub price: Option<Price>,
    /// Where the buyer buys: a page the seller controls (BOGN-006).
    pub buy_url: Option<String>,
    /// Photo files in the seller's folder.
    #[serde(default)]
    pub photos: Vec<String>,
    /// The chain, from raw material to the buyer, in order.
    #[serde(default, rename = "hop")]
    pub hops: Vec<Hop>,
}

/// A price in the smallest unit of its currency (cents for USD).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Price {
    /// Amount in the currency's smallest unit.
    pub amount: u64,
    /// ISO 4217 code, such as `USD`.
    pub currency: String,
}

/// One party doing one thing in one place.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hop {
    /// What kind of step this is.
    pub stage: Stage,
    /// What was done.
    pub what: String,
    /// Who did it: a person, workshop or company, or `unknown`.
    pub who: String,
    /// Where it was done.
    #[serde(rename = "where")]
    pub place: String,
    /// How well the claim is backed (BOGN-003).
    pub evidence: Evidence,
    /// For a `documented` hop: what proof the curator saw. Never the file.
    pub proof: Option<String>,
    /// For a `documented` hop: who checked the proof, and when.
    pub checked: Option<Check>,
    /// For a `verified` hop: who checked the claim directly, when and how.
    pub verified: Option<Verification>,
}

/// The kind of step a hop is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    /// Raw material.
    Material,
    /// A part made elsewhere.
    Component,
    /// Making the item itself.
    Making,
    /// Finishing, such as oiling or dyeing.
    Finishing,
    /// Packing.
    Packing,
    /// Getting it to the buyer by carrier.
    Shipping,
    /// Handing it to the buyer, such as at a market stall.
    Selling,
}

impl Stage {
    /// `true` for a hop that reaches the buyer, which must end the chain.
    #[must_use]
    pub fn reaches_buyer(self) -> bool {
        matches!(self, Self::Shipping | Self::Selling)
    }
}

/// The three evidence levels, weakest first.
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

impl Evidence {
    /// The word a listing file uses for this level.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Declared => "declared",
            Self::Documented => "documented",
            Self::Verified => "verified",
        }
    }
}

/// Who checked a `documented` hop's proof, and on which date (`YYYY-MM-DD`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// The curator.
    pub by: String,
    /// The date, `YYYY-MM-DD`.
    pub on: String,
}

/// Who checked a `verified` hop directly, when and how.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    /// The curator.
    pub by: String,
    /// The date, `YYYY-MM-DD`.
    pub on: String,
    /// How it was checked, such as "Video call of the workshop".
    pub note: String,
}

/// A seller: `listings/<seller>/seller.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seller {
    /// The folder's name.
    pub id: String,
    /// The name shown on the seller's page.
    pub name: String,
    /// The town and region shown on the seller's page.
    #[serde(rename = "where")]
    pub place: String,
    /// `true` for the sample sellers, who are not real.
    #[serde(default)]
    pub example: bool,
    /// The date the seller agreed to publish the names and places in their
    /// files (BOGN-011), `YYYY-MM-DD`.
    pub consent_on: String,
}

/// Parses a listing file.
///
/// # Errors
///
/// The TOML error, which names the bad or missing field.
pub fn parse_listing(text: &str) -> Result<Listing, toml::de::Error> {
    toml::from_str(text)
}

/// Parses a seller file.
///
/// # Errors
///
/// The TOML error, which names the bad or missing field.
pub fn parse_seller(text: &str) -> Result<Seller, toml::de::Error> {
    toml::from_str(text)
}
