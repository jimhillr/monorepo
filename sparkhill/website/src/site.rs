//! What search engines and agents read about the site
//! (standards/docs/web.md): the canonical URL (WEB-103), `robots.txt` with
//! the AI crawler stance (WEB-105, WEB-206), `sitemap.xml` (WEB-105),
//! `llms.txt` (WEB-202) and the home page's `WebSite` and `Organization`
//! JSON-LD (WEB-205).
//!
//! The export writes the three files into `dist/exported` once it has
//! built the pages ([`agent_files_plugin`]), so they are made at build time
//! from the same facts the page uses and never by hand. The site is one
//! page, so the sitemap lists only that page.
//!
//! Everything here is engine-only: the browser never needs it.

#![cfg(engine)]

use std::fmt::Write as _;

use perseus::plugins::{
    empty_control_actions_registrar, FunctionalPluginActions, Plugin, PluginAction, PluginEnv,
};

use crate::templates::index::CONTACT_URL;

/// Where the site is served.
pub(crate) const SITE_URL: &str = "https://sparkhill.jimhillr.com";

/// The home page's one canonical URL (WEB-103). Perseus serves the page at
/// its locale's path; `/` only redirects there (`_redirects`).
pub(crate) const HOME_URL: &str = "https://sparkhill.jimhillr.com/en-US/";

/// The site's name, as the page's nav and footer show it.
pub(crate) const NAME: &str = "Spark Hill";

/// The summary search results and link previews show.
pub(crate) const DESCRIPTION: &str = "Spark Hill helps struggling readers and readers with \
dyslexia, with one-on-one tutoring, assessments and support for parents and teachers, online \
and in Oceanside, CA.";

/// The page's sections, as its nav links them: the `id`, the heading and
/// what an agent finds there. `llms.txt` lists them all; a test checks each
/// is a section of the page.
pub(crate) const SECTIONS: [(&str, &str, &str); 4] = [
    (
        "what-we-do",
        "What we do",
        "one-on-one and small group tutoring for dyslexia and other reading difficulties, assessments, and training for parents and teachers",
    ),
    (
        "who-we-are",
        "Who we are",
        "Meagan, the tutor: her experience with reading remediation programs since 2010",
    ),
    (
        "how-we-do-it",
        "How we do it",
        "the tests used to diagnose dyslexia and how an evaluation is tailored to each reader",
    ),
    (
        "testimonials",
        "Testimonials",
        "what families say about Spark Hill, on Nextdoor",
    ),
];

/// Crawlers that collect training data, blocked by WEB-206 ("Agents yes,
/// training no", Jim 2026-11-28). The same list as Blue Eel, jimhillr/www
/// and me, until `standards/web.toml` holds it once.
pub(crate) const TRAINING_CRAWLERS: [&str; 7] = [
    "GPTBot",
    "ClaudeBot",
    "CCBot",
    "Google-Extended",
    "Applebot-Extended",
    "Bytespider",
    "meta-externalagent",
];

/// `robots.txt`: training crawlers blocked, everyone else (search engines
/// and the agents a person sends) allowed, and the sitemap named.
#[must_use]
pub(crate) fn robots() -> String {
    let mut out = String::new();
    for bot in TRAINING_CRAWLERS {
        let _ = write!(out, "User-agent: {bot}\nDisallow: /\n\n");
    }
    let _ = write!(
        out,
        "User-agent: *\nAllow: /\n\nSitemap: {SITE_URL}/sitemap.xml\n"
    );
    out
}

/// `sitemap.xml`: the home page, the site's only page, with `lastmod` the
/// date (`YYYY-MM-DD`) the site was built.
#[must_use]
pub(crate) fn sitemap(lastmod: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  \
         <url><loc>{HOME_URL}</loc><lastmod>{lastmod}</lastmod></url>\n\
         </urlset>\n"
    )
}

/// `llms.txt` in the llmstxt.org shape: the site's name, a one-paragraph
/// summary, the page and its sections, then where to reach Spark Hill.
#[must_use]
pub(crate) fn llms() -> String {
    let mut out = format!(
        "# {NAME}\n\n\
         > {DESCRIPTION}\n\n\
         The site is one page. Spark Hill has no contact form: people reach it through its \
         Nextdoor page, which takes messages.\n\n\
         ## Pages\n\n\
         - [Home]({HOME_URL}): what Spark Hill offers, who teaches, and how readers are \
         evaluated\n"
    );
    for (id, heading, what) in SECTIONS {
        let _ = writeln!(out, "- [{heading}]({HOME_URL}#{id}): {what}");
    }
    let _ = write!(
        out,
        "\n## Optional\n\n\
         - [Spark Hill on Nextdoor]({CONTACT_URL}): reviews from families, and where to send \
         Spark Hill a message\n"
    );
    out
}

/// The home page's structured data (WEB-205): the site and the
/// organization behind it, in one JSON-LD graph.
#[must_use]
pub(crate) fn json_ld() -> String {
    let graph = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "WebSite",
                "@id": format!("{SITE_URL}/#website"),
                "name": NAME,
                "url": HOME_URL,
                "description": DESCRIPTION,
                "inLanguage": "en-US",
                "publisher": { "@id": format!("{SITE_URL}/#organization") },
            },
            {
                "@type": "Organization",
                "@id": format!("{SITE_URL}/#organization"),
                "name": NAME,
                "url": HOME_URL,
                "description": DESCRIPTION,
                "sameAs": [CONTACT_URL],
            },
        ],
    });
    // `</` can't appear inside a <script>, so it is escaped as JSON allows.
    graph.to_string().replace("</", "<\\/")
}

/// The date (`YYYY-MM-DD`) the site was built, set by `build.rs`.
pub(crate) const BUILD_DATE: &str = env!("JIMHILLR_BUILD_DATE");

/// Where `perseus export` writes the site, relative to this folder.
const EXPORT_DIR: &str = "dist/exported";

/// The plugin's name, which its runner is registered under too.
const PLUGIN: &str = "sparkhill-agent-files";

/// A Perseus plugin that writes `robots.txt`, `sitemap.xml` and `llms.txt`
/// into the export once it has succeeded.
#[must_use]
pub(crate) fn agent_files_plugin() -> Plugin<()> {
    Plugin::new(
        PLUGIN,
        register,
        empty_control_actions_registrar,
        PluginEnv::Server,
    )
}

fn register(mut actions: FunctionalPluginActions) -> FunctionalPluginActions {
    actions
        .export_actions
        .after_successful_export
        .register_plugin(PLUGIN, |_, _| {
            write_agent_files(std::path::Path::new(EXPORT_DIR), BUILD_DATE)?;
            Ok(())
        });
    actions
}

/// Writes the three files into `dir`.
///
/// # Errors
///
/// When a file can't be written.
pub(crate) fn write_agent_files(dir: &std::path::Path, lastmod: &str) -> std::io::Result<()> {
    std::fs::write(dir.join("robots.txt"), robots())?;
    std::fs::write(dir.join("sitemap.xml"), sitemap(lastmod))?;
    std::fs::write(dir.join("llms.txt"), llms())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robots_blocks_training_crawlers_and_names_the_sitemap() {
        let robots = robots();
        for bot in TRAINING_CRAWLERS {
            assert!(
                robots.contains(&format!("User-agent: {bot}\nDisallow: /\n")),
                "{bot} isn't blocked in {robots}"
            );
        }
        assert!(robots.contains("User-agent: *\nAllow: /\n"));
        assert!(robots.ends_with("Sitemap: https://sparkhill.jimhillr.com/sitemap.xml\n"));
        // An agent a person sends is never blocked.
        for agent in ["ChatGPT-User", "Claude-User", "Perplexity-User"] {
            assert!(!robots.contains(agent), "{agent} is named in {robots}");
        }
    }

    #[test]
    fn sitemap_lists_the_canonical_home_page() {
        let sitemap = sitemap("2026-12-22");
        assert!(sitemap.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"));
        assert_eq!(sitemap.matches("<url>").count(), 1);
        assert!(sitemap.contains(
            "<url><loc>https://sparkhill.jimhillr.com/en-US/</loc><lastmod>2026-12-22</lastmod></url>"
        ));
        assert!(sitemap.ends_with("</urlset>\n"));
    }

    #[test]
    fn the_home_url_is_on_the_site() {
        assert_eq!(HOME_URL, format!("{SITE_URL}/en-US/"));
    }

    #[test]
    fn llms_txt_follows_llmstxt_org() {
        let llms = llms();
        let mut lines = llms.lines();
        assert_eq!(lines.next(), Some("# Spark Hill"));
        assert_eq!(lines.next(), Some(""));
        assert!(lines.next().is_some_and(|l| l.starts_with("> ")));
        assert_eq!(llms.matches("\n# ").count(), 0, "only one H1");
        assert!(llms.contains("\n## Pages\n"));
        assert!(llms.contains("\n## Optional\n"));
        for (id, heading, _) in SECTIONS {
            assert!(
                llms.contains(&format!(
                    "- [{heading}](https://sparkhill.jimhillr.com/en-US/#{id}): "
                )),
                "{heading} isn't linked in {llms}"
            );
        }
        // Every list item is a link with what it is.
        for line in llms.lines().filter(|l| l.starts_with("- ")) {
            assert!(
                line.starts_with("- [") && line.contains("](https://") && line.contains("): "),
                "{line}"
            );
        }
    }

    #[test]
    fn json_ld_describes_the_site_and_organization() {
        let value: serde_json::Value =
            serde_json::from_str(&json_ld()).unwrap_or_else(|e| panic!("JSON-LD: {e}"));
        assert_eq!(value["@context"], "https://schema.org");
        let types: Vec<_> = value["@graph"]
            .as_array()
            .unwrap_or_else(|| panic!("no @graph in {value}"))
            .iter()
            .map(|node| node["@type"].as_str().unwrap_or_default().to_owned())
            .collect();
        assert_eq!(types, ["WebSite", "Organization"]);
        for node in value["@graph"].as_array().into_iter().flatten() {
            assert_eq!(node["name"], "Spark Hill");
            assert_eq!(node["url"], HOME_URL);
        }
    }

    #[test]
    fn json_ld_cant_close_its_script() {
        assert!(!json_ld().contains("</"));
    }

    #[test]
    fn the_build_date_is_a_date() {
        let parts: Vec<_> = BUILD_DATE.split('-').collect();
        assert_eq!(parts.len(), 3, "{BUILD_DATE}");
        assert_eq!(
            parts.iter().map(|p| p.len()).collect::<Vec<_>>(),
            [4, 2, 2],
            "{BUILD_DATE}"
        );
        assert!(parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())));
    }

    #[test]
    fn writes_the_three_files() {
        let dir =
            std::env::temp_dir().join(format!("sparkhill-agent-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{dir:?}: {e}"));
        write_agent_files(&dir, "2026-12-22").unwrap_or_else(|e| panic!("write: {e}"));
        let read = |name: &str| {
            std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        assert_eq!(read("robots.txt"), robots());
        assert_eq!(read("sitemap.xml"), sitemap("2026-12-22"));
        assert_eq!(read("llms.txt"), llms());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
