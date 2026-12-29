//! The site's pages as Dioxus components, rendered to whole HTML documents
//! at build time (WEB-201: every word is in the HTML; the site ships no
//! JavaScript).

use design_system_copyright::{html, this_year};
use dioxus::prelude::*;

use crate::apps::App;
use crate::content::{Doc, Item, Section};
use crate::{Features, SITE_NAME, SITE_URL, SPONSOR_URL};

/// `LinkedIn`, the one outside profile the site links to. Applications never
/// link to GitHub (AGENTS.md, Jim 2026-12-05).
pub const LINKEDIN: &str = "https://www.linkedin.com/in/jimhillr/";

/// A link to the sponsorship portal: `page` is an app's portal page (such
/// as `bear-down`) or empty for the list of apps, and `from` the placement
/// tag the portal books the sponsorship under (`pay_core`'s `Placement`).
#[must_use]
pub fn sponsor_link(page: &str, from: &str) -> String {
    format!("{SPONSOR_URL}/{page}?from={from}")
}

/// What sponsoring pays for, the same promise the public jimhillr site
/// makes (Jim, 2026-12-08: sponsorships support the whole suite; the app a
/// sponsor picks is for tracking, never a promise where the money goes).
pub const SPONSOR_NOTE: &str = "Every app is free, with no ads and no selling your data. Sponsors pay for the whole suite: hosting, upkeep and new features. You pick an app when you sponsor so I can see what brings people in, but the money isn't set aside for that app.";

/// The design system theme: jimhillr, the look every jimhillr app shares
/// unless it names another (`design_system/README.md`).
pub const THEME: &str = "jimhillr";

/// One page of the site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Resume,
    NotFound,
}

impl Page {
    /// Every page, in sitemap order.
    pub const ALL: [Page; 3] = [Page::Home, Page::Resume, Page::NotFound];

    /// The path it is served at.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Page::Home => "/",
            Page::Resume => "/resume",
            Page::NotFound => "/404",
        }
    }

    /// The file it is written to in the build output.
    #[must_use]
    pub fn file(self) -> &'static str {
        match self {
            Page::Home => "index.html",
            Page::Resume => "resume.html",
            Page::NotFound => "404.html",
        }
    }

    /// The Markdown copy's path (WEB-203); the 404 page has none.
    #[must_use]
    pub fn markdown(self) -> Option<&'static str> {
        match self {
            Page::Home => Some("/index.md"),
            Page::Resume => Some("/resume.md"),
            Page::NotFound => None,
        }
    }

    /// Whether search engines and the sitemap list it.
    #[must_use]
    pub fn indexed(self) -> bool {
        self != Page::NotFound
    }

    /// Its absolute canonical URL.
    #[must_use]
    pub fn url(self) -> String {
        format!("{SITE_URL}{}", self.path())
    }
}

/// The two content files every page draws on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    pub home: Doc,
    pub resume: Doc,
    /// The projects section's apps, most complete first.
    pub apps: Vec<App>,
    /// Which unreleased parts the pages show.
    pub features: Features,
}

/// Render `page` as a complete HTML document.
#[must_use]
pub fn document(page: Page, content: &Content) -> String {
    let (title, description) = match page {
        Page::Home => (
            SITE_NAME.to_string(),
            content.home.description().to_string(),
        ),
        Page::Resume => (
            format!("Resume · {SITE_NAME}"),
            content.resume.description().to_string(),
        ),
        Page::NotFound => (
            format!("Page not found · {SITE_NAME}"),
            "That page isn't here. Jim Hill's home page and resume are one click away.".to_string(),
        ),
    };
    let home = content.home.clone();
    let sponsor = content.features.sponsor;
    let resume = content.resume.clone();
    let body = match page {
        Page::Home => {
            let roles = resume
                .block
                .field("Roles")
                .unwrap_or_default()
                .replace(", ", " · ");
            dioxus_ssr::render_element(
                rsx! { HomePage { doc: home, roles, apps: content.apps.clone(), sponsor } },
            )
        }
        Page::Resume => dioxus_ssr::render_element(rsx! { ResumePage { doc: resume, sponsor } }),
        Page::NotFound => dioxus_ssr::render_element(rsx! { NotFoundPage { sponsor } }),
    };
    let head = head(page, &title, &description, content);
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\" data-theme=\"{THEME}\">\n<head>\n{}\n</head>\n<body>\n{body}\n</body>\n</html>\n",
        head.join("\n")
    )
}

/// The `<head>` elements of `page`, one per line.
fn head(page: Page, title: &str, description: &str, content: &Content) -> Vec<String> {
    let mut head = vec![
        r#"<meta charset="utf-8">"#.to_string(),
        r#"<meta name="viewport" content="width=device-width, initial-scale=1">"#.to_string(),
        format!("<title>{}</title>", escape(title)),
        format!(
            r#"<meta name="description" content="{}">"#,
            escape(description)
        ),
        r##"<meta name="theme-color" content="#16233f">"##.to_string(),
        format!(
            r#"<link rel="icon" href="{}" type="image/svg+xml">"#,
            crate::favicon::svg()
        ),
        format!(
            r#"<link rel="apple-touch-icon" href="{}">"#,
            crate::favicon::touch()
        ),
        r#"<link rel="stylesheet" href="/tokens.css">"#.to_string(),
        r#"<link rel="stylesheet" href="/base.css">"#.to_string(),
        r#"<link rel="stylesheet" href="/style.css">"#.to_string(),
    ];
    if page.indexed() {
        let url = page.url();
        head.extend([
            format!(r#"<link rel="canonical" href="{url}">"#),
            format!(r#"<meta property="og:title" content="{}">"#, escape(title)),
            format!(
                r#"<meta property="og:description" content="{}">"#,
                escape(description)
            ),
            format!(r#"<meta property="og:url" content="{url}">"#),
            r#"<meta property="og:type" content="profile">"#.to_string(),
            format!(r#"<meta property="og:image" content="{SITE_URL}/images/better-world.webp">"#),
            r#"<meta name="twitter:card" content="summary_large_image">"#.to_string(),
            format!(
                r#"<script type="application/ld+json">{}</script>"#,
                json_ld(page, content).replace("</", "<\\/")
            ),
        ]);
    } else {
        head.push(r#"<meta name="robots" content="noindex">"#.to_string());
    }
    if let Some(md) = page.markdown() {
        head.push(format!(
            r#"<link rel="alternate" type="text/markdown" href="{md}">"#
        ));
    }
    if page == Page::Home {
        head.push(
            r#"<link rel="preload" as="image" href="/images/headshot_2023.webp">"#.to_string(),
        );
    }
    head
}

/// The page's schema.org description (WEB-205).
#[must_use]
pub fn json_ld(page: Page, content: &Content) -> String {
    let person = serde_json::json!({
        "@type": "Person",
        "name": SITE_NAME,
        "url": Page::Home.url(),
        "image": format!("{SITE_URL}/images/headshot_2023.webp"),
        "jobTitle": content.resume.block.field("Roles").unwrap_or_default(),
        "sameAs": [LINKEDIN],
    });
    let value = match page {
        Page::Resume => serde_json::json!({
            "@context": "https://schema.org",
            "@type": "ProfilePage",
            "url": Page::Resume.url(),
            "name": format!("Resume · {SITE_NAME}"),
            "mainEntity": person,
        }),
        _ => serde_json::json!({
            "@context": "https://schema.org",
            "@graph": [
                {"@type": "WebSite", "name": SITE_NAME, "url": Page::Home.url()},
                person,
            ],
        }),
    };
    value.to_string()
}

/// Escape text for an HTML attribute or element.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The anchor a home page section is linked at: its title without "My ",
/// lower case ("My Projects" is `projects`).
#[must_use]
pub fn anchor(title: &str) -> String {
    title
        .trim_start_matches("My ")
        .to_lowercase()
        .replace(' ', "-")
}

#[component]
fn Header(sections: Vec<String>, sponsor: bool) -> Element {
    rsx! {
        a { href: "#main", class: "skip-link", "Skip to content" }
        header { class: "site-header",
            nav { "aria-label": "Site",
                a { href: "/", class: "brand",
                    img { src: crate::favicon::svg(), alt: "", width: "32", height: "32" }
                    "Jim Hill"
                }
                div { class: "nav-links",
                    for title in sections {
                        a { href: "/#{anchor(&title)}", "{title.trim_start_matches(\"My \")}" }
                    }
                    a { href: "/resume", "Resume" }
                    if sponsor {
                        a { href: sponsor_link("", "banner"), class: "ds-btn", "data-kind": "sponsor", "data-size": "sm", "Sponsor" }
                    }
                    a { href: LINKEDIN, rel: "me", class: "ds-btn outline", "data-size": "sm", "LinkedIn" }
                }
            }
        }
    }
}

#[component]
fn Footer(sponsor: bool) -> Element {
    rsx! {
        footer { class: "site-footer",
            div { class: "footer-cta",
                p { "Join me in building a better world." }
                nav { "aria-label": "Elsewhere",
                    a { href: LINKEDIN, rel: "me", class: "ds-btn", "data-tone": "sun", "Jim Hill on LinkedIn" }
                    a { href: "/resume", class: "ds-btn outline", "Jim Hill's resume" }
                    if sponsor {
                        a { href: sponsor_link("", "footer"), class: "ds-btn", "data-kind": "sponsor", "Sponsor my apps" }
                    }
                }
            }
            p { class: "fine", "No cookies, no trackers and no JavaScript on this site." }
            p { class: "fine", dangerous_inner_html: html(this_year()) }
        }
    }
}

#[component]
fn HomePage(doc: Doc, roles: String, apps: Vec<App>, sponsor: bool) -> Element {
    let tagline = doc.block.paragraphs.first().cloned().unwrap_or_default();
    let intro = doc.block.paragraphs.get(1).cloned();
    let sections: Vec<String> = doc.sections.iter().map(|s| s.title.clone()).collect();
    rsx! {
        Header { sections, sponsor }
        main { id: "main",
            section { class: "ds-sunrise hero",
                div { class: "hero-inner",
                    div { class: "hero-text",
                        p { class: "ds-eyebrow eyebrow", "{roles}" }
                        h1 { class: "ds-display", "{doc.title}" }
                        p { class: "tagline", "{tagline}" }
                        if let Some(intro) = intro {
                            p { class: "lede", "{intro}" }
                        }
                        div { class: "hero-actions",
                            a { href: "/resume", class: "ds-btn", "data-tone": "sun", "data-size": "lg", "Read my resume" }
                            a { href: LINKEDIN, rel: "me", class: "ds-btn outline", "data-size": "lg", "Connect on LinkedIn" }
                        }
                    }
                    img {
                        class: "hero-portrait",
                        src: "/images/headshot_2023.webp",
                        alt: "Jim Hill",
                        width: "240",
                        height: "240",
                        fetchpriority: "high",
                    }
                }
            }
            for section in doc.sections.iter().cloned() {
                if section.title == PROJECTS {
                    AppSection { section, apps: apps.clone(), sponsor }
                } else {
                    CardSection { section }
                }
            }
        }
        Footer { sponsor }
    }
}

#[component]
fn CardSection(section: Section) -> Element {
    let id = anchor(&section.title);
    rsx! {
        section { class: "cards", id: "{id}",
            div { class: "section-head",
                h2 { "{section.title}" }
                for paragraph in section.block.paragraphs.iter().cloned() {
                    p { "{paragraph}" }
                }
            }
            ul { class: "grid",
                for item in section.items.iter().cloned() {
                    li { Card { item } }
                }
            }
        }
    }
}

#[component]
fn Card(item: Item) -> Element {
    let icon = item.block.field("Icon").unwrap_or_default().to_string();
    let link = item.block.field("Link").map(str::to_string);
    let text = item.block.paragraphs.join(" ");
    let title = rsx! {
        if let Some(href) = link {
            a { href: "{href}", "{item.title}" }
        } else {
            "{item.title}"
        }
    };
    rsx! {
        article { class: "ds-card card",
            img {
                class: "ds-app-icon",
                src: "/icons/{icon}.svg",
                alt: "",
                width: "64",
                height: "64",
                loading: "lazy",
                decoding: "async",
            }
            div {
                h3 { {title} }
                p { "{text}" }
            }
        }
    }
}

#[component]
fn ResumePage(doc: Doc, sponsor: bool) -> Element {
    let roles = doc.block.field("Roles").unwrap_or_default().to_string();
    rsx! {
        Header { sections: Vec::new(), sponsor }
        main { id: "main", class: "resume",
            div { class: "ds-band resume-hero",
                div { class: "resume-head",
                    img {
                        class: "headshot",
                        src: "/images/headshot_2023.webp",
                        alt: "Jim Hill",
                        width: "160",
                        height: "160",
                    }
                    div {
                        h1 { "{doc.title}" }
                        p { class: "roles", "{roles}" }
                        p {
                            a { href: LINKEDIN, rel: "me", class: "ds-btn", "data-tone": "sun", "data-size": "sm", "Jim Hill on LinkedIn" }
                        }
                    }
                }
            }
            div { class: "resume-body",
                for section in doc.sections.iter().cloned() {
                    ResumeSection { section }
                }
            }
        }
        Footer { sponsor }
    }
}

#[component]
fn ResumeSection(section: Section) -> Element {
    let skills = section.title == "Skills";
    rsx! {
        section { class: if skills { "ds-card resume-section skills" } else { "ds-card resume-section" },
            h2 { "{section.title}" }
            for paragraph in section.block.paragraphs.iter().cloned() {
                p { "{paragraph}" }
            }
            div { class: "entries",
                for item in section.items.iter().cloned() {
                    ResumeItem { item }
                }
            }
        }
    }
}

#[component]
fn ResumeItem(item: Item) -> Element {
    let org = item.block.field("Organization").map(str::to_string);
    let years = item.block.field("Years").map(str::to_string);
    let note = item.block.field("Note").map(str::to_string);
    rsx! {
        article { class: "entry",
            div { class: "entry-head",
                h3 {
                    "{item.title}"
                    if let Some(org) = org {
                        span { class: "org", "{org}" }
                    }
                }
                if let Some(years) = years {
                    p { class: "ds-pill years", "data-tone": "info", "{years}" }
                }
            }
            if let Some(note) = note {
                p { class: "note", "{note}" }
            }
            for paragraph in item.block.paragraphs.iter().cloned() {
                p { "{paragraph}" }
            }
            if !item.block.bullets.is_empty() {
                ul {
                    for bullet in item.block.bullets.iter().cloned() {
                        li { "{bullet}" }
                    }
                }
            }
        }
    }
}

#[component]
fn NotFoundPage(sponsor: bool) -> Element {
    rsx! {
        Header { sections: Vec::new(), sponsor }
        main { id: "main", class: "not-found",
            h1 { "Page not found" }
            p { "That page isn't here. Try the home page or the resume." }
            p { class: "hero-actions",
                a { href: "/", class: "ds-btn", "Jim Hill's home page" }
                a { href: "/resume", class: "ds-btn", "data-tone": "ghost", "Jim Hill's resume" }
            }
        }
        Footer { sponsor }
    }
}

/// The home page section the product apps fill.
pub const PROJECTS: &str = "My Projects";

#[component]
fn AppSection(section: Section, apps: Vec<App>, sponsor: bool) -> Element {
    let id = anchor(&section.title);
    rsx! {
        section { class: "cards", id: "{id}",
            div { class: "section-head",
                h2 { "{section.title}" }
                for paragraph in section.block.paragraphs.iter().cloned() {
                    p { "{paragraph}" }
                }
            }
            ul { class: "grid",
                for app in apps {
                    li { AppCard { app, sponsor } }
                }
            }
            if sponsor {
                aside { class: "ds-card sponsor-note", "aria-labelledby": "sponsor-heading",
                    div {
                        h3 { id: "sponsor-heading", "Like these apps? Sponsor them." }
                        p { "{SPONSOR_NOTE}" }
                    }
                    a { href: sponsor_link("", "banner"), class: "ds-btn", "data-kind": "sponsor", "data-size": "lg", "Choose an app to sponsor" }
                }
            }
        }
    }
}

#[component]
fn AppCard(app: App, sponsor: bool) -> Element {
    let icon = if app.icon.is_some() {
        format!("/icons/{}", app.icon_file)
    } else {
        "/favicon.svg".to_string()
    };
    let title = rsx! {
        if let Some(href) = app.url.clone() {
            a { href: "{href}", "{app.name}" }
        } else {
            "{app.name}"
        }
    };
    rsx! {
        article { class: "ds-card card app",
            img {
                class: "ds-app-icon",
                src: "{icon}",
                alt: "",
                width: "64",
                height: "64",
                loading: "lazy",
                decoding: "async",
            }
            div {
                h3 { {title} }
                span { class: "ds-pill", "data-tone": app.stage.tone(), "data-stage": app.stage.slug(), "{app.stage.label()}" }
                p { "{app.tagline}" }
                if let Some(page) = app.sponsor.clone().filter(|_| sponsor) {
                    a { href: sponsor_link(&page, "banner"), class: "sponsor-link", "Sponsor {app.name}" }
                }
            }
        }
    }
}
