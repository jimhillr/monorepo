//! Build the real site from the repository and check what it serves.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use www::catalog::{self, Stage};
use www::site::{self, Deploy, Paths};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn build(name: &str) -> PathBuf {
    let out = std::env::temp_dir().join(format!("jimhillr-www-{name}-{}", std::process::id()));
    let paths = Paths {
        repo: root().join("../.."),
        assets: root().join("assets"),
        out: out.clone(),
    };
    let deploy = Deploy {
        commit: "abc123".into(),
        deployed_at: "2026-12-08T05:00:00Z".into(),
        run: String::new(),
    };
    site::build(&paths, &deploy).expect("site builds");
    out
}

fn read(dir: &Path, file: &str) -> String {
    fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

#[test]
fn lists_every_product_and_only_products() {
    let listings = catalog::load(&root().join("../..")).expect("catalog loads");
    let names: Vec<&str> = listings.iter().map(|l| l.entry.name.as_str()).collect();
    for name in ["Bear Down", "Blue Eel", "Cookbook"] {
        assert!(names.contains(&name), "{name} missing from {names:?}");
    }
    for internal in ["pane", "forge", "chores", "pay", "sponsor", "design_system"] {
        assert!(
            listings.iter().all(|l| l.project != internal),
            "{internal} is not a product and must not be listed"
        );
    }
    assert_eq!(names[..3], ["Bear Down", "Blue Eel", "Cookbook"]);
}

#[test]
fn sponsorable_apps_link_to_the_portal() {
    let listings = catalog::load(&root().join("../..")).expect("catalog loads");
    let sponsored: Vec<&str> = listings
        .iter()
        .filter_map(|l| l.sponsor.as_deref())
        .collect();
    assert_eq!(sponsored, ["bear-down", "blue-eel", "cookbook"]);
    let html = read(&build("sponsor"), "index.html");
    assert!(html.contains("/bear-down?from=banner"));
    assert!(html.contains("?from=footer"));
    assert!(
        html.matches(r#"data-kind="sponsor""#).count() >= 6,
        "sponsor all over the page"
    );
}

#[test]
fn serves_status_files_and_agent_files() {
    let out = build("status");
    for probe in ["livez", "readyz", "startupz"] {
        assert_eq!(read(&out, probe), "ok\n");
    }
    let health: serde_json::Value = serde_json::from_str(&read(&out, "healthz")).expect("json");
    assert_eq!(health["status"], "pass");
    let info: serde_json::Value = serde_json::from_str(&read(&out, "infoz")).expect("json");
    assert_eq!(info["commit"], "abc123");
    assert!(read(&out, "_headers").contains("/version.json"));
    assert!(read(&out, "llms.txt").starts_with("# jimhillr"));
    assert!(read(&out, "robots.txt").contains("Sitemap:"));
    assert!(read(&out, "sitemap.xml").contains("<lastmod>2026-12-08</lastmod>"));
    assert!(read(&out, "index.md").contains("## The apps"));
    assert!(out.join("favicon.svg").is_file());
    assert!(out.join("icons/bear_down.svg").is_file());
    assert!(read(&out, "404.html").contains("noindex"));
}

#[test]
fn pages_follow_the_product_rules() {
    let out = build("rules");
    for file in ["index.html", "404.html", "index.md", "llms.txt"] {
        let text = read(&out, file).to_lowercase();
        for forge in ["github.com", "gitlab.com", "github.io"] {
            assert!(!text.contains(forge), "{file} links to a forge");
        }
        // Say "sponsor", never "donate" or "tip" (Jim, 2026-12-07).
        for word in ["donat", " tip ", " tips ", "tip jar"] {
            assert!(!text.contains(word), "{file} says {word:?}");
        }
    }
    let html = read(&out, "index.html");
    // No JavaScript: the only script is the JSON-LD description.
    assert_eq!(html.matches("<script").count(), 1);
    assert!(html.contains(r#"<script type="application/ld+json">"#));
    assert!(html.contains("Coming soon"), "financials say coming soon");
    for stage in [Stage::Live, Stage::Building] {
        assert!(html.contains(&format!(r#"data-stage="{}""#, stage.slug())));
    }
}

#[test]
fn a_product_without_a_listing_fails_the_build() {
    let repo = std::env::temp_dir().join(format!("jimhillr-www-fake-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    fs::create_dir_all(repo.join("widget/docs")).expect("dir");
    fs::write(
        repo.join("widget/docs/project.toml"),
        "plane = \"product\"\n",
    )
    .expect("write");
    let err = catalog::load(&repo).expect_err("no public.toml");
    assert!(err.to_string().contains("widget"));

    fs::write(
        repo.join("widget/docs/public.toml"),
        "[[listing]]\nname = \"Widget\"\ntagline = \"A widget.\"\nstage = \"live\"\nnext = \"More.\"\nurl = \"https://github.com/x\"\n",
    )
    .expect("write");
    let err = catalog::load(&repo).expect_err("forge link");
    assert!(err.to_string().contains("forge"));

    fs::write(repo.join("widget/docs/public.toml"), "listed = false\n").expect("write");
    assert!(catalog::load(&repo).is_err(), "unlisted needs a reason");

    fs::write(
        repo.join("widget/docs/public.toml"),
        "[[listing]]\nname = \"Widget\"\ntagline = \"A widget.\"\nstage = \"building\"\nnext = \"More.\"\n",
    )
    .expect("write");
    let listings = catalog::load(&repo).expect("loads");
    assert!(listings[0].icon_svg.contains(">W</text>"), "fallback icon");
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn uses_the_design_systems_jimhillr_theme() {
    let out = build("theme");
    let html = read(&out, "index.html");
    assert!(html.contains(r#"<html lang="en" data-theme="jimhillr">"#));
    let tokens = read(&out, "tokens.css");
    assert!(tokens.contains(r#"[data-theme="jimhillr"]"#));
    let base = read(&out, "base.css");
    for class in [".ds-btn", ".ds-card", ".ds-sunrise", ".ds-band", ".ds-tile"] {
        assert!(base.contains(class), "base.css has {class}");
        let name = class.trim_start_matches('.');
        assert!(html.contains(name), "the page uses {class}");
    }
    let tokens_at = html.find("/tokens.css").expect("tokens linked");
    let style_at = html.find("/style.css").expect("style linked");
    assert!(tokens_at < style_at, "the site's own sheet loads last");
}
