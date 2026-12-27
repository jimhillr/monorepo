//! Bear Down's `/help` pages: the user guide (`docs/user/*.md`) as static
//! HTML on Bear Down's own origin, written at build time. The footer's
//! Privacy and Help links and `llms.txt` point here instead of at the
//! repository, which goes private (forge decision 0009, `PRV-002`).
//!
//! The guide's front page (`README.md`) is served at `/help` and each other
//! page at `/help/<name>` (`rooting-guide.md` at `/help/rooting-guide`).
//! Every page starts with the same contents list, and a long page also
//! lists its own sections, so a fan on a phone reaches Getting help in one
//! tap. Links between the guide's files (`watching.md#…`) become links
//! between the pages, and its screenshots are served beside them.
//!
//! It reads with JavaScript off (WEB-201). Every heading gets a GitHub-style
//! id (`## Getting help` is `#getting-help`), so the old anchors still work:
//! Privacy and Getting help stay on the front page, where the footer links.
//! `bear_down page --site <dir>` writes `help.html` and `help/`, which
//! Cloudflare Pages serves at `/help` and `/help/…`, beside the shared
//! `pages.css`.

use std::path::Path;

use anyhow::Context;
use pulldown_cmark::{CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

/// Where the guide's front page is served.
pub const PATH: &str = "/help";

/// One page of the guide.
pub struct GuidePage {
    /// Its file in `docs/user/`.
    pub file: &'static str,
    /// Its title in the contents list.
    pub title: &'static str,
    /// What it covers, for search engines.
    pub description: &'static str,
    /// Its Markdown, built into the binary.
    pub markdown: &'static str,
}

/// The guide's pages, front page first, in the order the contents list
/// shows them.
pub static PAGES: [GuidePage; 6] = [
    GuidePage {
        file: "README.md",
        title: "Start here",
        description: "How to use Bear Down's weekly NFL rooting guide, what it stores and sends, and how to get help.",
        markdown: include_str!("../../docs/user/README.md"),
    },
    GuidePage {
        file: "rooting-guide.md",
        title: "The rooting guide",
        description: "How to read Bear Down's weekly list of games to root for, its verdicts and odds, and how to tell us a verdict is wrong.",
        markdown: include_str!("../../docs/user/rooting-guide.md"),
    },
    GuidePage {
        file: "watching.md",
        title: "Watching the games",
        description: "How Bear Down finds the cheapest way to watch your NFL team's games, and the week ahead with every game's channel.",
        markdown: include_str!("../../docs/user/watching.md"),
    },
    GuidePage {
        file: "standings-injuries-stats.md",
        title: "Standings, injuries and stats",
        description: "How to read Bear Down's NFL standings, injury reports, and team and player stats pages.",
        markdown: include_str!("../../docs/user/standings-injuries-stats.md"),
    },
    GuidePage {
        file: "how-we-pick.md",
        title: "How we pick a side",
        description: "A proposal for how Bear Down picks who to root for: one goal, the Super Bowl, and everything we take for granted.",
        markdown: include_str!("../../docs/user/how-we-pick.md"),
    },
    GuidePage {
        file: "how-we-pick-proof.md",
        title: "Nerds here: the full proof",
        description: "The math behind how Bear Down picks a side: definitions, axioms, theorems, proofs and data.",
        markdown: include_str!("../../docs/user/how-we-pick-proof.md"),
    },
];

/// The screenshots the guide shows, served beside its pages.
pub static IMAGES: [(&str, &[u8]); 3] = [
    (
        "phone-rooting-list.png",
        include_bytes!("../../docs/user/phone-rooting-list.png"),
    ),
    (
        "phone-lean-pick.png",
        include_bytes!("../../docs/user/phone-lean-pick.png"),
    ),
    (
        "phone-watch-plan.png",
        include_bytes!("../../docs/user/phone-watch-plan.png"),
    ),
];

/// The front page's sections the contents list also names, because fans
/// look for them (and the footer links to them).
const FRONT_SECTIONS: [(&str, &str); 2] =
    [("Privacy", "privacy"), ("Getting help", "getting-help")];

/// A page shows its own sections when it has at least this many.
const SECTIONS_LIST_FROM: usize = 3;

/// Pages the contents list leaves out, except on the page itself: only
/// "How we pick a side" links to its proof (decision 0027).
const UNLISTED: [&str; 1] = ["how-we-pick-proof.md"];

impl GuidePage {
    /// Where the page is served: `/help`, or `/help/<name>`.
    pub fn href(&self) -> String {
        page_href(self.file).unwrap_or_else(|| PATH.to_string())
    }
}

/// Where the guide file `file` is served, if it is one of the guide's.
fn page_href(file: &str) -> Option<String> {
    if file == "README.md" {
        return Some(PATH.to_string());
    }
    let name = file.strip_suffix(".md")?;
    PAGES
        .iter()
        .any(|page| page.file == file)
        .then(|| format!("{PATH}/{name}"))
}

/// A heading's anchor: lowercase letters and digits, words joined by `-`.
fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if (c == ' ' || c == '-' || c == '_') && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// A link or image address in the guide, as the site serves it: a guide
/// file becomes its page (`watching.md#x` is `/help/watching#x`), an image
/// beside the guide is served under `/help/`, and anything else (a web
/// address, an anchor on the same page) stays as it is.
fn site_url(dest: &str) -> String {
    if dest.starts_with('#') || dest.starts_with('/') || dest.contains("://") {
        return dest.to_string();
    }
    let (file, anchor) = dest
        .split_once('#')
        .map_or((dest, None), |(f, a)| (f, Some(a)));
    let base = page_href(file).unwrap_or_else(|| format!("{PATH}/{file}"));
    match anchor {
        Some(anchor) => format!("{base}#{anchor}"),
        None => base,
    }
}

/// A rendered page: its HTML and its `##` sections as (text, anchor).
struct Rendered {
    html: String,
    sections: Vec<(String, String)>,
}

/// `markdown` as HTML, with an id on every heading that has none and every
/// link and image pointed at the site.
fn render(markdown: &str) -> Rendered {
    let mut events: Vec<Event> = Parser::new_ext(markdown, Options::ENABLE_TABLES).collect();
    let mut sections = Vec::new();
    for i in 0..events.len() {
        match &mut events[i] {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                *dest_url = CowStr::from(site_url(dest_url));
                continue;
            }
            Event::Start(Tag::Heading { id: None, .. }) => {}
            _ => continue,
        }
        let mut text = String::new();
        for event in events.iter().skip(i + 1) {
            match event {
                Event::End(TagEnd::Heading(_)) => break,
                Event::Text(t) | Event::Code(t) => text.push_str(t),
                _ => {}
            }
        }
        let anchor = slug(&text);
        if let Event::Start(Tag::Heading { id, level, .. }) = &mut events[i] {
            if *level == HeadingLevel::H2 {
                sections.push((text, anchor.clone()));
            }
            *id = Some(CowStr::from(anchor));
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    Rendered {
        html: out,
        sections,
    }
}

/// `text` safe inside HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Whether `current`'s contents list names `page`.
fn listed_on(page: &GuidePage, current: &GuidePage) -> bool {
    page.file == current.file || !UNLISTED.contains(&page.file)
}

/// The contents list every page starts with: the guide's pages, `current`
/// marked, then the front page's Privacy and Getting help.
fn contents(current: &GuidePage) -> String {
    let mut items = String::new();
    for page in PAGES.iter().filter(|page| listed_on(page, current)) {
        let mark = if page.file == current.file {
            " aria-current=\"page\""
        } else {
            ""
        };
        items.push_str(&format!(
            "<li><a href=\"{}\"{mark}>{}</a></li>\n",
            page.href(),
            escape(page.title)
        ));
    }
    for (title, anchor) in FRONT_SECTIONS {
        items.push_str(&format!(
            "<li><a href=\"{PATH}#{anchor}\">{title}</a></li>\n"
        ));
    }
    format!(
        "<nav class=\"guide-contents\" aria-label=\"User guide\">\n<p>User guide</p>\n<ul>\n{items}</ul>\n</nav>\n"
    )
}

/// The list of a long page's own sections.
fn on_this_page(sections: &[(String, String)]) -> String {
    if sections.len() < SECTIONS_LIST_FROM {
        return String::new();
    }
    let items: String = sections
        .iter()
        .map(|(text, anchor)| format!("<li><a href=\"#{anchor}\">{}</a></li>\n", escape(text)))
        .collect();
    format!(
        "<nav class=\"guide-sections\" aria-label=\"On this page\">\n<details>\n<summary>On this page</summary>\n<ul>\n{items}</ul>\n</details>\n</nav>\n"
    )
}

/// One page of the guide, whole: its `#` heading, the contents list, its
/// own sections when it has several, then the rest.
pub fn page(guide_page: &GuidePage) -> String {
    let rendered = render(guide_page.markdown);
    let nav = format!(
        "{}{}",
        contents(guide_page),
        on_this_page(&rendered.sections)
    );
    let body = match rendered.html.split_once("</h1>\n") {
        Some((title, rest)) => format!("{title}</h1>\n{nav}{rest}"),
        None => format!("{nav}{}", rendered.html),
    };
    let title = if guide_page.file == "README.md" {
        "Help"
    } else {
        guide_page.title
    };
    crate::chrome::page(
        &guide_page.href(),
        None,
        None,
        title,
        guide_page.description,
        &body,
    )
}

/// Writes `help.html`, and every other page and the screenshots under
/// `help/`, into `site`.
pub fn write(site: &Path) -> anyhow::Result<()> {
    let dir = site.join(PATH.trim_start_matches('/'));
    std::fs::create_dir_all(&dir).with_context(|| format!("couldn't make {}", dir.display()))?;
    for guide_page in &PAGES {
        let path = match guide_page.file.strip_suffix(".md") {
            Some(name) if guide_page.file != "README.md" => dir.join(format!("{name}.html")),
            _ => site.join("help.html"),
        };
        std::fs::write(&path, page(guide_page))
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    for (name, bytes) in IMAGES {
        let path = dir.join(name);
        std::fs::write(&path, bytes)
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn front() -> &'static GuidePage {
        &PAGES[0]
    }

    #[test]
    fn slugs_match_the_old_anchors() {
        assert_eq!(slug("Getting help"), "getting-help");
        assert_eq!(slug("Privacy"), "privacy");
        assert_eq!(
            slug("How to tell us a verdict is wrong"),
            "how-to-tell-us-a-verdict-is-wrong"
        );
        assert_eq!(slug("bear_down user guide"), "bear-down-user-guide");
    }

    #[test]
    fn guide_files_become_pages() {
        assert_eq!(site_url("README.md"), "/help");
        assert_eq!(site_url("README.md#privacy"), "/help#privacy");
        assert_eq!(
            site_url("watching.md#how-to-see-the-week-ahead"),
            "/help/watching#how-to-see-the-week-ahead"
        );
        assert_eq!(
            site_url("phone-watch-plan.png"),
            "/help/phone-watch-plan.png"
        );
        assert_eq!(site_url("#privacy"), "#privacy");
        assert_eq!(
            site_url("https://bear-down.jimhillr.com/?view=watch"),
            "https://bear-down.jimhillr.com/?view=watch"
        );
    }

    #[test]
    fn front_page_has_the_footer_anchors_and_no_repo_links() {
        let page = page(front());
        assert!(page.starts_with("<!DOCTYPE html>"));
        assert!(page.contains("id=\"privacy\""), "Privacy anchor");
        assert!(page.contains("id=\"getting-help\""), "Help anchor");
        assert!(page.contains("href=\"/pages.css\""));
        assert!(page.contains("<title>Help · Bear Down</title>"));
        for guide_page in &PAGES {
            assert!(
                !super::page(guide_page).contains("github.com"),
                "{} links to the repository",
                guide_page.file
            );
        }
    }

    #[test]
    fn every_page_starts_with_the_contents_list() {
        for guide_page in &PAGES {
            let html = page(guide_page);
            let h1 = html
                .find("</h1>")
                .unwrap_or_else(|| panic!("{}: no title", guide_page.file));
            let nav = html
                .find("class=\"guide-contents\"")
                .unwrap_or_else(|| panic!("{}: no contents", guide_page.file));
            assert!(h1 < nav, "{}: contents after the title", guide_page.file);
            for other in PAGES.iter().filter(|p| listed_on(p, guide_page)) {
                assert!(html.contains(&format!("href=\"{}\"", other.href())));
            }
            assert!(html.contains("href=\"/help#getting-help\">Getting help</a>"));
            assert!(html.contains("href=\"/help#privacy\">Privacy</a>"));
            let current = format!("href=\"{}\" aria-current=\"page\"", guide_page.href());
            assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
            assert!(html.contains(&current), "{} marks itself", guide_page.file);
        }
    }

    #[test]
    fn only_how_we_pick_leads_to_the_proof() {
        let proof = "href=\"/help/how-we-pick-proof";
        for guide_page in &PAGES {
            let leads = page(guide_page).contains(proof);
            let may = guide_page.file.starts_with("how-we-pick");
            assert_eq!(leads, may, "{}", guide_page.file);
        }
    }

    #[test]
    fn a_long_page_lists_its_sections() {
        let html = page(&PAGES[1]);
        assert!(html.contains("aria-label=\"On this page\""));
        assert!(html.contains(
            "<li><a href=\"#how-to-tell-us-a-verdict-is-wrong\">How to tell us a verdict is wrong</a></li>"
        ));
    }

    /// Every `id` and every link on the guide's pages, by page address.
    fn links_and_ids() -> Vec<(String, Vec<String>, Vec<String>)> {
        PAGES
            .iter()
            .map(|guide_page| {
                let html = render(guide_page.markdown).html;
                let attr = |name: &str| -> Vec<String> {
                    html.split(&format!("{name}=\""))
                        .skip(1)
                        .filter_map(|rest| rest.split('"').next().map(str::to_string))
                        .collect()
                };
                (guide_page.href(), attr("id"), attr("href"))
            })
            .collect()
    }

    /// A link between the guide's pages that lands nowhere would leave a
    /// fan at the top of the wrong page.
    #[test]
    fn every_link_inside_the_guide_lands_on_a_heading() {
        let pages = links_and_ids();
        for (from, _, links) in &pages {
            for link in links
                .iter()
                .filter(|l| l.starts_with('/') || l.starts_with('#'))
            {
                let (path, anchor) = link.split_once('#').unwrap_or((link, ""));
                let path = if path.is_empty() { from.as_str() } else { path };
                let Some((_, ids, _)) = pages.iter().find(|(href, _, _)| href == path) else {
                    panic!("{from} links to {link}, which is not a page of the guide");
                };
                assert!(
                    anchor.is_empty() || ids.iter().any(|id| id == anchor),
                    "{from} links to {link}, which has no such heading"
                );
            }
        }
    }

    /// Every page in `docs/user/` is served, and every screenshot a page
    /// shows is served with it.
    #[test]
    fn every_guide_file_and_screenshot_is_served() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/user");
        let entries =
            std::fs::read_dir(&dir).unwrap_or_else(|err| panic!("read {}: {err}", dir.display()));
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".md") {
                assert!(PAGES.iter().any(|p| p.file == name), "{name} is not served");
            } else {
                assert!(
                    IMAGES.iter().any(|(i, _)| *i == name),
                    "{name} is not served"
                );
            }
        }
        for guide_page in &PAGES {
            let html = render(guide_page.markdown).html;
            for src in html.split("src=\"").skip(1) {
                let src = src.split('"').next().unwrap_or_default();
                let name = src.trim_start_matches("/help/");
                assert!(
                    IMAGES.iter().any(|(i, _)| *i == name),
                    "{} shows {src}, which is not served",
                    guide_page.file
                );
            }
        }
    }

    #[test]
    fn write_puts_the_pages_and_screenshots_in_the_site() {
        let site = std::env::temp_dir().join(format!("bear-down-help-{}", std::process::id()));
        write(&site).unwrap_or_else(|err| panic!("write: {err}"));
        assert!(site.join("help.html").is_file());
        assert!(site.join("help/rooting-guide.html").is_file());
        assert!(site.join("help/watching.html").is_file());
        assert!(site.join("help/standings-injuries-stats.html").is_file());
        assert!(site.join("help/how-we-pick.html").is_file());
        assert!(site.join("help/how-we-pick-proof.html").is_file());
        assert!(site.join("help/phone-watch-plan.png").is_file());
        std::fs::remove_dir_all(&site).ok();
    }

    /// The first spot where `text` holds UTF-8 that was decoded as Latin-1
    /// and saved again (mojibake), such as `â€¦` for `…`: an `â` followed by
    /// a C1 control, or an `Ã`.
    fn mojibake(text: &str) -> Option<usize> {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        chars.windows(2).find_map(|pair| {
            let [(at, first), (_, next)] = pair else {
                return None;
            };
            let garbled =
                *first == '\u{c3}' || (*first == '\u{e2}' && ('\u{80}'..='\u{9f}').contains(next));
            garbled.then_some(*at)
        })
    }

    #[test]
    fn mojibake_finds_a_double_encoded_ellipsis() {
        assert_eq!(mojibake("games\u{e2}\u{80}\u{a6}"), Some(5));
        assert_eq!(mojibake("A \u{c3}\u{a9}"), Some(2));
        assert_eq!(mojibake("games\u{2026} \u{2212}1.4% \u{e2}"), None);
    }

    /// `/help` serves the guide to fans, so a bad paste must not reach it
    /// (bytes `c3 a2 c2 80 c2 a6` showed after "Loading this week's games").
    #[test]
    fn guide_has_no_mojibake() {
        for guide_page in &PAGES {
            if let Some(at) = mojibake(guide_page.markdown) {
                let line = guide_page.markdown[..at].lines().count();
                panic!("docs/user/{} line {line} holds mojibake", guide_page.file);
            }
        }
    }
}
