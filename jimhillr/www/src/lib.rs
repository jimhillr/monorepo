//! The public jimhillr site (`www`): one page that sells every product,
//! with its icon, its stage and what's next, prerendered with Dioxus at
//! build time.
//!
//! - [`catalog`] reads each product's `docs/public.toml`, its plane and
//!   icon, and the sponsor portal's app list.
//! - [`pages`] holds the Dioxus components and renders whole documents.
//! - [`site`] writes every file the edge Worker serves as static assets
//!   (`../www_worker`, the `jimhillr-www` Worker).

pub mod catalog;
pub mod pages;
pub mod site;

/// The production origin every canonical URL, sitemap entry and Open Graph
/// tag uses.
pub const SITE_URL: &str = "https://www.jimhillr.com";

/// The site's name, used in titles and `llms.txt`.
pub const SITE_NAME: &str = "jimhillr";

/// The sponsor portal (the `sponsor` Worker). It moves to
/// `https://sponsor.jimhillr.com` once that is routed
/// (`sponsor/issues/custom-domain.md`).
pub const SPONSOR_URL: &str = "https://jimhillr-sponsor.jim-hill-r.workers.dev";

/// Unreleased parts of the site's text files (`index.md`, `llms.txt`),
/// each off in the public build; `--preview on` builds them all, to check
/// locally. The HTML pages don't use this: they always carry every
/// unreleased part, marked `data-flag="<key>"`, and the edge Worker
/// (`../www_worker`) decides at request time who sees it (standards decision
/// 0018, amendment of 2026-12-12). Text files can't be flagged that way,
/// so a part is released in them by turning it on in [`Features::PUBLIC`]
/// when its flag goes `on`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Features {
    /// Sponsor buttons and links. Off until the sponsor portal takes live
    /// payments (`sponsor/docs/live-readiness.md`).
    pub sponsor: bool,
}

impl Features {
    /// What the public build shows.
    pub const PUBLIC: Self = Self { sponsor: false };
    /// A preview build: everything built.
    pub const PREVIEW: Self = Self { sponsor: true };
}
