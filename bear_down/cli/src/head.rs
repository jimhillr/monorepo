//! What a static page's head tells search engines and link previews: its
//! one address (WEB-103), its Open Graph tags (WEB-108) and what it is as
//! JSON-LD (WEB-205), as `web/index.html` does for the app's own pages.
//!
//! The address is the page's own, without a team: `/standings` is the same
//! page at `/standings?team=DET`. A played week has a page of its own
//! (`/standings/2026-15`).

use bear_down_core::nav::Place;
use serde_json::json;

use crate::page::SITE_URL;

/// What the picture of a shared link shows (`web/public/social-card.png`,
/// drawn from `docs/social-card.html`).
const CARD_ALT: &str = "A football over a green field, beside the words: \
    Bear Down. Which games to root for this week, and how much \
    each one helps your team.";

/// The head tags of the static page served at `path`. `title` and
/// `description` are HTML, as [`crate::chrome::page`] takes them.
pub fn tags(path: &str, title: &str, description: &str) -> String {
    let url = format!("{SITE_URL}{path}");
    format!(
        "<link rel=\"canonical\" href=\"{url}\">
<meta property=\"og:type\" content=\"website\">
<meta property=\"og:site_name\" content=\"Bear Down\">
<meta property=\"og:title\" content=\"{title} · Bear Down\">
<meta property=\"og:description\" content=\"{description}\">
<meta property=\"og:url\" content=\"{url}\">
<meta property=\"og:image\" content=\"{SITE_URL}/social-card.png\">
<meta property=\"og:image:width\" content=\"1200\">
<meta property=\"og:image:height\" content=\"630\">
<meta property=\"og:image:alt\" content=\"{CARD_ALT}\">
<meta name=\"twitter:card\" content=\"summary_large_image\">
<script type=\"application/ld+json\">{}</script>
",
        structured_data(path, title, description)
    )
}

/// The page as a schema.org `WebPage` of the site, with where it is in the
/// site when it is under another page (`/stats/CHI` under `/stats`). Data,
/// not script: the CSP's `script-src` doesn't apply to it.
fn structured_data(path: &str, title: &str, description: &str) -> String {
    let url = format!("{SITE_URL}{path}");
    let mut page = json!({
        "@context": "https://schema.org",
        "@type": "WebPage",
        "name": title,
        "description": description,
        "url": url,
        "inLanguage": "en-US",
        "isPartOf": {
            "@type": "WebSite",
            "name": "Bear Down",
            "url": format!("{SITE_URL}/"),
        },
    });
    if let Some((parent, name)) = parent(path) {
        page["breadcrumb"] = json!({
            "@type": "BreadcrumbList",
            "itemListElement": [
                { "@type": "ListItem", "position": 1, "name": name, "item": format!("{SITE_URL}{parent}") },
                { "@type": "ListItem", "position": 2, "name": title, "item": url },
            ],
        });
    }
    // `</script>` in a value would end the block early.
    page.to_string().replace('<', "\\u003c")
}

/// The page `path` is under, and its name.
fn parent(path: &str) -> Option<(&'static str, &'static str)> {
    [
        (crate::standings::PATH, Place::Standings.label()),
        (crate::injuries::PATH, Place::Injuries.label()),
        (crate::stats::PATH, Place::Stats.label()),
        (crate::matchups::PATH, Place::Matchups.label()),
        (crate::help::PATH, "Help"),
    ]
    .into_iter()
    .find(|(parent, _)| {
        path.strip_prefix(parent)
            .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// `html` without the addresses [`tags`] names, to check that a page links
/// nothing off the site.
#[cfg(test)]
pub fn without_own_addresses(html: &str) -> String {
    html.replace(SITE_URL, "").replace("https://schema.org", "")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(path: &str, title: &str) -> anyhow::Result<serde_json::Value> {
        Ok(serde_json::from_str(&structured_data(path, title, "D"))?)
    }

    #[test]
    fn a_page_names_its_own_address_and_its_parent() -> anyhow::Result<()> {
        let html = tags("/stats/DET", "Detroit Lions stats", "D");
        let url = format!("{SITE_URL}/stats/DET");
        for tag in [
            format!("<link rel=\"canonical\" href=\"{url}\">"),
            format!("<meta property=\"og:url\" content=\"{url}\">"),
            "<meta property=\"og:title\" content=\"Detroit Lions stats · Bear Down\">".to_string(),
        ] {
            assert_eq!(html.matches(&tag).count(), 1, "{tag}");
        }
        let team = data("/stats/DET", "Detroit Lions stats")?;
        assert_eq!(team["url"], url);
        let trail = &team["breadcrumb"]["itemListElement"];
        assert_eq!(trail[0]["name"], "Stats");
        assert_eq!(trail[0]["item"], format!("{SITE_URL}/stats"));
        assert_eq!(trail[1]["item"], url);
        for top in ["/stats", "/help", "/standings", "/helpful"] {
            assert!(data(top, "T")?["breadcrumb"].is_null(), "{top}");
        }
        Ok(())
    }

    #[test]
    fn every_page_shares_the_same_card() {
        // WEB-108: a 1200 by 630 picture. The app's own pages are made from
        // web/index.html, the static ones from `tags`. A PNG's IHDR holds the
        // width and height as big-endian u32s at bytes 16 to 23.
        let card = include_bytes!("../../web/public/social-card.png");
        assert!(card.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(
            card[16..24],
            [1200_u32.to_be_bytes(), 630_u32.to_be_bytes()].concat()
        );
        let app = include_str!("../../web/index.html");
        let page = tags("/stats", "T", "D");
        for tag in [
            format!("<meta property=\"og:image\" content=\"{SITE_URL}/social-card.png\">"),
            "<meta property=\"og:image:width\" content=\"1200\">".to_string(),
            "<meta property=\"og:image:height\" content=\"630\">".to_string(),
            format!("<meta property=\"og:image:alt\" content=\"{CARD_ALT}\">"),
            "<meta name=\"twitter:card\" content=\"summary_large_image\">".to_string(),
        ] {
            assert_eq!(app.matches(&tag).count(), 1, "{tag} in web/index.html");
            assert_eq!(page.matches(&tag).count(), 1, "{tag} in tags()");
        }
    }

    #[test]
    fn a_title_cannot_end_the_data_early() -> anyhow::Result<()> {
        assert!(!structured_data("/money", "</script>", "D").contains('<'));
        assert_eq!(data("/money", "</script>")?["name"], "</script>");
        Ok(())
    }
}
