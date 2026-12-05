//! Bogan's listing schema and the rules a listing must pass before it is
//! published (`docs/requirements.md`, prefix `BOGN`).
//!
//! - [`listing`]: the listing and seller files, read from TOML,
//! - [`rules`]: the chain rules (a named maker, no hidden hops, backed
//!   evidence, a buy link),
//! - [`summary`]: the transparency summary,
//! - [`catalog`]: every seller folder in `listings/`, with the rule that
//!   it holds no proof files.

pub mod catalog;
pub mod listing;
pub mod rules;
pub mod summary;

pub use catalog::{FileProblem, SellerListings, load};
pub use listing::{Evidence, Hop, Listing, Seller, Stage};
pub use rules::{Problem, check_listing, check_seller};
pub use summary::Summary;
