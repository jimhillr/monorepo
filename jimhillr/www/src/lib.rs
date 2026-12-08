//! The public jimhillr site (`www`): one page that sells every product,
//! with its icon, its stage and what's next, prerendered with Dioxus at
//! build time.
//!
//! - [`catalog`] reads each product's `docs/public.toml`, its plane and
//!   icon, and the sponsor portal's app list.
//! - [`pages`] holds the Dioxus components and renders whole documents.
//! - [`site`] writes every file the Pages project serves.

pub mod catalog;
pub mod pages;
pub mod site;

/// The production origin every canonical URL, sitemap entry and Open Graph
/// tag uses. It moves to `https://www.jimhillr.com` with the DNS move
/// (`jimhillr/issues/www-serve-www-jimhillr-com.md`).
pub const SITE_URL: &str = "https://jimhillr-www.pages.dev";

/// The site's name, used in titles and `llms.txt`.
pub const SITE_NAME: &str = "jimhillr";

/// The sponsor portal (the `sponsor` Worker). It moves to
/// `https://sponsor.jimhillr.com` once that is routed
/// (`sponsor/issues/custom-domain.md`).
pub const SPONSOR_URL: &str = "https://jimhillr-sponsor.jim-hill-r.workers.dev";
