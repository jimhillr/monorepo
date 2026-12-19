//! The files around the app that search engines and agents read
//! (standards/docs/web.md): `robots.txt` (WEB-105, WEB-206), `sitemap.xml`
//! (WEB-105), `llms.txt` (WEB-202), and a copy of the page for each route
//! whose canonical link and `og:url` name that route (WEB-103, WEB-108).
//! Release writes them into the bundle with the `site_files` binary; the
//! app then prerenders each page's title, description and words into it
//! (`../blue_eel/src/prerender.rs`).

use std::fmt::Write as _;

/// Where Blue Eel is served. It changes once, when the app moves to
/// jimhillr.com (`../issues/jimhillr-com-phase-4-move-to-subdomain.md`).
pub const ORIGIN: &str = "https://blue-eel.jimhillr.com";

/// The app's routes other than the home page, each served from its own
/// `<route>.html` (tests/config.rs checks this matches `../blue_eel`'s
/// router), with whether it belongs in the sitemap. The congratulations
/// screen is reached only by finishing a level, so it isn't listed.
pub const ROUTES: [(&str, bool); 18] = [
    ("letter", true),
    ("word", true),
    ("capital", true),
    ("congratulations", false),
    ("experts", false),
    ("shared-learners", false),
    ("tracings", false),
    ("feedback", false),
    ("lettering", false),
    ("contact-sheets", false),
    ("setup-links", false),
    ("practice-lab", false),
    ("settings", false),
    ("sign-in", false),
    ("session", false),
    ("learners", false),
    ("sharing", false),
    ("privacy", true),
];

/// Crawlers that collect training data, blocked by WEB-206 ("Agents yes,
/// training no", Jim 2026-11-28). The same list as jimhillr/www and me.
pub const TRAINING_CRAWLERS: [&str; 7] = [
    "GPTBot",
    "ClaudeBot",
    "CCBot",
    "Google-Extended",
    "Applebot-Extended",
    "Bytespider",
    "meta-externalagent",
];

/// `robots.txt`: training crawlers blocked, everyone else allowed, and the
/// sitemap named.
#[must_use]
pub fn robots() -> String {
    let mut out = String::new();
    for bot in TRAINING_CRAWLERS {
        let _ = write!(out, "User-agent: {bot}\nDisallow: /\n\n");
    }
    let _ = write!(
        out,
        "User-agent: *\nAllow: /\n\nSitemap: {ORIGIN}/sitemap.xml\n"
    );
    out
}

/// `sitemap.xml`: the home page, the practice pages and the privacy page, each with
/// `lastmod`, the date (`YYYY-MM-DD`) of the commit being deployed.
#[must_use]
pub fn sitemap(lastmod: &str) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let paths = std::iter::once(String::new()).chain(
        ROUTES
            .iter()
            .filter(|(_, listed)| *listed)
            .map(|(route, _)| (*route).to_owned()),
    );
    for path in paths {
        let _ = writeln!(
            out,
            "  <url><loc>{ORIGIN}/{path}</loc><lastmod>{lastmod}</lastmod></url>"
        );
    }
    out.push_str("</urlset>\n");
    out
}

/// `llms.txt` in the llmstxt.org shape: a title, a one-paragraph summary,
/// then the pages an agent needs.
#[must_use]
pub fn llms() -> String {
    format!(
        "# Blue Eel\n\n\
         > Blue Eel helps children learn to write letters and words by tracing them on a \
         phone, tablet or computer. It is free, needs no sign-in, shows no ads, and keeps \
         every tracing and all progress on the device: nothing is sent anywhere.\n\n\
         A learner starts on the home page and moves through three levels: lowercase \
         letters, then short words, then capital letters. Each traces a shape over a \
         demonstration and is told \"Great job!\" or \"Try again!\". The settings panel (the \
         menu at the top right) sets the learner's name, the letters or words to practice, \
         and the technique: Tracing, Pattern (dots) or Freeform.\n\n\
         ## Pages\n\n\
         - [Home]({ORIGIN}/): what Blue Eel is, and Begin, which opens the learner's level\n\
         - [Letters]({ORIGIN}/letter): trace lowercase letters\n\
         - [Words]({ORIGIN}/word): trace short words\n\
         - [Capitals]({ORIGIN}/capital): trace capital letters\n\
         - [Privacy]({ORIGIN}/privacy): what Blue Eel keeps about learners and guardians, and what sharing with an expert sends\n"
    )
}

/// The canonical link and `og:url` as `index.html` writes them, for the
/// home page.
const HOME_CANONICAL: &str = "<link rel=\"canonical\" href=\"https://blue-eel.jimhillr.com/\">";
const HOME_OG_URL: &str = "<meta property=\"og:url\" content=\"https://blue-eel.jimhillr.com/\">";

/// What can go wrong making the route copies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageError {
    /// `index.html` no longer holds this line exactly once.
    Missing(&'static str),
}

impl std::fmt::Display for PageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(line) => write!(f, "index.html should hold `{line}` exactly once"),
        }
    }
}

impl std::error::Error for PageError {}

/// The page for `route` (such as `letter`): `index.html` with its
/// canonical link and `og:url` naming the route.
///
/// # Errors
///
/// [`PageError::Missing`] when `index.html` doesn't hold the home page's
/// canonical link and `og:url` exactly once each.
pub fn route_page(index: &str, route: &str) -> Result<String, PageError> {
    let canonical = format!("<link rel=\"canonical\" href=\"{ORIGIN}/{route}\">");
    let og_url = format!("<meta property=\"og:url\" content=\"{ORIGIN}/{route}\">");
    replace_once(
        &replace_once(index, HOME_CANONICAL, &canonical)?,
        HOME_OG_URL,
        &og_url,
    )
}

/// `404.html`: `index.html` with no canonical link, since a missing page
/// has no address of its own.
///
/// # Errors
///
/// [`PageError::Missing`] as for [`route_page`].
pub fn not_found_page(index: &str) -> Result<String, PageError> {
    replace_once(index, HOME_CANONICAL, "")
}

fn replace_once(text: &str, from: &'static str, to: &str) -> Result<String, PageError> {
    if text.matches(from).count() == 1 {
        Ok(text.replacen(from, to, 1))
    } else {
        Err(PageError::Missing(from))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_links_match_the_origin() {
        assert_eq!(
            HOME_CANONICAL,
            format!("<link rel=\"canonical\" href=\"{ORIGIN}/\">")
        );
        assert_eq!(
            HOME_OG_URL,
            format!("<meta property=\"og:url\" content=\"{ORIGIN}/\">")
        );
    }

    #[test]
    fn robots_blocks_training_and_names_the_sitemap() {
        let robots = robots();
        assert!(robots.contains("User-agent: GPTBot\nDisallow: /\n"));
        assert!(robots.contains("User-agent: *\nAllow: /\n"));
        assert!(robots.ends_with("Sitemap: https://blue-eel.jimhillr.com/sitemap.xml\n"));
    }

    #[test]
    fn sitemap_lists_home_and_practice_pages_only() {
        let sitemap = sitemap("2026-12-08");
        assert_eq!(sitemap.matches("<url>").count(), 5);
        assert!(
            sitemap
                .contains("<loc>https://blue-eel.jimhillr.com/</loc><lastmod>2026-12-08</lastmod>")
        );
        assert!(sitemap.contains("/letter</loc>"));
        assert!(!sitemap.contains("congratulations"));
    }

    #[test]
    fn llms_follows_llmstxt_org() {
        let llms = llms();
        let mut lines = llms.lines();
        assert_eq!(lines.next(), Some("# Blue Eel"));
        assert!(llms.contains("\n> Blue Eel helps children"));
        assert!(llms.contains("\n## Pages\n"));
        assert!(llms.contains("- [Letters](https://blue-eel.jimhillr.com/letter): "));
        assert!(!llms.contains("github"), "apps never link to GitHub");
    }

    #[test]
    fn a_route_page_names_its_own_address() {
        let index = format!("<head>{HOME_CANONICAL}{HOME_OG_URL}</head>");
        let page = route_page(&index, "word").unwrap_or_default();
        assert!(page.contains("href=\"https://blue-eel.jimhillr.com/word\""));
        assert!(page.contains("content=\"https://blue-eel.jimhillr.com/word\""));
        assert!(!page.contains(HOME_CANONICAL));
        let missing = not_found_page(&index).unwrap_or_default();
        assert!(!missing.contains("rel=\"canonical\""));
        assert_eq!(
            route_page("<head></head>", "word"),
            Err(PageError::Missing(HOME_CANONICAL))
        );
    }
}
