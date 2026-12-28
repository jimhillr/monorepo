use std::path::{Path, PathBuf};

use anyhow::Context;

use super::*;

const INDEX: &str = include_str!("../../../web/index.html");
const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/public/rooting.json");
/// The release's own steps, which name the pages they write.
const RELEASE: &str = include_str!("../../../cloudflare/mise.toml");

/// Every `.html` file under `dir`.
fn pages(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(pages(&path)?);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "html")
        {
            found.push(path);
        }
    }
    Ok(found)
}

/// Where Cloudflare Pages serves `file` of the site at `site`.
fn address(site: &Path, file: &Path) -> anyhow::Result<String> {
    let path = file.strip_prefix(site)?.with_extension("");
    let path = path.to_str().context("the path should be text")?;
    Ok(if path == "index" {
        "/".to_string()
    } else {
        format!("/{path}")
    })
}

/// Writes the site's pages into `site` as the release does, with no data
/// from nflverse, so nothing is downloaded.
fn write_site(site: &Path) -> anyhow::Result<()> {
    let at = |name: &str| site.join(name).to_string_lossy().into_owned();
    let none = at("no-such-file.csv");
    std::fs::write(site.join("index.html"), INDEX)?;
    crate::team_pages::tests::write_guides(site)?;
    let args = |list: &[&str]| {
        list.iter()
            .map(|arg| (*arg).to_string())
            .collect::<Vec<_>>()
    };
    crate::page::run(&crate::page::parse_args(args(&[
        "--guide",
        SAMPLE,
        "--index",
        &at("index.html"),
        "--site",
        &at(""),
    ]))?)?;
    crate::standings::run(&crate::standings::parse_args(args(&[
        "--out",
        &at("standings.html"),
        "--games",
        &none,
    ]))?)?;
    crate::injuries::run(&crate::injuries::parse_args(args(&[
        "--out",
        &at("injuries.html"),
        "--json",
        &at("injuries.json"),
        "--games",
        &none,
    ]))?)?;
    crate::stats::run(&crate::stats::parse_args(args(&[
        "--site",
        &at(""),
        "--games",
        &none,
        "--team-stats",
        &none,
        "--player-stats",
        &none,
    ]))?)?;
    crate::matchups::run(&crate::matchups::parse_args(args(&[
        "--site",
        &at(""),
        "--games",
        &none,
    ]))?)
}

/// The `"$site/….html"` files the release's steps name.
fn named_by_the_release() -> Vec<&'static str> {
    let mut names: Vec<&str> = RELEASE
        .split("\"$site/")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|name| name.ends_with(".html"))
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

#[test]
fn lists_every_page_the_release_writes_at_its_canonical_address() -> anyhow::Result<()> {
    // A new page of the release's own belongs in `write_site` too.
    assert_eq!(
        named_by_the_release(),
        ["index.html", "injuries.html", "standings.html"]
    );
    let site = std::env::temp_dir().join(format!("bear-down-sitemap-{}", std::process::id()));
    std::fs::create_dir_all(&site)?;
    write_site(&site)?;
    let sitemap = std::fs::read_to_string(site.join("sitemap.xml"))?;
    let files = pages(&site)?;
    for file in &files {
        let url = format!("{SITE_URL}{}", address(&site, file)?);
        assert_eq!(
            sitemap.matches(&format!("<loc>{url}</loc>")).count(),
            1,
            "{url}"
        );
        let html = std::fs::read_to_string(file)?;
        for tag in [
            "<html lang=\"en-US\"".to_string(),
            format!("<link rel=\"canonical\" href=\"{url}\">"),
            format!("<meta property=\"og:url\" content=\"{url}\">"),
            "<meta property=\"og:title\" content=\"".to_string(),
            "<meta property=\"og:description\" content=\"".to_string(),
            "<script type=\"application/ld+json\">".to_string(),
        ] {
            assert_eq!(html.matches(&tag).count(), 1, "{tag} on {url}");
        }
    }
    // And nothing else: a listed page that isn't there would be a 404.
    assert_eq!(sitemap.matches("<url>").count(), files.len());
    std::fs::remove_dir_all(&site)?;
    Ok(())
}

#[test]
fn only_pages_made_from_the_data_carry_the_build_date() -> anyhow::Result<()> {
    let guide: Guide = serde_json::from_str(&std::fs::read_to_string(SAMPLE)?)?;
    let sitemap = sitemap(&guide, &["DET"]);
    for (path, dated) in [
        ("/", true),
        ("/schedule", true),
        ("/teams/DET", true),
        ("/standings", true),
        ("/stats/CHI", true),
        ("/matchups", true),
        ("/matchups/CHI", true),
        ("/help", false),
        ("/help/watching", false),
        ("/money", false),
    ] {
        let entry = format!("<loc>{SITE_URL}{path}</loc>\n    <lastmod>2026-11-26</lastmod>");
        assert_eq!(sitemap.contains(&entry), dated, "{path}");
    }
    // A team or a week in the query is the same page, never listed.
    assert!(!sitemap.contains("?team") && !sitemap.contains("?week"));
    Ok(())
}
