//! What every static page shares (decision 0021): the app's masthead with
//! the site's name and the one menu (`bear_down_core::nav`), and a short
//! footer, around the page's own body, in the app's look (part 5). The
//! standings, matchups, injuries, stats, help and money pages are written at build
//! time and read with JavaScript off, so this is plain HTML.
//!
//! The look comes from `/pages.css` (`crate::money::stylesheet`), which
//! imports the stylesheets `dx bundle` wrote for the app (its own sheet, the
//! design system's fonts, tokens and base, and Bear Down's theme) and adds
//! the static pages' own rules. `/pages.js` is the design system's head
//! script (`design_system/js/theme.js`) as a file, so the CSP still needs
//! no inline script: it applies the fan's saved light or dark choice before
//! first paint, and wires the masthead's toggle. With script off the
//! toggle stays hidden and the pages follow the device.

use bear_down_core::BEARS;
use bear_down_core::names::{name, nickname};
use bear_down_core::nav::{self, Place};
use design_system_copyright::{html, this_year};
use design_system_icons::{IconName, svg};

use crate::prerender::escape;

/// Where [`script`] is served (same origin, for the strict CSP).
pub const SCRIPT_PATH: &str = "/pages.js";

/// The design system's head script: applies the saved theme choice and
/// exposes `window.dsTheme`.
const THEME_JS: &str = include_str!("../../../design_system/js/theme.js");

/// The static pages' own script, after [`THEME_JS`]: shows the scheme
/// toggle and flips light and dark as the app's `SchemeToggle` does, and
/// opens the `<details>` the address names (`/injuries#chi`) on load and
/// when the address changes. Browsers that open a closed `<details>` for
/// its fragment do that with script off too. It also measures the masthead,
/// so nothing the browser scrolls to stops under it.
const PAGES_JS: &str = r#"
(function () {
  var root = document.documentElement;
  function dark() {
    var s = root.getAttribute("data-scheme");
    if (s === "light" || s === "dark") return s === "dark";
    return !!(window.matchMedia && window.matchMedia("(prefers-color-scheme: dark)").matches);
  }
  function face(button) {
    var d = dark();
    button.querySelector(".to-dark").hidden = d;
    button.querySelector(".to-light").hidden = !d;
    button.setAttribute("aria-label", d ? "Switch to light mode" : "Switch to dark mode");
  }
  function openTarget() {
    var id = decodeURIComponent(window.location.hash.slice(1));
    var target = id && document.getElementById(id);
    var details = target && target.closest("details");
    if (details) {
      details.open = true;
      target.scrollIntoView();
    }
  }
  // Keeps what the browser scrolls to out from under the sticky masthead, as
  // the app's keep_clear_of_masthead does.
  function keepClear() {
    var bar = document.querySelector(".ds-masthead");
    if (!bar) return;
    function measure() {
      root.style.scrollPaddingTop = Math.ceil(bar.getBoundingClientRect().height) + 8 + "px";
    }
    measure();
    if (window.ResizeObserver) new ResizeObserver(measure).observe(bar);
  }
  document.addEventListener("DOMContentLoaded", function () {
    keepClear();
    var button = document.querySelector("button.ds-scheme-toggle");
    if (button && window.dsTheme) {
      face(button);
      button.hidden = false;
      button.addEventListener("click", function () {
        var choice = window.dsTheme.get();
        choice.scheme = dark() ? "light" : "dark";
        window.dsTheme.set(choice);
        face(button);
      });
    }
    openTarget();
  });
  window.addEventListener("hashchange", openTarget);
})();
"#;

/// The week bar's picker (BEAR-025), after [`FAN_TEAM_JS`].
const WEEK_BAR_JS: &str = include_str!("week_bar.js");

/// Keeps the team in the address (`/standings?team=DET`) on the page's
/// links, after [`PAGES_JS`]. A file, so the browser test runs the same one.
const FAN_TEAM_JS: &str = include_str!("fan_team.js");

/// Says the page opened, so the live Worker counts it as it counts the app's
/// pages (decision 0023). Bear Down's own, not the design system's.
const VISITS_JS: &str = include_str!("visits.js");

/// `/pages.js`: [`THEME_JS`], [`PAGES_JS`], [`FAN_TEAM_JS`],
/// [`WEEK_BAR_JS`], then [`VISITS_JS`].
pub fn script() -> String {
    format!("{THEME_JS}{PAGES_JS}{FAN_TEAM_JS}{WEEK_BAR_JS}{VISITS_JS}")
}

/// The static pages' own rules, after the app's stylesheets in
/// `/pages.css`: the page column, headings, tables in the look of the
/// app's calibration tables, and the injuries page's folded games. Every
/// value falls back to a system color or a plain size, so a page whose
/// bundle wasn't found (a local build without `dx bundle`) still reads.
pub const STYLES: &str = "\
:root { color-scheme: light dark; }
body { background: var(--ds-color-bg, Canvas); color: var(--ds-color-text, CanvasText); font-family: var(--ds-font-body, system-ui, sans-serif); line-height: var(--ds-leading-body, 1.5); margin: 0; }
.static-page main { max-width: var(--page-width, 820px); }
.static-page main h1 { font-family: var(--ds-font-display, inherit); font-size: var(--ds-text-2xl, 1.75rem); letter-spacing: var(--ds-tracking-display, 0); line-height: var(--ds-leading-heading, 1.2); margin: var(--ds-space-2, 0.5rem) 0 var(--ds-space-3, 0.75rem); text-transform: uppercase; }
.static-page main h2 { font-size: var(--ds-text-lg, 1.25rem); margin: var(--ds-space-6, 2rem) 0 var(--ds-space-2, 0.5rem); }
.static-page main h3 { font-size: var(--ds-text-md, 1.05rem); margin: var(--ds-space-4, 1rem) 0 var(--ds-space-2, 0.5rem); }
.static-page main p, .static-page main li { max-width: 68ch; }
.static-page main p { margin: 0 0 var(--ds-space-3, 0.75rem); }
.static-page main ol, .static-page main ul { padding-left: 1.5em; }
.static-page main li + li { margin-top: var(--ds-space-1, 0.25rem); }
.static-page main a { color: var(--ds-color-accent, LinkText); }
.static-page .source, .static-page .ties, .static-page .position { color: var(--ds-color-text-muted, GrayText); font-size: var(--ds-text-sm, 0.9rem); }
.static-page .behind { border-left: 3px solid var(--ds-color-warning, var(--ds-color-accent, GrayText)); padding-left: var(--ds-space-3, 0.75rem); }
.static-page main a.week-step { color: var(--ds-color-text, CanvasText); text-decoration: none; }
.static-page .week-note { border-left: 3px solid var(--ds-color-border-strong, GrayText); padding-left: var(--ds-space-3, 0.75rem); }
.table-wrap { margin: var(--ds-space-3, 0.75rem) 0; max-width: 100%; overflow-x: auto; }
.static-page table { border-collapse: collapse; font-size: var(--ds-text-sm, 0.9rem); font-variant-numeric: tabular-nums; }
.static-page caption { caption-side: top; color: var(--ds-color-text-muted, GrayText); padding-bottom: var(--ds-space-2, 0.5rem); text-align: left; }
.static-page th, .static-page td { border-bottom: var(--ds-border-width, 1px) solid var(--ds-color-border, GrayText); padding: var(--ds-space-1, 0.25rem) var(--ds-space-3, 0.75rem); text-align: left; vertical-align: top; }
.static-page thead th { font-weight: var(--ds-weight-strong, 700); vertical-align: bottom; }
.static-page tbody th { font-weight: var(--ds-weight-strong, 700); }
.static-page td.ds-num, .static-page th.ds-num { text-align: right; white-space: nowrap; }
.static-page code { font-family: var(--ds-font-mono, monospace); font-size: 0.9em; overflow-wrap: anywhere; }
.static-page main .team-links { columns: 2 12rem; list-style: none; padding: 0; }
.static-page main .team-links li { margin: 0 0 var(--ds-space-1, 0.25rem); }
.report-game { background: var(--ds-color-surface, Canvas); border: var(--ds-border-width, 1px) solid var(--ds-color-border, GrayText); border-radius: var(--ds-radius-md, 8px); margin: var(--ds-space-2, 0.5rem) 0; }
.report-game > summary { align-items: baseline; cursor: pointer; display: flex; flex-wrap: wrap; gap: 0 var(--ds-space-3, 0.75rem); min-height: max(var(--ds-target-min, 44px), 44px); padding: var(--ds-space-2, 0.5rem) var(--ds-space-4, 1rem); }
.report-game > summary h2, .report-game > summary h3 { display: inline; font-size: var(--ds-text-md, 1.05rem); margin: 0; }
.seeding { border-top: var(--ds-border-width, 1px) solid var(--ds-color-border, GrayText); }
.seeding > summary { align-items: center; cursor: pointer; display: flex; font-weight: var(--ds-weight-strong, 700); min-height: max(var(--ds-target-min, 44px), 44px); }
.seeding > summary .when { color: var(--ds-color-text-muted, GrayText); font-size: var(--ds-text-sm, 0.9rem); font-weight: var(--ds-weight-regular, 400); margin-left: var(--ds-space-1, 0.25rem); }
.seeding > summary::-webkit-details-marker { display: none; }
.seeding > summary::before { border-bottom: 2px solid currentColor; border-right: 2px solid currentColor; content: \"\"; flex: none; height: 0.4em; margin-right: var(--ds-space-2, 0.5rem); transform: rotate(-45deg); width: 0.4em; }
.seeding[open] > summary::before { transform: rotate(45deg); }
.report-game > summary .when { color: var(--ds-color-text-muted, GrayText); font-size: var(--ds-text-sm, 0.9rem); }
.report-game > summary::-webkit-details-marker { display: none; }
.report-game > summary::before { align-self: center; border-bottom: 2px solid currentColor; border-right: 2px solid currentColor; content: \"\"; height: 0.45em; transform: rotate(-45deg); width: 0.45em; }
.report-game[open] > summary::before { transform: rotate(45deg); }
.report-game[open] > summary { border-bottom: var(--ds-border-width, 1px) solid var(--ds-color-border, GrayText); }
.report-body > span[id] { display: block; scroll-margin-top: 4rem; }
.report-body { padding: 0 var(--ds-space-3, 0.75rem) var(--ds-space-3, 0.75rem); }
.report-body th, .report-body td { padding: var(--ds-space-1, 0.25rem) var(--ds-space-2, 0.5rem); }
.static-page [hidden] { display: none !important; }
.team-pill { align-items: center; color: var(--ds-color-text, CanvasText); text-decoration: none; }
.team-pill::after { content: none !important; }
.ds-masthead .brand a { text-decoration: none; }
.site-foot { border-top: var(--ds-border-width, 1px) solid var(--ds-color-border, GrayText); margin: var(--ds-space-6, 2rem) auto 0; max-width: var(--page-width, 820px); padding: var(--ds-space-4, 1rem); }
.site-foot a { color: var(--ds-color-text-muted, LinkText); }
.guide-contents, .guide-sections { background: var(--ds-color-surface, Canvas); border: var(--ds-border-width, 1px) solid var(--ds-color-border, GrayText); border-radius: var(--ds-radius-md, 8px); margin: var(--ds-space-3, 0.75rem) 0; padding: var(--ds-space-1, 0.25rem) var(--ds-space-4, 1rem); }
.static-page .guide-contents p { font-weight: var(--ds-weight-strong, 700); margin: var(--ds-space-2, 0.5rem) 0 0; }
.static-page .guide-contents ul { display: flex; flex-wrap: wrap; gap: 0 var(--ds-space-4, 1rem); list-style: none; margin: 0; padding: 0; }
.static-page .guide-contents li + li { margin-top: 0; }
.guide-sections summary { cursor: pointer; font-weight: var(--ds-weight-strong, 700); padding: var(--ds-space-3, 0.75rem) 0; }
.static-page .guide-sections ul { margin: 0 0 var(--ds-space-2, 0.5rem); }
.guide-contents a, .guide-sections a { align-items: center; display: inline-flex; min-height: max(var(--ds-target-min, 44px), 44px); }
.guide-contents a[aria-current=\"page\"] { font-weight: var(--ds-weight-strong, 700); }
.static-page main img { border: var(--ds-border-width, 1px) solid var(--ds-color-border, GrayText); border-radius: var(--ds-radius-md, 8px); display: block; height: auto; margin: var(--ds-space-3, 0.75rem) 0; max-width: min(100%, 20rem); }
";

/// The top of a static page, drawn as the app draws its masthead: the
/// team (when the page is about one) where the app's team picker is, a
/// link to its picks; the site's name, linking home; the menu with
/// `current` marked; and the light or dark toggle, hidden until
/// `/pages.js` runs. `team` is the team the page is about, if any, and
/// `week` the picked one ("2026-15"), so the menu's links keep them.
pub fn header(current: Option<Place>, team: Option<&str>, week: Option<&str>) -> String {
    let pill = team.map_or_else(String::new, |team| {
        format!(
            "<a class=\"team-picker team-pill\" href=\"{href}\" aria-label=\"The {nick}' picks\"><span class=\"team-monogram\" aria-hidden=\"true\">{abbr}</span>{full}</a>\n",
            href = Place::Picks.href(Some(team)),
            nick = escape(nickname(team)),
            abbr = escape(team),
            full = escape(name(team)),
        )
    });
    format!(
        "<header class=\"ds-masthead\"><div class=\"masthead-inner\">\n{pill}<p class=\"brand\"><a class=\"ds-display brand-wordmark\" href=\"{home}\">Bear Down</a></p>\n{menu}\n<div class=\"masthead-actions\"><button type=\"button\" class=\"ds-scheme-toggle\" hidden><span class=\"to-dark\">{moon}Dark</span><span class=\"to-light\" hidden>{sun}Light</span></button></div>\n</div></header>\n",
        home = Place::Picks.href(team),
        menu = nav::html(current, team, week),
        moon = icon(IconName::Moon),
        sun = icon(IconName::Sun),
    )
}

/// The design system's icon, inline. HTML needs no SVG namespace, and
/// without it the page holds no address off the site.
pub(crate) fn icon(name: IconName) -> String {
    svg(name, None).replace(" xmlns=\"http://www.w3.org/2000/svg\"", "")
}

/// The bottom of a static page: the app footer's own links, keeping
/// `team` as the menu does, and the copyright line with the year of the
/// build.
pub fn footer(team: Option<&str>) -> String {
    format!(
        "<footer class=\"site-foot\"><a href=\"{help}\">Help</a> · <a href=\"{privacy}\">Privacy</a> · <a href=\"{money}\">Where the money goes</a> · {copyright}</footer>\n",
        help = nav::keep_team(crate::help::PATH, team),
        privacy = nav::keep_team(&format!("{}#privacy", crate::help::PATH), team),
        money = nav::keep_team(crate::money::PATH, team),
        copyright = html(this_year()),
    )
}

/// The `<html>` attributes that pick the look: Bear Down's theme, and the
/// team's colors when the page is about a team other than the Bears (as
/// the app's `data-variant`, web/src/teams.rs).
fn html_attributes(team: Option<&str>) -> String {
    let variant = team
        .filter(|team| *team != BEARS)
        .map_or_else(String::new, |team| {
            format!(" data-variant=\"{}\"", escape(&team.to_ascii_lowercase()))
        });
    format!(
        "lang=\"en-US\" data-theme=\"bears\" data-ds-default=\"bears\" data-ds-themes=\"bears\"{variant}"
    )
}

/// What a page says: its title, and what goes in `<main>`.
pub struct Content {
    /// Plain words with nothing to escape.
    pub title: String,
    /// HTML with no script and no link off the site.
    pub body: String,
}

impl Content {
    /// The body the live Worker hands an open page, with the week `bar` as
    /// it is now. The Worker takes only a page that starts with its heading
    /// (`only_words` in `live/src/injuries.rs`), so the bar goes last and
    /// `/newer.js` moves it to the top.
    pub fn with_bar(self, bar: &str) -> String {
        self.body + bar
    }
}

/// Swaps in newer content than the page built at `built_at` when the live
/// Worker has some at `from` (`web/public/newer.js`, a file for the CSP's
/// `script-src 'self'`). With script off, or no answer, the page stays as
/// it was built. An empty `built_at` takes any.
pub fn newer_script(from: &str, built_at: &str) -> String {
    format!(
        "<script src=\"/newer.js\" data-from=\"{from}\" data-built-at=\"{built_at}\" defer></script>\n"
    )
}

/// A whole static page around `body`, served at `path` (`/standings`,
/// without a team). `title` and `description` are HTML, already escaped.
pub fn page(
    path: &str,
    current: Option<Place>,
    team: Option<&str>,
    title: &str,
    description: &str,
    body: &str,
) -> String {
    week_page(path, current, team, None, title, description, body)
}

/// [`page`] for the picked `week` ("2026-15"), which its menu keeps. `path`
/// is the page's one address: its own for a played week, and the latest's
/// for a week whose page shows that.
pub fn week_page(
    path: &str,
    current: Option<Place>,
    team: Option<&str>,
    week: Option<&str>,
    title: &str,
    description: &str,
    body: &str,
) -> String {
    format!(
        "<!DOCTYPE html>
<html {}>
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>{title} · Bear Down</title>
<meta name=\"description\" content=\"{description}\">
{}<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">
<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">
<script src=\"{SCRIPT_PATH}\"></script>
<link rel=\"stylesheet\" href=\"{}\">
</head>
<body class=\"static-page\">
<a class=\"skip-link\" href=\"#content\">Skip to content</a>
{}<main id=\"content\" tabindex=\"-1\">
{body}</main>
{}</body>
</html>
",
        html_attributes(team),
        crate::head::tags(path, title, description),
        crate::money::STYLESHEET_PATH,
        header(current, team, week),
        footer(team),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_the_name_the_menu_and_the_footer() {
        let html = page(
            "/standings",
            Some(Place::Standings),
            None,
            "T",
            "D",
            "<h1>T</h1>\n",
        );
        assert!(html.contains("<a class=\"ds-display brand-wordmark\" href=\"/\">Bear Down</a>"));
        assert!(html.contains("<a href=\"/standings\" aria-current=\"page\">Standings</a>"));
        assert!(html.contains("<a href=\"/how-it-works\">How it works</a>"));
        assert!(html.contains("<a href=\"/help#privacy\">Privacy</a>"));
        // Whose it is, with this year (COPY-101).
        let copyright = design_system_copyright::html(design_system_copyright::this_year());
        assert!(html.contains(&format!("{copyright}</footer>")));
        assert!(html.contains("<title>T · Bear Down</title>"));
        // Tab's first stop, and where it goes (WCAG 2.4.1).
        assert!(html.contains("<body class=\"static-page\">\n<a class=\"skip-link\" href=\"#content\">Skip to content</a>\n<header"));
        assert!(html.contains("<main id=\"content\" tabindex=\"-1\">"));
        // The app's masthead, in Bear Down's theme, with no team's colors.
        assert!(html.contains("<header class=\"ds-masthead\"><div class=\"masthead-inner\">"));
        assert!(html.contains("data-theme=\"bears\""));
        assert!(!html.contains("data-variant"));
        assert!(!html.contains("team-monogram"));
        // Nothing off the site, and script only as a file of the site's
        // own (WEB-201, the CSP's script-src 'self').
        assert!(!crate::head::without_own_addresses(&html).contains("http"));
        assert_eq!(html.matches("<script src=").count(), 1);
        assert!(html.contains("<script src=\"/pages.js\"></script>"));
        // The toggle needs the script, so it starts hidden.
        assert!(html.contains("<button type=\"button\" class=\"ds-scheme-toggle\" hidden>"));
    }

    #[test]
    fn a_teams_page_keeps_the_team_in_the_menu_and_its_colors() {
        let html = header(Some(Place::Stats), Some("DET"), None);
        assert!(html.contains("<a class=\"ds-display brand-wordmark\" href=\"/teams/DET\">"));
        assert!(html.contains("<a href=\"/stats/DET\" aria-current=\"page\">Stats</a>"));
        assert!(html.contains("<a href=\"/injuries?team=DET#det\">Injuries</a>"));
        assert!(html.contains("<a href=\"/standings?team=DET\">Standings</a>"));
        assert!(html.contains(
            "<span class=\"team-monogram\" aria-hidden=\"true\">DET</span>Detroit Lions</a>"
        ));
        let html = page("/stats/DET", Some(Place::Stats), Some("DET"), "T", "D", "");
        assert!(html.contains("data-variant=\"det\""));
        assert!(html.contains("<a href=\"/help?team=DET#privacy\">Privacy</a>"));
        assert!(html.contains("<a href=\"/money?team=DET\">"));
        // The Bears' colors are the theme itself.
        let html = page("/stats/CHI", Some(Place::Stats), Some("CHI"), "T", "D", "");
        assert!(!html.contains("data-variant"));
        assert!(html.contains("href=\"/\" aria-label=\"The Bears' picks\""));
    }

    #[test]
    fn the_script_is_the_design_systems_then_the_pages() {
        let js = script();
        assert!(js.contains("window.dsTheme"));
        assert!(js.contains("\"ds-theme\""));
        assert!(js.contains("details.open = true"));
        // Sends only that the page opened, and only to the site itself.
        assert_eq!(js.matches("fetch(").count(), 1);
        assert!(VISITS_JS.contains("fetch(\"/api/visit\", {"));
        for banned in ["XMLHttpRequest", "sendBeacon", "http"] {
            assert!(!js.contains(banned), "{banned}");
        }
    }

    /// `/pages.js` counts a visit by the app's rules: the same answer to
    /// the privacy question, for as long, and the same half hour away. What
    /// it sends is tests/visits.spec.ts.
    #[test]
    fn the_script_counts_visits_as_the_app_does() {
        let feedback = include_str!("../../web/src/feedback.rs");
        let consent = include_str!("../../../design_system/dioxus/src/consent.rs");
        let visits = include_str!("../../web/src/visits.rs");
        for (name, source, theirs, ours) in [
            (
                "CONSENT_HASH",
                feedback,
                "pub const CONSENT_HASH: &str = \"",
                "var CONSENT_HASH = \"",
            ),
            (
                "CONSENT_KEY",
                consent,
                "pub const CONSENT_KEY: &str = \"",
                "var key = \"",
            ),
            (
                "a yes, in days",
                consent,
                "pub const CONSENT_LIFETIME_MS: f64 = ",
                "var YES_DAYS = ",
            ),
            (
                "a no, in days",
                consent,
                "pub const REFUSAL_LIFETIME_MS: f64 = ",
                "var REFUSAL_DAYS = ",
            ),
            (
                "minutes away",
                visits,
                "const AWAY_MS: f64 = ",
                "var AWAY_MS = ",
            ),
        ] {
            let value = |text: &'static str, before: &str| {
                text.split_once(before)
                    .and_then(|(_, rest)| rest.split(['"', '.', ' ', ';']).next())
            };
            assert!(value(source, theirs).is_some(), "{name}");
            assert_eq!(value(source, theirs), value(VISITS_JS, ours), "{name}");
        }
        assert!(visits.contains("pub const VISIT_PATH: &str = \"/api/visit\";"));
        assert!(!VISITS_JS.contains("setItem"));
        assert!(!VISITS_JS.contains("cookie"));
    }

    /// `/pages.js` puts the address's team back into the links by the
    /// rules `Place::href` writes them with, for the same 32 teams, and
    /// stores nothing. What it does in a page is tests/menu.spec.ts.
    #[test]
    fn the_script_keeps_the_team_as_the_menu_does() {
        let teams = bear_down_core::names::ALL.join(" ");
        assert!(FAN_TEAM_JS.contains(&format!("var TEAMS = \"{teams}\";")));
        assert!(!FAN_TEAM_JS.contains("localStorage"));
        assert!(!FAN_TEAM_JS.contains("cookie"));
        // The addresses the script names, should a place ever move.
        assert_eq!(Place::Stats.path(), "/stats");
        assert_eq!(Place::Injuries.path(), "/injuries");
        assert_eq!(nav::team_path("DET"), "/teams/DET");
        assert_eq!(nav::team_path(BEARS), "/");
        assert!(script().contains(FAN_TEAM_JS));
    }
}
