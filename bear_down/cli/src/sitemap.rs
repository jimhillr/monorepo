//! `sitemap.xml` (WEB-105): every page the release writes, at its one
//! address, so search engines find the pages few others link to.

use std::fmt::Write as _;

use bear_down_core::names;
use bear_down_core::nav::Place;

use crate::page::SITE_URL;
use crate::prerender::escape;
use crate::rooting::Guide;

/// The whole file, with the page of each of `teams` the release wrote one
/// for (`team_pages.rs`). The guides, the app's other places, the standings,
/// injuries and stats pages change with each build, so they carry the
/// guide's date; the help and money pages change only when their words do,
/// which the build doesn't know, so they carry none. The pages of a single
/// week (`static_weeks.rs`) aren't here: the week bar of the page they
/// belong to links them all.
pub fn sitemap(guide: &Guide, teams: &[&str]) -> String {
    let lastmod = escape(guide.generated_at.get(..10).unwrap_or(&guide.generated_at));
    let mut text = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in built_each_time(teams) {
        let _ = write!(
            text,
            "  <url>\n    <loc>{SITE_URL}{path}</loc>\n    <lastmod>{lastmod}</lastmod>\n  </url>\n"
        );
    }
    for path in written_by_hand() {
        let _ = write!(text, "  <url>\n    <loc>{SITE_URL}{path}</loc>\n  </url>\n");
    }
    text + "</urlset>\n"
}

/// The addresses of the pages made from the build's data.
fn built_each_time(teams: &[&str]) -> impl Iterator<Item = String> {
    std::iter::once(Place::Picks.path())
        .chain(crate::places::places().map(Place::path))
        .chain([
            crate::standings::PATH,
            crate::matchups::PATH,
            crate::injuries::PATH,
            crate::stats::PATH,
        ])
        .map(str::to_string)
        .chain(teams.iter().map(|team| Place::Picks.href(Some(team))))
        .chain(names::ALL.map(|team| Place::Stats.href(Some(team))))
        .chain(names::ALL.map(|team| Place::Matchups.href(Some(team))))
}

/// The addresses of the pages whose words are in the repository.
fn written_by_hand() -> impl Iterator<Item = String> {
    crate::help::PAGES
        .iter()
        .map(crate::help::GuidePage::href)
        .chain(std::iter::once(crate::money::PATH.to_string()))
}

#[cfg(test)]
mod tests;
