//! Bogan's listing schema: the listing and seller files, the rules a listing
//! must meet before it is published, and its transparency summary. The
//! requirements are in `bogan/docs/requirements.md` and the design in
//! `bogan/docs/plans/2026-11-product-brief.md`.

pub mod folder;
pub mod rules;
pub mod schema;
pub mod summary;

pub use folder::check_listings;
pub use rules::{Problem, check_listing};
pub use schema::{Evidence, Hop, Listing, Seller, Stage, parse_listing, parse_seller};
pub use summary::Summary;
