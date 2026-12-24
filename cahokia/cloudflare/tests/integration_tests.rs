use std::fs;
use std::path::Path;

#[test]
fn test_required_files_exist() {
    let required_files = ["README.md", "wrangler.toml", "mise.toml", ".gitignore"];

    for file in &required_files {
        assert!(
            Path::new(file).exists(),
            "Required file '{}' not found",
            file
        );
    }
}

#[test]
fn test_wrangler_toml_has_required_fields() {
    let content = fs::read_to_string("wrangler.toml").expect("Failed to read wrangler.toml");

    assert!(
        content.contains("name = \"jimhillr-cahokia\""),
        "wrangler.toml missing project name"
    );

    assert!(
        content.contains("compatibility_date"),
        "wrangler.toml missing compatibility_date"
    );
}

#[test]
fn test_readme_has_required_sections() {
    let content = fs::read_to_string("README.md").expect("Failed to read README.md");

    let required_sections = [
        "Prerequisites",
        "Building Cahokia Web",
        "Deploying to Cloudflare Pages",
    ];

    for section in &required_sections {
        assert!(
            content.contains(section),
            "README missing '{}' section",
            section
        );
    }
}

#[test]
fn test_gitignore_has_cloudflare_entries() {
    let content = fs::read_to_string(".gitignore").expect("Failed to read .gitignore");

    assert!(
        content.contains(".wrangler/"),
        ".gitignore missing .wrangler/ entry"
    );
}

#[test]
fn test_cahokia_web_project_exists() {
    let cahokia_web_dir = Path::new("../web");

    assert!(
        cahokia_web_dir.exists() && cahokia_web_dir.is_dir(),
        "cahokia/web project not found at ../web"
    );

    let cargo_toml = cahokia_web_dir.join("Cargo.toml");
    assert!(
        cargo_toml.exists(),
        "cahokia/web project missing Cargo.toml"
    );
}

#[test]
fn test_readme_does_not_recommend_cargo_install_wrangler() {
    let content = fs::read_to_string("README.md").expect("Failed to read README.md");

    assert!(
        !content.contains("cargo install wrangler"),
        "README mentions 'cargo install wrangler' which is no longer supported"
    );
}

#[test]
fn test_mise_toml_uses_cloudflare_pages_tasks() {
    let content = fs::read_to_string("mise.toml").expect("Failed to read mise.toml");

    assert!(
        content.contains("standards/tasks/cloudflare-pages.toml"),
        "mise.toml should include standards/tasks/cloudflare-pages.toml"
    );
}

/// The first quoted string after each `marker` in `text`.
fn quoted_after<'a>(text: &'a str, marker: &str) -> Vec<&'a str> {
    text.split(marker)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

/// With a `404.html` Pages answers 404 for every path that has no file
/// (WEB-106), so `release` must copy the app shell for every route the app
/// has: a route missing there would be a 404 on the live site.
#[test]
fn test_release_writes_a_page_for_every_route_and_a_404() {
    let app = include_str!("../../web/src/main.rs");
    let mut routes: Vec<&str> = quoted_after(app, "#[route(\"/")
        .into_iter()
        // The home page is index.html itself; `:..` is the catch-all.
        .filter(|route| !route.is_empty() && !route.starts_with(':'))
        .collect();
    routes.push("404");
    routes.sort_unstable();
    assert!(routes.contains(&"family-tree"), "found {routes:?}");

    let mise = include_str!("../mise.toml");
    let pages = mise
        .split_once("for page in ")
        .and_then(|(_, rest)| rest.split_once(';'))
        .map(|(pages, _)| pages)
        .unwrap_or_default();
    let mut pages: Vec<&str> = pages.split_whitespace().collect();
    pages.sort_unstable();
    assert_eq!(pages, routes);
}
