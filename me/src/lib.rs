//! Jim Hill's personal site (`me`): Markdown content in `content/`,
//! rendered to static HTML with Dioxus at build time.
//!
//! - [`content`] reads the Markdown files.
//! - [`pages`] holds the Dioxus components and renders whole documents.
//! - [`site`] writes every file the Pages project serves.

pub mod apps;
pub mod content;
pub mod favicon;
pub mod pages;
pub mod site;

/// The production origin every canonical URL, sitemap entry and Open Graph
/// tag uses. It moves to `https://jimhillr.com` with the DNS move
/// (`me/issues/serve-jimhillr-com.md`).
pub const SITE_URL: &str = "https://jimhillr-me.pages.dev";

/// The site's name, used in titles and `llms.txt`.
pub const SITE_NAME: &str = "Jim Hill";

/// The sponsorship portal (the `sponsor` Worker). It moves to
/// `https://sponsor.jimhillr.com` once that is routed
/// (`sponsor/issues/custom-domain.md`).
pub const SPONSOR_URL: &str = "https://jimhillr-sponsor.jim-hill-r.workers.dev";
