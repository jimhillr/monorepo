//! The files Cloudflare serves without running the Worker: the icons the
//! pages name, `robots.txt`'s sitemap, and the same security headers as the
//! Worker's own answers.

use std::error::Error;

use pay_core::Placement;
use sponsor::catalog::Catalog;
use sponsor::pages::{self, Site};
use sponsor::routes::SECURITY_HEADERS;

const SITE: Site<'static> = Site {
    origin: "https://sponsor.jimhillr.com",
    year: 2027,
};
const MISE: &str = include_str!("../mise.toml");
const HEADERS: &str = include_str!("../static/_headers");
const ROBOTS: &str = include_str!("../static/robots.txt");

/// The paths `wrangler.toml` serves as files.
fn served_as_files() -> Result<Vec<String>, Box<dyn Error>> {
    let config: toml::Table = include_str!("../wrangler.toml").parse()?;
    let paths = config
        .get("assets")
        .and_then(|assets| assets.get("run_worker_first"))
        .and_then(toml::Value::as_array)
        .ok_or("no run_worker_first")?;
    Ok(paths
        .iter()
        .filter_map(|path| path.as_str()?.strip_prefix('!'))
        .map(str::to_owned)
        .collect())
}

#[test]
fn the_portal_serves_its_own_icons() -> Result<(), Box<dyn Error>> {
    let home = pages::index(SITE, &Catalog::committed()?, Placement::Direct);
    assert!(home.contains(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#));
    assert!(home.contains(r#"<link rel="apple-touch-icon" href="/apple-touch-icon.png">"#));
    assert!(home.contains(r#"<img src="/icons/jimhillr.svg""#));
    assert!(MISE.contains("cp docs/favicon.svg public/favicon.svg\n"));
    assert!(MISE.contains("cp ../jimhillr/docs/favicon.svg public/icons/jimhillr.svg\n"));

    let ico = include_bytes!("../static/favicon.ico");
    assert!(ico.starts_with(&[0, 0, 1, 0]));
    let png = include_bytes!("../static/apple-touch-icon.png");
    assert!(png.starts_with(b"\x89PNG"));

    let files = served_as_files()?;
    for path in ["/favicon.svg", "/favicon.ico", "/apple-touch-icon.png"] {
        assert!(
            files.iter().any(|f| f == path),
            "the Worker runs for {path}"
        );
    }
    Ok(())
}

#[test]
fn files_carry_the_workers_security_headers() {
    let everywhere = HEADERS
        .split("\n\n")
        .find(|block| block.contains("\n/*\n"))
        .unwrap_or_default();
    for (name, value) in SECURITY_HEADERS {
        let line = format!("  {name}: {value}");
        assert!(everywhere.lines().any(|l| l == line), "no `{line}`");
    }
}

#[test]
fn the_sitemap_lists_every_page_once() -> Result<(), Box<dyn Error>> {
    let catalog = Catalog::committed()?;
    let xml = pages::sitemap(SITE.origin, &catalog, Some("2027-01-01T08:00:00Z"));
    for path in ["", "privacy"]
        .into_iter()
        .chain(catalog.apps.iter().map(|app| app.id.as_str()))
    {
        let url = format!(
            "<url><loc>{}/{path}</loc><lastmod>2027-01-01T08:00:00Z</lastmod></url>",
            SITE.origin
        );
        assert_eq!(xml.matches(&url).count(), 1, "{url}");
    }
    assert_eq!(xml.matches("<url>").count(), catalog.apps.len() + 2);
    assert!(!xml.contains("thanks"));
    assert!(!pages::sitemap(SITE.origin, &catalog, None).contains("lastmod"));
    let line = format!("Sitemap: {}/sitemap.xml", SITE.origin);
    assert!(ROBOTS.lines().any(|l| l == line));
    Ok(())
}

#[test]
fn a_shared_link_shows_the_pages_own_title() -> Result<(), Box<dyn Error>> {
    let catalog = Catalog::committed()?;
    for app in &catalog.apps {
        let page = pages::thanks(SITE, app);
        let (_, rest) = page.split_once("<title>").ok_or("no title")?;
        let (title, _) = rest.split_once("</title>").ok_or("no title")?;
        assert!(page.contains(&format!(r#"<meta property="og:title" content="{title}">"#)));
        let url = format!("{}/{}/thanks", SITE.origin, app.id);
        assert!(page.contains(&format!(r#"<meta property="og:url" content="{url}">"#)));
    }
    Ok(())
}
