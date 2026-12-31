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
pub const ROUTES: &[(&str, bool)] = &[
    ("letter", true),
    ("word", true),
    ("capital", true),
    ("congratulations", false),
    ("experts", false),
    // The admin's home, their Inbox (standards decision 0055 item 8).
    ("admin", false),
    ("flags", false),
    ("usage", false),
    ("agent-access", false),
    // The admin's inbox (user feedback phase 6).
    ("support-inbox", false),
    ("feedback-inbox", false),
    ("start-here", false),
    ("questions", false),
    ("shared-learners", false),
    ("tracings", false),
    ("feedback", false),
    ("lettering", false),
    ("contact-sheets", false),
    ("setup-links", false),
    ("practice-lab", false),
    ("settings", false),
    ("sign-in", false),
    ("create-account", false),
    ("welcome", false),
    ("personas", false),
    ("session", false),
    ("learners", false),
    ("data", false),
    ("account", false),
    ("students", false),
    ("sharing", false),
    ("grown-ups", true),
    // An invitation's page (sparkhill decision 0008 item 8): opened by a
    // link someone was sent, never searched for.
    ("join", false),
    // The user guide, compiled into the app (../blue_eel/src/pages/help.rs).
    ("help", true),
    ("privacy", true),
    // Send feedback and Ask for help (user feedback phase 6): forms, not
    // content. `support` is the page the Worker answers every private
    // link, `/support/<id>`, with (../blue_eel_manage_worker/src/help_desk.rs).
    ("send-feedback", false),
    ("ask", false),
    ("support", false),
    // Where the money goes, which the runway bar links (../blue_eel/src/health.rs).
    ("money", true),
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

/// `sitemap.xml`: the home page, the practice pages, what an account adds,
/// the help, privacy and money pages, each with `lastmod`, the date (`YYYY-MM-DD`) of the commit being deployed.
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

/// The views a guest's left bar lists (sparkhill decision 0007 item 2), in
/// its order, each as its name, route and what it is for. `llms.txt` lists
/// them all; tests/config.rs checks they match `../blue_eel/src/actor.rs`.
pub const GUEST_VIEWS: &[(&str, &str, &str)] = &[
    ("Letter Practice", "letter", "trace lowercase letters"),
    ("Word Practice", "word", "trace short words"),
    ("Capital Practice", "capital", "trace capital letters"),
    (
        "Practice settings",
        "settings",
        "who is practicing, the letters or words to practice, and the technique: Tracing, Pattern (dots) or Freeform",
    ),
    (
        "What an account adds",
        "grown-ups",
        "for grown-ups: what a free account adds for parents and guardians, educators and experts; practice needs none",
    ),
    (
        "Sign in",
        "sign-in",
        "one sign-in for every grown-up: a guardian, an educator or one of Blue Eel's experts; learners never sign in",
    ),
    (
        "Help",
        "help",
        "the user guide: getting started, practice, sharing and how to get help, for learners, grown-ups, teachers and experts",
    ),
    (
        "Privacy",
        "privacy",
        "what Blue Eel keeps about learners and guardians, and what sharing with an expert sends",
    ),
];

/// `llms.txt` in the llmstxt.org shape: a title, a one-paragraph summary,
/// then the pages an agent needs: the home page and each view a guest's
/// left bar lists (WEB-202).
#[must_use]
pub fn llms() -> String {
    let mut out = String::from(
        "# Blue Eel\n\n\
         > Blue Eel helps children learn to write letters and words by tracing them on a \
         phone, tablet or computer. It is free, shows no ads and sets no cookies. Learners \
         never sign in: a learner's name, settings, progress and tracings stay on the device, \
         and none of it leaves unless a guardian shares that learner's practice with an \
         expert. Blue Eel counts its visits as daily totals, never during a learner's \
         session.\n\n\
         The home page is where a visitor starts: Try a letter opens the first letter with \
         no account, and a device that has practiced shows Carry on instead. A free account \
         is for the grown-ups: parents and guardians, educators, and Blue Eel's appointed \
         experts.\n\n\
         A learner moves through three levels: lowercase \
         letters, then short words, then capital letters. Each traces a shape over a \
         demonstration and is told \"Great job!\" or \"Try again!\". The left bar (the menu \
         button on a phone) lists the views. Practice settings sets the learner's name, the \
         letters or words to practice, and the technique. Grown-ups sign in: a guardian to \
         add learners, start timed sessions and share a learner's practice with an expert, \
         and Blue Eel's experts to review what is shared with them.\n\n\
         ## Pages\n\n",
    );
    let _ = writeln!(
        out,
        "- [Home]({ORIGIN}/): what Blue Eel is, Try a letter (or Carry on, which opens the learner's level), and what an account adds for grown-ups"
    );
    for (name, route, what) in GUEST_VIEWS {
        let _ = writeln!(out, "- [{name}]({ORIGIN}/{route}): {what}");
    }
    out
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
    fn sitemap_lists_home_practice_and_public_pages_only() {
        let sitemap = sitemap("2026-12-08");
        assert_eq!(sitemap.matches("<url>").count(), 8);
        assert!(sitemap.contains("/help</loc>"));
        assert!(sitemap.contains("/grown-ups</loc>"));
        assert!(sitemap.contains("/money</loc>"));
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
        assert!(llms.contains("- [Letter Practice](https://blue-eel.jimhillr.com/letter): "));
        assert!(!llms.contains("github"), "apps never link to GitHub");
    }

    #[test]
    fn llms_says_what_is_true_today() {
        // Sparkhill decisions 0005 to 0007: grown-ups sign in, a guardian can
        // share with an expert, and settings are a view in the left bar.
        let llms = llms();
        for stale in [
            "needs no sign-in",
            "nothing is sent anywhere",
            "settings panel",
            "top right",
        ] {
            assert!(!llms.contains(stale), "llms.txt still says {stale}");
        }
        assert!(llms.contains("Learners never sign in"));
        assert!(llms.contains("unless a guardian shares"));
        assert!(llms.contains("- [Privacy](https://blue-eel.jimhillr.com/privacy): "));
        for (name, route, _) in GUEST_VIEWS {
            assert!(
                llms.contains(&format!("- [{name}]({ORIGIN}/{route}): ")),
                "llms.txt should link {name}"
            );
            assert!(
                ROUTES.iter().any(|(r, _)| r == route),
                "{route} should be one of the app's routes"
            );
        }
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
