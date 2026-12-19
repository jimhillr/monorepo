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
/// tag uses: the site's custom domain on the jimhillr.com zone
/// (infra/src/stacks/zones.rs). jimhillr-me.pages.dev serves the same
/// deployment, and its pages name this origin as canonical (WEB-103).
pub const SITE_URL: &str = "https://me.jimhillr.com";

/// The site's name, used in titles and `llms.txt`.
pub const SITE_NAME: &str = "Jim Hill";

/// The sponsorship portal (the `sponsor` Worker). It moves to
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
