//! Checks the deploy config: the Pages project name, that it uploads the web
//! app's release bundle, and that the release task builds that bundle.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {path}: {e}"))
}

#[test]
fn pages_project_follows_the_naming_rule() {
    // standards/docs/naming.md: jimhillr-<project>, plus the sub-project
    // because jimhillr-sparkhill already hosts the website.
    let wrangler = read("wrangler.toml");
    assert!(wrangler.contains("name = \"jimhillr-sparkhill-webapp\""));
    assert!(
        read("mise.toml").contains("DEPLOY_URL = \"https://jimhillr-sparkhill-webapp.pages.dev\"")
    );
}

#[test]
fn deploys_the_blue_eel_release_bundle() {
    let wrangler = read("wrangler.toml");
    assert!(wrangler.contains("pages_build_output_dir = \"../blue_eel/dist/public\""));
    // The release task runs the web app's own release, a `dx bundle`.
    let mise = read("mise.toml");
    assert!(mise.contains("dir = \"{{config_root}}/../blue_eel\""));
    assert!(read("../blue_eel/mise.toml").contains("dioxus-web.toml"));
}

#[test]
fn blue_eel_needs_no_outside_host() {
    // The letter patterns are bundled, so the static site is all it needs.
    let source = read("../tracing/src/patterns.rs");
    assert!(source.contains("include_str!(\"patterns.json\")"));
    assert!(!source.contains("amazonaws"));
}

#[test]
fn free_plan_settings_only() {
    // Pages Functions would count against the Workers free quota; this
    // site is static. Paid-only settings are also refused by FT-005.
    let wrangler = read("wrangler.toml");
    for setting in ["usage_model", "[limits]", "logpush"] {
        assert!(!wrangler.contains(setting), "wrangler.toml has {setting}");
    }
    assert!(!std::path::Path::new("functions").exists());
}

#[test]
fn ignores_wrangler_state() {
    assert!(read(".gitignore").contains(".wrangler/"));
}

#[test]
fn release_adds_the_security_headers() {
    // Pages reads _headers from the build output's root; release copies it
    // there after the dx bundle.
    assert!(read("mise.toml").contains(r#"cp \"{{config_root}}/_headers\" dist/public/_headers"#));
    let headers = read("_headers");
    for required in [
        "Content-Security-Policy:",
        "frame-ancestors 'none'",
        "X-Content-Type-Options: nosniff",
        "Referrer-Policy:",
        "Strict-Transport-Security:",
    ] {
        assert!(
            headers.contains(required),
            "_headers should send {required}"
        );
    }
}

#[test]
fn every_route_loads_and_other_addresses_are_404() {
    // WEB-106: with 404.html in the bundle Pages answers unknown addresses
    // with 404, and stops serving index.html for every path, so each of the
    // app's routes needs its own copy of the page.
    let mise = read("mise.toml");
    assert!(mise.contains("cp dist/public/index.html dist/public/404.html"));
    let copies = mise
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("\"for route in ")?
                .split_once("; do")
                .map(|(routes, _)| routes.to_string())
        })
        .unwrap_or_else(|| panic!("release copies the page for each route"));
    let copies: Vec<&str> = copies.split_whitespace().collect();

    let app = read("../blue_eel/src/main.rs");
    let routes: Vec<&str> = app
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("#[route(\"/")?
                .strip_suffix("\")]")
        })
        .filter(|path| !path.is_empty() && !path.starts_with(':'))
        .collect();
    assert!(
        !routes.is_empty(),
        "no routes found in ../blue_eel/src/main.rs"
    );
    assert_eq!(
        copies, routes,
        "release's copies should match the app's routes"
    );
}
