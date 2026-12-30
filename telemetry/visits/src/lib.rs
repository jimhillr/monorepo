//! Counts a site's daily visitors and visits on its own server
//! ([README](../README.md)): no cookie, no ID, nothing kept in the browser
//! and nothing kept about any one visit.
//!
//! - [`page`] is the page's half: whether a load starts a visit.
//! - `count`, behind the feature of that name, is the server's.

pub mod page;

#[cfg(feature = "count")]
pub mod count;
