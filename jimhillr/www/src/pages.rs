//! The site's pages as Dioxus components, rendered to whole HTML documents
//! at build time (WEB-201: every word is in the HTML; the site ships no
//! JavaScript).

use design_system_copyright::{html, this_year};
use dioxus::prelude::*;

use crate::catalog::{Listing, Stage};
use crate::{SITE_NAME, SITE_URL, SPONSOR_URL};

/// The design system theme the site uses: the jimhillr theme, which is
/// this site's look encoded for every app (design_system/README.md).
pub const THEME: &str = "jimhillr";

/// Jim's own site (the `me` product), linked from the footer.
pub const ME_URL: &str = "https://me.jimhillr.com";

/// Where security reports go: an address on our own domain, never a
/// personal inbox. The same address is the `Contact` in
/// `risk/docs/security.txt`.
pub const SECURITY_CONTACT: &str = "security@jimhillr.com";

/// The page's title and description, also used by `llms.txt`.
pub const TITLE: &str = "jimhillr: free, honest apps, built to stay that way";
pub const DESCRIPTION: &str = "Small, useful apps for learning, cooking, family history and football. Free, private, run for as little as possible, and paid for by sponsors, never by ads or your data.";

/// The four promises, as (heading, body). The home page and `index.md`
/// both read them.
pub const PROMISES: [(&str, &str); 4] = [
    (
        "Your trust comes first",
        "Your privacy, your data and your safety outrank speed, cost and features. We collect as little as we can, and we never sell it.",
    ),
    (
        "The lowest possible cost",
        "We run on free plans and lean code, so the apps stay free and a small sponsorship goes a long way.",
    ),
    (
        "Software for good",
        "We build things that help people learn, cook, remember and play, not things that farm attention.",
    ),
    (
        "Never enshittified",
        "No ads creeping in, no paywalls on what used to be free, no dark patterns. An app only gets better for the people who use it.",
    ),
];

/// One page of the site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    /// How to report a security problem: the `Policy` of every site's
    /// `/.well-known/security.txt` (`risk/docs/security.txt`, THR-014).
    Security,
    NotFound,
}

impl Page {
    /// Every page, in sitemap order.
    pub const ALL: [Page; 3] = [Page::Home, Page::Security, Page::NotFound];

    /// The file it is written to in the build output.
    #[must_use]
    pub fn file(self) -> &'static str {
        match self {
            Page::Home => "index.html",
            Page::Security => "security.html",
            Page::NotFound => "404.html",
        }
    }

    /// Whether search engines and the sitemap list it.
    #[must_use]
    pub fn indexed(self) -> bool {
        matches!(self, Page::Home | Page::Security)
    }

    /// Its address on the site, for `<link rel="canonical">` and the
    /// sitemap.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Page::Home => "/",
            Page::Security => "/security",
            Page::NotFound => "/404",
        }
    }
}

/// The portal's front page with a placement tag (`pay_core`'s `Placement`).
#[must_use]
pub fn sponsor_home(from: &str) -> String {
    format!("{SPONSOR_URL}/?from={from}")
}

/// Render `page` as a complete HTML document. `favicon` is the site's
/// icon, whose fingerprint goes in its link so browsers that keep
/// favicons apart from the page cache fetch a changed one.
///
/// The home page always carries every unreleased part, marked
/// `data-flag="<key>"`, and the edge Worker (`../www_worker`) removes each part
/// a visitor may not see (standards decision 0018, amendment of
/// 2026-12-12). The 404 page has no flagged parts, because the Worker
/// doesn't run for it.
#[must_use]
pub fn document(page: Page, listings: &[Listing], favicon: &str) -> String {
    let items = listings.to_vec();
    let (title, body) = match page {
        Page::Home => (
            TITLE.to_string(),
            dioxus_ssr::render_element(rsx! { HomePage { listings: items } }),
        ),
        Page::Security => (
            format!("Report a security problem · {SITE_NAME}"),
            dioxus_ssr::render_element(rsx! { SecurityPage {} }),
        ),
        Page::NotFound => (
            format!("Page not found · {SITE_NAME}"),
            dioxus_ssr::render_element(rsx! { NotFoundPage {} }),
        ),
    };
    let head = head(page, &title, listings, &fingerprint(favicon));
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\" data-theme=\"{THEME}\">\n<head>\n{}\n</head>\n<body>\n{body}\n</body>\n</html>\n",
        head.join("\n")
    )
}

/// A short, stable fingerprint of `text` (64-bit FNV-1a), for cache busting.
#[must_use]
pub fn fingerprint(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{:08x}", hash >> 32)
}

/// The `<head>` elements of `page`, one per line.
fn head(page: Page, title: &str, listings: &[Listing], icon_version: &str) -> Vec<String> {
    let mut head = vec![
        r#"<meta charset="utf-8">"#.to_string(),
        r#"<meta name="viewport" content="width=device-width, initial-scale=1">"#.to_string(),
        format!("<title>{}</title>", escape(title)),
        format!(
            r#"<meta name="description" content="{}">"#,
            escape(DESCRIPTION)
        ),
        r##"<meta name="theme-color" content="#16233f">"##.to_string(),
        format!(r#"<link rel="icon" href="/favicon.ico?v={icon_version}" sizes="32x32">"#),
        format!(r#"<link rel="icon" href="/favicon.svg?v={icon_version}" type="image/svg+xml">"#),
        format!(r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png?v={icon_version}">"#),
        r#"<link rel="stylesheet" href="/tokens.css">"#.to_string(),
        r#"<link rel="stylesheet" href="/base.css">"#.to_string(),
        r#"<link rel="stylesheet" href="/style.css">"#.to_string(),
    ];
    if page.indexed() {
        head.extend([
            format!(r#"<link rel="canonical" href="{SITE_URL}{}">"#, page.path()),
            format!(r#"<meta property="og:title" content="{}">"#, escape(title)),
            format!(
                r#"<meta property="og:description" content="{}">"#,
                escape(DESCRIPTION)
            ),
            format!(
                r#"<meta property="og:url" content="{SITE_URL}{}">"#,
                page.path()
            ),
            r#"<meta property="og:type" content="website">"#.to_string(),
        ]);
    }
    if page == Page::Home {
        head.extend([
            r#"<link rel="alternate" type="text/markdown" href="/index.md">"#.to_string(),
            format!(
                r#"<script type="application/ld+json">{}</script>"#,
                json_ld(listings).replace("</", "<\\/")
            ),
        ]);
    }
    if !page.indexed() {
        head.push(r#"<meta name="robots" content="noindex">"#.to_string());
    }
    head
}

/// The home page's schema.org description (WEB-205): the site, who runs
/// it, and every live or preview app.
#[must_use]
pub fn json_ld(listings: &[Listing]) -> String {
    let apps: Vec<serde_json::Value> = listings
        .iter()
        .filter_map(|l| {
            let url = l.entry.url.as_ref()?;
            Some(serde_json::json!({
                "@type": "SoftwareApplication",
                "name": l.entry.name,
                "description": l.entry.tagline,
                "url": url,
                "applicationCategory": "WebApplication",
                "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
            }))
        })
        .collect();
    serde_json::json!({
        "@context": "https://schema.org",
        "@graph": [
            {"@type": "WebSite", "name": SITE_NAME, "url": format!("{SITE_URL}/"), "description": DESCRIPTION},
            {"@type": "ItemList", "name": "The apps", "itemListElement": apps
                .into_iter()
                .enumerate()
                .map(|(i, item)| serde_json::json!({"@type": "ListItem", "position": i + 1, "item": item}))
                .collect::<Vec<_>>()},
        ],
    })
    .to_string()
}

/// Escape text for an HTML attribute or element.
#[must_use]
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The edge flag on every sponsor button and link.
const SPONSOR_FLAG: &str = "sponsor";

/// The header; `flagged` adds the flagged parts (pages the Worker runs for).
#[component]
fn Header(flagged: bool) -> Element {
    rsx! {
        header { class: "site-header",
            nav { "aria-label": "Site",
                a { href: "/", class: "brand",
                    img { src: "/favicon.svg", alt: "", width: "32", height: "32" }
                    span { "{SITE_NAME}" }
                }
                div { class: "nav-links",
                    a { href: "/#apps", "Apps" }
                    a { href: "/#promises", "Promises" }
                    a { href: "/#money", "Money" }
                    if flagged {
                        a { href: sponsor_home("banner"), class: "ds-btn", "data-kind": "sponsor", "data-size": "sm", "data-flag": SPONSOR_FLAG, "Sponsor" }
                    }
                }
            }
        }
    }
}

/// The footer; `flagged` adds the flagged parts.
#[component]
fn Footer(flagged: bool) -> Element {
    rsx! {
        footer { class: "site-footer",
            if flagged {
                div { class: "footer-cta", "data-flag": SPONSOR_FLAG,
                    p { "Every app here is free. Sponsors are why." }
                    a { href: sponsor_home("footer"), class: "ds-btn", "data-kind": "sponsor", "Sponsor an app" }
                }
            }
            p { class: "fine",
                "Made by "
                a { href: ME_URL, "Jim Hill" }
                ". No cookies, no trackers and no JavaScript on this page."
            }
            p { class: "fine", dangerous_inner_html: html(this_year()) }
        }
    }
}

#[component]
fn HomePage(listings: Vec<Listing>) -> Element {
    let live = listings
        .iter()
        .filter(|l| l.stage <= Stage::Preview)
        .count();
    let total = listings.len();
    rsx! {
        Header { flagged: true }
        main {
            section { class: "ds-sunrise",
                div { class: "wrap",
                    p { class: "ds-eyebrow eyebrow", "{total} apps · {live} you can use today · all free" }
                    h1 { class: "ds-display", "Useful apps. Free, honest, and built to stay that way." }
                    p { class: "lede",
                        "We make small, useful software and run it for as little as it costs. No ads, no tracking, no selling your data, and no bait-and-switch later. Sponsors keep the lights on."
                    }
                    div { class: "actions",
                        a { href: "#apps", class: "ds-btn", "data-tone": "sun", "See the apps" }
                        a { href: sponsor_home("banner"), class: "ds-btn", "data-kind": "sponsor", "data-flag": SPONSOR_FLAG, "Sponsor an app" }
                    }
                }
            }
            section { id: "apps", class: "page",
                div { class: "section-head",
                    h2 { "The apps" }
                    p { "Everything we're making, where it stands and what's coming next." }
                }
                ul { class: "ds-grid",
                    for listing in listings.iter() {
                        Card { key: "{listing.icon_file}", listing: listing.clone() }
                    }
                }
            }
            section { class: "ds-band", "data-flag": SPONSOR_FLAG,
                div { class: "wrap band-inner",
                    div {
                        h2 { "Sponsor the apps you use" }
                        p {
                            "Our apps are free for everyone. Sponsorships keep the whole suite running: hosting, upkeep and new features. Pick the app that brought you here, so we know what people find useful."
                        }
                    }
                    a { href: sponsor_home("banner"), class: "ds-btn", "data-kind": "sponsor", "data-size": "lg", "Choose an app to sponsor" }
                }
            }
            section { id: "promises", class: "page",
                div { class: "section-head",
                    h2 { "What we promise" }
                    p { "Four rules every app here is built on. They come before speed, features and money." }
                }
                ol { class: "tiles",
                    for (n, (heading, body)) in PROMISES.iter().enumerate() {
                        li { key: "{n}", class: "ds-tile",
                            span { class: "ds-tile-number", "aria-hidden": "true", "{n + 1}" }
                            h3 { "{heading}" }
                            p { "{body}" }
                        }
                    }
                }
            }
            section { id: "money", class: "page money",
                div { class: "wrap",
                    h2 { "Where the money goes" }
                    p {
                        "Every app is free to use. Sponsorships pay for the whole suite: hosting, upkeep and new features. You pick an app when you sponsor so we can see what brings people here, but the money isn't set aside for that app. Nothing goes to ads, and we never sell data to make up the difference."
                    }
                    p { class: "soon",
                        span { class: "ds-pill", "data-tone": "neutral", "Coming soon" }
                        " Open books: what the apps cost to run and what sponsors pay, in plain numbers."
                    }
                    a { href: sponsor_home("money-page"), class: "ds-btn", "data-kind": "sponsor", "data-flag": SPONSOR_FLAG, "Sponsor an app" }
                }
            }
        }
        Footer { flagged: true }
    }
}

#[component]
fn Card(listing: Listing) -> Element {
    let entry = &listing.entry;
    let stage = listing.stage;
    let icon = format!("/icons/{}", listing.icon_file);
    let sponsor = listing.sponsor_link(SPONSOR_URL);
    let alt = format!("{} icon", entry.name);
    rsx! {
        li { class: "ds-card",
            div { class: "card-top",
                img { class: "ds-app-icon", src: "{icon}", alt: "{alt}", width: "64", height: "64", loading: "lazy" }
                div {
                    h3 {
                        if let Some(url) = &entry.url {
                            a { href: "{url}", "{entry.name}" }
                        } else {
                            "{entry.name}"
                        }
                    }
                    span { class: "ds-pill", "data-tone": stage.tone(), "data-stage": stage.slug(), "{stage}" }
                }
            }
            p { class: "tagline", "{entry.tagline}" }
            p { class: "next",
                strong { "Next: " }
                "{entry.next}"
            }
            if entry.url.is_some() || sponsor.is_some() {
                // With only a sponsor button, the row goes with it.
                div { class: "card-actions", "data-flag": entry.url.is_none().then_some(SPONSOR_FLAG),
                    if let Some(url) = &entry.url {
                        a { href: "{url}", class: "ds-btn", "data-tone": "ghost", "data-size": "sm", "Open" }
                    }
                    if let Some(link) = &sponsor {
                        a { href: "{link}", class: "ds-btn", "data-kind": "sponsor", "data-size": "sm", "data-flag": SPONSOR_FLAG, "Sponsor {entry.name}" }
                    }
                }
            }
        }
    }
}

#[component]
fn SecurityPage() -> Element {
    let mailto = format!("mailto:{SECURITY_CONTACT}");
    rsx! {
        Header { flagged: false }
        main { class: "page",
            div { class: "wrap",
                h1 { "Report a security problem" }
                p {
                    "If you find a way to see or change someone else's data, sign in as someone else, or take any of our apps down, please email "
                    a { href: "{mailto}", "{SECURITY_CONTACT}" }
                    ". Don't post it in public until it's fixed."
                }
                h2 { "What to send" }
                ul {
                    li { "Which app or address is affected." }
                    li { "How to make it happen again, step by step." }
                    li { "What someone could do with it." }
                    li { "If you found a leaked password or key, where it is. Don't send the secret itself." }
                }
                h2 { "Please" }
                ul {
                    li { "Test only with your own accounts and data." }
                    li { "Don't slow down or break the apps for other people." }
                    li { "Give us a fair chance to fix it before you tell anyone else." }
                }
                h2 { "What we do" }
                p {
                    "Every report is read and answered. This is a small, free project, so there is no bounty today and no fixed response time. Problems that could hurt the people who use our apps come first."
                }
                h2 { "What's covered" }
                p {
                    "Every app and site on jimhillr.com. The services we build on, such as Cloudflare and Auth0, have their own reporting programs."
                }
                p { class: "fine",
                    "Every site also lists this address at "
                    code { "/.well-known/security.txt" }
                    "."
                }
            }
        }
        Footer { flagged: false }
    }
}

#[component]
fn NotFoundPage() -> Element {
    rsx! {
        Header { flagged: false }
        main { class: "not-found",
            h1 { "That page isn't here" }
            p {
                a { href: "/", "See every app" }
                "."
            }
        }
        Footer { flagged: false }
    }
}
