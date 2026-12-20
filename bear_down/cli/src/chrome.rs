//! What every static page shares (decision 0021): the site's name, the one
//! menu (`bear_down_core::nav`) and a short footer, around the page's own
//! body. The standings, injuries, stats, help and money pages are written
//! at build time and read with JavaScript off, so this is plain HTML.

use bear_down_core::nav::{self, Place};

/// The styles for [`header`] and [`footer`], added to the design system's
/// static-page stylesheet (`pages.css`): system colors only, like it.
pub const STYLES: &str = "\
.site-head { border-bottom: 1px solid GrayText; }
.site-brand { color: CanvasText; display: block; font-size: 1.25rem; font-weight: 800; letter-spacing: 0.02em; margin: 0 auto; max-width: 44rem; padding: 0.75rem 1rem 0.25rem; text-decoration: none; text-transform: uppercase; }
.site-nav ul { display: flex; gap: 0.25rem; list-style: none; margin: 0 auto; max-width: 44rem; overflow-x: auto; padding: 0 0.5rem; scrollbar-width: none; }
.site-nav a { align-items: center; border-bottom: 3px solid transparent; border-top: 3px solid transparent; color: CanvasText; display: inline-flex; font-size: 0.9rem; font-weight: 600; min-height: 44px; padding: 0 0.5rem; text-decoration: none; white-space: nowrap; }
.site-nav a[aria-current=\"page\"] { border-bottom-color: LinkText; }
.site-foot { border-top: 1px solid GrayText; font-size: 0.9rem; margin: 0 auto; max-width: 44rem; padding: 1rem; }
";

/// The top of a static page: the site's name, linking home, and the menu
/// with `current` marked. `team` is the team the page is about, if any,
/// so the menu's links keep it.
pub fn header(current: Option<Place>, team: Option<&str>) -> String {
    format!(
        "<header class=\"site-head\">\n<a class=\"site-brand\" href=\"{}\">Bear Down</a>\n{}\n</header>\n",
        Place::Picks.href(team),
        nav::html(current, team)
    )
}

/// The bottom of a static page: the app footer's own links.
pub fn footer() -> String {
    format!(
        "<footer class=\"site-foot\"><a href=\"{help}\">Help</a> · <a href=\"{help}#privacy\">Privacy</a> · <a href=\"{money}\">Where the money goes</a></footer>\n",
        help = crate::help::PATH,
        money = crate::money::PATH,
    )
}

/// A whole static page around `body`.
pub fn page(
    current: Option<Place>,
    team: Option<&str>,
    title: &str,
    description: &str,
    body: &str,
) -> String {
    format!(
        "<!DOCTYPE html>
<html lang=\"en-US\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>{title} · Bear Down</title>
<meta name=\"description\" content=\"{description}\">
<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">
<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">
<link rel=\"stylesheet\" href=\"{}\">
</head>
<body>
{}<main>
{body}</main>
{}</body>
</html>
",
        crate::money::STYLESHEET_PATH,
        header(current, team),
        footer(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_the_name_the_menu_and_the_footer() {
        let html = page(Some(Place::Standings), None, "T", "D", "<h1>T</h1>\n");
        assert!(html.contains("<a class=\"site-brand\" href=\"/\">Bear Down</a>"));
        assert!(html.contains("<a href=\"/standings\" aria-current=\"page\">Standings</a>"));
        assert!(html.contains("<a href=\"/?view=how\">How it works</a>"));
        assert!(html.contains("<a href=\"/help#privacy\">Privacy</a>"));
        assert!(html.contains("<title>T · Bear Down</title>"));
        // Nothing off the site, and no script (WEB-201).
        assert!(!html.contains("http"));
        assert!(!html.contains("<script"));
    }

    #[test]
    fn a_teams_page_keeps_the_team_in_the_menu() {
        let html = header(Some(Place::Stats), Some("DET"));
        assert!(html.contains("<a class=\"site-brand\" href=\"/?team=DET\">"));
        assert!(html.contains("<a href=\"/stats/DET\" aria-current=\"page\">Stats</a>"));
        assert!(html.contains("<a href=\"/injuries#det\">Injuries</a>"));
    }
}
