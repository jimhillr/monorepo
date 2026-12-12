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

/// Parts of the site that are built but not yet released, each off on the
/// public build. `--preview on` builds them all, to check locally. Until
/// edge flags turn them on at request time for Jim alone
/// (standards decision 0018, amendment of 2026-12-12), a part is released
/// by turning it on in [`Features::PUBLIC`].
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
