//! Build the whole site into a temporary folder and check what it serves.

use std::fs;
use std::path::PathBuf;

use design_system_copyright::{html, this_year};
use me::Features;
use me::site::{self, Deploy, Paths};

fn build(name: &str) -> PathBuf {
    build_with(name, Features::PUBLIC)
}

fn build_with(name: &str, features: Features) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out = std::env::temp_dir().join(format!("jimhillr-me-test-{name}-{}", std::process::id()));
    let paths = Paths {
        content: root.join("content"),
        assets: root.join("assets"),
        out: out.clone(),
        repo: root.parent().map_or_default(Into::into),
    };
    let deploy = Deploy {
        commit: "0123456789abcdef".into(),
        deployed_at: "2026-12-07T18:00:00Z".into(),
        run: String::new(),
        features,
    };
    let result = site::build(&paths, &deploy);
    assert!(result.is_ok(), "build failed: {result:?}");
    out
}

fn read(out: &std::path::Path, file: &str) -> String {
    fs::read_to_string(out.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

const PAGES: [&str; 3] = ["index.html", "resume.html", "404.html"];

#[test]
fn home_page_has_every_card() {
    let out = build("home");
    let home = read(&out, "index.html");
    assert!(home.contains(">Jim Hill</h1>"));
    assert!(home.contains(r#"<link rel="stylesheet" href="/tokens.css">"#));
    // The tab icon and the header mark are the same versioned "hi" file, so
    // a browser never keeps showing an old cached favicon.
    let icon = me::favicon::svg();
    assert!(home.contains(&format!(r#"<link rel="icon" href="{icon}""#)));
    assert!(home.contains(&format!(r#"class="brand"><img src="{icon}""#)));
    assert!(home.contains("Be better, build better."));
    for section in ["My Passion", "My Projects", "My Hobbies"] {
        assert!(home.contains(&format!("<h2>{section}</h2>")), "{section}");
    }
    assert_eq!(home.matches("class=\"ds-card card\"").count(), 10);
    // Every passion and hobby card wears a favicon-system tile, no photos.
    assert_eq!(home.matches("src=\"/icons/").count(), 10 + me::apps::SHOWN);
    assert!(home.contains("src=\"/icons/fitness.svg\""));
    // The projects section: the six most complete product apps, each with
    // its favicon, from their docs/public.toml and docs/favicon.svg.
    assert_eq!(
        home.matches("class=\"ds-card card app\"").count(),
        me::apps::SHOWN
    );
    assert!(home.contains(">Bear Down</a>"));
    assert!(
        !home.contains("/favicon.svg\" alt=\"\" width=\"64\""),
        "an app without its icon"
    );
}

#[test]
fn home_nav_links_land_on_their_sections() {
    let out = build("nav");
    let home = read(&out, "index.html");
    for anchor in ["passion", "projects", "hobbies"] {
        assert!(
            home.contains(&format!(r#"href="/#{anchor}""#)),
            "{anchor} link"
        );
        assert!(
            home.contains(&format!(r#"id="{anchor}""#)),
            "{anchor} section"
        );
    }
    assert!(home.contains("Engineer · Educator · Entrepreneur"));
}

#[test]
fn every_page_links_the_resume() {
    let out = build("links");
    for page in PAGES {
        assert!(read(&out, page).contains(r#"href="/resume""#), "{page}");
    }
    let resume = read(&out, "resume.html");
    for heading in [
        "Summary",
        "Experience as an Engineer",
        "Experience as an Educator",
        "Experience as an Entrepreneur",
        "Education",
        "Skills",
    ] {
        assert!(resume.contains(&format!("<h2>{heading}</h2>")), "{heading}");
    }
}

#[test]
fn pages_meet_the_web_standard_in_html() {
    let out = build("web-html");
    let mut titles = Vec::new();
    for page in PAGES {
        let html = read(&out, page);
        assert!(
            html.starts_with("<!DOCTYPE html>\n<html lang=\"en\" data-theme=\"jimhillr\">"),
            "{page}"
        );
        assert!(html.contains("<meta charset=\"utf-8\">"), "{page}");
        assert_eq!(html.matches("<h1").count(), 1, "{page}: one h1");
        assert!(html.contains("<main"), "{page}: main landmark");
        assert!(!html.contains("<script src"), "{page}: no JavaScript");
        let title = html
            .split("<title>")
            .nth(1)
            .and_then(|t| t.split("</title>").next());
        titles.push(title.unwrap_or_default().to_string());
        let description = html
            .split("<meta name=\"description\" content=\"")
            .nth(1)
            .and_then(|d| d.split('"').next())
            .unwrap_or_default();
        assert!(
            (70..=160).contains(&description.len()),
            "{page}: description is {} chars",
            description.len()
        );
        for img in html.split("<img ").skip(1) {
            assert!(
                img.contains("alt=") && img.contains("width=") && img.contains("height="),
                "{page}: {img}"
            );
        }
    }
    titles.dedup();
    assert_eq!(titles.len(), 3, "unique titles");
    assert!(read(&out, "404.html").contains("noindex"));
}

#[test]
fn pages_meet_the_web_standard_in_files() {
    let out = build("web-files");
    for page in ["index.html", "resume.html"] {
        let html = read(&out, page);
        for tag in [
            "rel=\"canonical\"",
            "og:title",
            "og:image",
            "application/ld+json",
            "text/markdown",
        ] {
            assert!(html.contains(tag), "{page}: {tag}");
        }
        let ld = html
            .split("<script type=\"application/ld+json\">")
            .nth(1)
            .and_then(|s| s.split("</script>").next())
            .unwrap_or_default();
        assert!(
            serde_json::from_str::<serde_json::Value>(ld).is_ok(),
            "{page}: JSON-LD parses"
        );
    }
    let robots = read(&out, "robots.txt");
    assert!(robots.contains("User-agent: GPTBot\nDisallow: /"));
    assert!(robots.contains("Sitemap: https://me.jimhillr.com/sitemap.xml"));
    let sitemap = read(&out, "sitemap.xml");
    assert!(sitemap.contains("<loc>https://me.jimhillr.com/resume</loc>"));
    assert!(!sitemap.contains("404"));
    assert!(read(&out, "llms.txt").starts_with("# Jim Hill\n\n> "));
    assert!(read(&out, "resume.md").starts_with("# Jim Hill"));
}

#[test]
fn status_files_are_written() {
    let out = build("status");
    for probe in ["livez", "readyz", "startupz"] {
        assert_eq!(read(&out, probe), "ok\n");
    }
    let health: serde_json::Value =
        serde_json::from_str(&read(&out, "healthz")).unwrap_or_default();
    assert_eq!(health["status"], "pass");
    let info: serde_json::Value = serde_json::from_str(&read(&out, "infoz")).unwrap_or_default();
    assert_eq!(info["commit"], "0123456789abcdef");
    assert_eq!(info["serviceId"], "me");
    let headers = read(&out, "_headers");
    assert!(
        headers.contains(
            "/healthz\n  Content-Type: application/health+json\n  Cache-Control: no-store"
        )
    );
    assert!(headers.contains(
        "/infoz\n  Content-Type: application/json\n  Cache-Control: public, max-age=300"
    ));
}

#[test]
fn no_private_details_or_github_links() {
    let out = build("privacy");
    for file in [
        "index.html",
        "resume.html",
        "404.html",
        "index.md",
        "resume.md",
        "llms.txt",
    ] {
        let text = read(&out, file).to_lowercase();
        assert!(!text.contains("github.com"), "{file} links to GitHub");
        assert!(!text.contains("mailto:"), "{file} has an email link");
        assert!(
            !text.contains("@gmail") && !text.contains("tel:"),
            "{file} has contact details"
        );
        let digits: Vec<char> = text.chars().filter(char::is_ascii_digit).collect();
        let phone_like = text
            .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .any(|w| w.chars().filter(char::is_ascii_digit).count() == 10 && w.len() >= 12);
        assert!(
            !phone_like,
            "{file} has something like a phone number ({} digits)",
            digits.len()
        );
    }
    let headers = read(&out, "_headers");
    assert!(headers.contains("Content-Security-Policy: default-src 'none';"));
    assert!(!headers.contains("script-src"));
    assert!(headers.contains("frame-ancestors 'none'"));
}

#[test]
fn a_card_naming_a_missing_icon_fails_the_build() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let tmp = std::env::temp_dir().join(format!("jimhillr-me-test-missing-{}", std::process::id()));
    let content = tmp.join("content");
    assert!(fs::create_dir_all(&content).is_ok());
    let _ = fs::write(
        content.join("home.md"),
        "# Jim Hill\n\n## Row\n\n### Card\n\nText.\n\nIcon: nope\n",
    );
    let _ = fs::copy(root.join("content/resume.md"), content.join("resume.md"));
    let paths = Paths {
        content,
        assets: root.join("assets"),
        out: tmp.join("out"),
        repo: root.parent().map_or_default(Into::into),
    };
    let err = site::build(&paths, &Deploy::default());
    assert!(err.is_err_and(|e| e.to_string().contains("missing icon nope")));
}

#[test]
fn every_page_has_this_years_copyright() {
    let out = build("copyright");
    for page in PAGES {
        let text = read(&out, page);
        let (_, footer) = text.split_once("<footer").unwrap_or_default();
        assert!(footer.contains(&html(this_year())), "{page}");
    }
}

#[test]
fn every_page_asks_for_sponsors_with_a_placement_tag() {
    let out = build_with("sponsor", Features::PREVIEW);
    let portal = me::SPONSOR_URL;
    for page in PAGES {
        let html = read(&out, page);
        assert!(
            html.contains(&format!(r#"href="{portal}/?from=banner""#)),
            "{page}: header link"
        );
        assert!(
            html.contains(&format!(r#"href="{portal}/?from=footer""#)),
            "{page}: footer link"
        );
    }
    let home = read(&out, "index.html");
    // Bear Down takes sponsorship on the portal, so its card links its page.
    assert!(home.contains(&format!(
        r#"href="{portal}/bear-down?from=banner" class="sponsor-link">Sponsor Bear Down</a>"#
    )));
    // The whole suite, never a promise the money goes to the picked app,
    // and never the words tip or donation (Jim, 2026-12-08).
    assert!(home.contains("Sponsors pay for the whole suite"));
    assert!(
        home.contains("isn&#39;t set aside for that app")
            || home.contains("isn't set aside for that app")
    );
    let lower = home.to_lowercase();
    assert!(!lower.contains("donat") && !lower.contains(" tip"));
    assert!(read(&out, "llms.txt").contains(&format!("({portal}/?from=other)")));
}

/// The sponsor buttons stay off the public site until the portal takes
/// live payments; only a preview build has them (Jim, 2026-12-12: "only I
/// can see them when testing").
#[test]
fn public_build_has_no_sponsor_buttons() {
    let out = build("public");
    for file in PAGES.iter().copied().chain(["llms.txt", "index.md"]) {
        let text = read(&out, file);
        assert!(
            !text.contains(me::SPONSOR_URL),
            "{file} links to the sponsor portal"
        );
        assert!(!text.contains(r#"data-kind="sponsor""#), "{file}");
    }
}

/// The rules of `css` outside `@media print`, as (selectors, declarations).
fn screen_rules(css: &str) -> Vec<(String, String)> {
    let screen = css.split("@media print").next().unwrap_or_default();
    screen
        .split('}')
        .filter_map(|rule| rule.rsplit_once('{'))
        .map(|(before, body)| {
            let selector = before.rsplit(['{', '/']).next().unwrap_or_default();
            (selector.trim().to_string(), body.trim().to_string())
        })
        .collect()
}

/// A phone once lost Resume and every section link, because the narrow
/// layout hid them (visitor audit, 2026-12-28).
#[test]
fn no_screen_size_hides_a_header_link() {
    let out = build("phone-header");
    let rules = screen_rules(&read(&out, "style.css"));
    let header: Vec<_> = rules
        .iter()
        .filter(|(s, _)| {
            ["site-header", "nav-links", "brand"]
                .iter()
                .any(|c| s.contains(c))
        })
        .collect();
    assert!(header.len() > 5, "found the header's rules: {header:?}");
    for (selector, body) in &header {
        for hidden in ["display: none", "visibility: hidden"] {
            assert!(!body.contains(hidden), "{selector} is hidden: {body}");
        }
    }
    // Links that don't fit wrap to another row instead of overflowing.
    assert!(
        header
            .iter()
            .any(|(s, b)| s == ".nav-links" && b.contains("flex-wrap: wrap")),
        "the links wrap on a phone"
    );
    // A finger gets 44px (the brand and every link).
    for link in [".brand", ".nav-links a, .nav-links .ds-btn[data-size]"] {
        assert!(
            header
                .iter()
                .any(|(s, b)| s == link && b.contains("min-height: 44px")),
            "{link} is tall enough to tap"
        );
    }
}

#[test]
fn every_page_can_skip_to_its_content() {
    let out = build("skip");
    for page in PAGES {
        let html = read(&out, page);
        let skip = html.find(r##"href="#main""##);
        let header = html.find("<header");
        assert!(skip.is_some() && skip < header, "{page}: skip link first");
        assert_eq!(html.matches(r#"<main id="main""#).count(), 1, "{page}");
    }
}
