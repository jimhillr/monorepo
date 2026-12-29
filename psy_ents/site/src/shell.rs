//! The parts every page shares: the head, the header and the footer.

use dioxus::prelude::*;

use crate::{MAIL, SITE_NAME, SITE_URL};

/// What a page's `<head>` needs.
#[derive(Debug, Clone, Default)]
pub struct Head {
    pub title: String,
    pub description: String,
    /// Its path, or none for a page nobody should index.
    pub path: Option<String>,
    /// The Markdown copy's path.
    pub markdown: Option<String>,
    /// The Open Graph picture's path.
    pub picture: String,
    /// Structured data (WEB-205).
    pub json_ld: Option<serde_json::Value>,
    /// The flip book's folder, on a book's page.
    pub reader: Option<String>,
}

/// What every page's footer needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fine {
    /// The year of the copyright line, taken when the site is built.
    pub year: String,
}

/// Escape text for an HTML attribute or element.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The copyright line, on every page (Jim, 2026-12-28, chose the name for
/// every site and product).
#[must_use]
pub fn copyright(year: &str) -> String {
    format!("© {year} Jim Hill")
}

/// A complete HTML document around `body`.
#[must_use]
pub fn document(head: &Head, fine: &Fine, body: &Element) -> String {
    let body = dioxus_ssr::render_element(body.clone());
    let year = fine.year.clone();
    let footer = dioxus_ssr::render_element(rsx! { Footer { year } });
    let header = dioxus_ssr::render_element(rsx! { Header {} });
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n{}\n</head>\n<body>\n{header}\n{body}\n{footer}\n</body>\n</html>\n",
        lines(head).join("\n")
    )
}

fn lines(head: &Head) -> Vec<String> {
    let title = escape(&head.title);
    let description = escape(&head.description);
    let mut out = vec![
        r#"<meta charset="utf-8">"#.to_string(),
        r#"<meta name="viewport" content="width=device-width, initial-scale=1">"#.to_string(),
        format!("<title>{title}</title>"),
        format!(r#"<meta name="description" content="{description}">"#),
        r##"<meta name="theme-color" content="#173d2a">"##.to_string(),
        r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#.to_string(),
        r#"<link rel="preload" href="/fonts/YoungSerif-Regular.ttf" as="font" type="font/ttf" crossorigin>"#.to_string(),
        r#"<link rel="stylesheet" href="/style.css">"#.to_string(),
    ];
    if let Some(path) = &head.path {
        out.extend([
            format!(r#"<link rel="canonical" href="{SITE_URL}{path}">"#),
            format!(r#"<meta property="og:title" content="{title}">"#),
            format!(r#"<meta property="og:description" content="{description}">"#),
            format!(r#"<meta property="og:url" content="{SITE_URL}{path}">"#),
            r#"<meta property="og:type" content="website">"#.to_string(),
            format!(r#"<meta property="og:site_name" content="{SITE_NAME}">"#),
            format!(
                r#"<meta property="og:image" content="{SITE_URL}{}">"#,
                head.picture
            ),
            r#"<meta name="twitter:card" content="summary">"#.to_string(),
        ]);
    } else {
        out.push(r#"<meta name="robots" content="noindex">"#.to_string());
    }
    if let Some(value) = &head.json_ld {
        out.push(format!(
            r#"<script type="application/ld+json">{}</script>"#,
            value.to_string().replace("</", "<\\/")
        ));
    }
    if let Some(markdown) = &head.markdown {
        out.push(format!(
            r#"<link rel="alternate" type="text/markdown" href="{markdown}">"#
        ));
    }
    if let Some(reader) = &head.reader {
        // Blocking on purpose, and a few bytes: it says a book is coming
        // before the first paint, so the strip never flashes and its later
        // pictures wait their turn.
        out.push(format!(r#"<script src="{reader}/soon.js"></script>"#));
        out.push(format!(
            r#"<script type="module" src="{reader}/start.js"></script>"#
        ));
    }
    out
}

#[component]
fn Header() -> Element {
    rsx! {
        a { href: "#main", class: "skip", "Skip to content" }
        header { class: "top",
            a { href: "/", class: "brand",
                img { src: "/favicon.svg", alt: "", width: "36", height: "36" }
                "{SITE_NAME}"
            }
            nav { "aria-label": "Site",
                a { href: "/#books", "Books" }
                a { href: "/#about", "About" }
            }
        }
    }
}

#[component]
fn Footer(year: String) -> Element {
    rsx! {
        footer { class: "bottom",
            p { class: "copyright", {copyright(&year)} }
            p { "No ads, no cookies and no tracking." }
            nav { "aria-label": "Small print",
                a { href: "/privacy", "Privacy" }
                a { href: "/#made", "How the books are made" }
                a { href: "mailto:{MAIL}", "Write to us" }
                a { href: "https://me.jimhillr.com", "Jim Hill" }
            }
        }
    }
}
