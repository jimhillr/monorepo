//! Checks the release config: that Blue Eel's Worker serves the bundle this
//! project's release builds, and what that bundle holds.

use std::fs;

use blue_eel_cloudflare::site::{GUEST_VIEWS, llms, page_headers, pages};

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {path}: {e}"))
}

#[test]
fn only_the_worker_deploys_blue_eel() {
    // Two deploys naming one host fail each other's /version.json check: the
    // host answers with whichever serves it, the Worker.
    let worker = read("../blue_eel_manage_worker/mise.toml");
    assert!(worker.contains("DEPLOY_URL = \"https://blue-eel.jimhillr.com\""));
    assert!(worker.contains("SMOKE_DIR = \"../blue_eel\""));
    assert!(!read("mise.toml").contains("DEPLOY_URL ="));
    assert!(!std::path::Path::new("wrangler.toml").exists());
}

#[test]
fn the_worker_serves_the_blue_eel_release_bundle() {
    let wrangler = read("../blue_eel_manage_worker/wrangler.toml");
    assert!(wrangler.contains("directory = \"../blue_eel/dist/public\""));
    assert!(
        read("../blue_eel_manage_worker/mise.toml")
            .contains("dir = \"{{config_root}}/../blue_eel_cloudflare\"")
    );
    // The release task runs the web app's own release, a `dx bundle`.
    let mise = read("mise.toml");
    assert!(mise.contains("dir = \"{{config_root}}/../blue_eel\""));
    assert!(read("../blue_eel/mise.toml").contains("dioxus-web.toml"));
}

#[test]
fn release_builds_only_from_the_tracked_lockfiles() {
    // The app and the Bevy screen ship to children's devices, so the
    // release checks their Cargo.lock files with `--locked` before it
    // builds, and neither project's .gitignore may hide its lockfile.
    let mise = read("mise.toml");
    let release = mise.find("\"mise run release\"").unwrap_or(usize::MAX);
    for check in [
        "\"cargo metadata --locked --format-version 1 > /dev/null\"",
        "\"cargo metadata --locked --format-version 1 --manifest-path ../blue_eel_bevy/Cargo.toml > /dev/null\"",
    ] {
        let at = mise
            .find(check)
            .unwrap_or_else(|| panic!("release should run {check}"));
        assert!(at < release, "{check} runs before the build");
    }
    for project in ["../blue_eel", "../blue_eel_bevy"] {
        assert!(
            fs::metadata(format!("{project}/Cargo.lock")).is_ok(),
            "{project} should have a Cargo.lock"
        );
        let ignored = read(&format!("{project}/.gitignore"));
        assert!(
            !ignored
                .lines()
                .any(|line| line.trim().ends_with("Cargo.lock")),
            "{project}/.gitignore must not ignore Cargo.lock"
        );
    }
}

#[test]
fn blue_eel_needs_no_outside_host() {
    // The letter patterns are bundled, so the static site is all it needs.
    let source = read("../tracing/src/patterns.rs");
    assert!(source.contains("include_bytes!(concat!(env!(\"OUT_DIR\"), \"/patterns.bin\"))"));
    assert!(read("../tracing/build.rs").contains("\"src/patterns.json\""));
    assert!(!source.contains("amazonaws"));
}

#[test]
fn connects_only_to_itself_the_experts_worker_and_auth0() {
    // SPRK-006: the page may call its own site, Blue Eel's API Worker
    // (signed-in adults only; ../blue_eel/src/share.rs names it) and
    // Auth0. Nothing else.
    let headers = read("_headers");
    assert!(
        headers.contains(
            "connect-src 'self' https://api.blue-eel.jimhillr.com https://account.jimhillr.com;"
        ),
        "connect-src should name only self, the management app and the Auth0 tenant"
    );
    // The tenant, only for a guardian's sign-in (sparkhill decision 0006
    // item 4), the same one the learner session signs in at.
    assert!(
        read("../blue_eel/src/learner_session.rs")
            .contains(r#"AUTH0_DOMAIN: &str = "https://account.jimhillr.com/""#)
    );
    assert!(
        read("../blue_eel/src/share.rs")
            .contains(r#"API_ORIGIN: &str = "https://api.blue-eel.jimhillr.com""#)
    );
}

#[test]
fn release_adds_the_security_headers() {
    // The Worker's static assets read _headers from the bundle's root; release copies it
    // there after the dx bundle.
    assert!(read("mise.toml").contains(r#"cp \"{{config_root}}/_headers\" dist/public/_headers"#));
    let headers = read("_headers");
    for required in [
        "Content-Security-Policy:",
        "frame-ancestors 'none'",
        "X-Content-Type-Options: nosniff",
        "Referrer-Policy:",
        "Strict-Transport-Security:",
        "Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()",
        "Cross-Origin-Opener-Policy: same-origin",
    ] {
        assert!(
            headers.contains(required),
            "_headers should send {required}"
        );
    }
}

#[test]
fn scripts_come_only_from_files() {
    // Dioxus 0.7 starts the app from a script file and index.html's first
    // paint runs from /assets/first-paint.js, so script-src allows no
    // inline script. Every <script> in index.html must load a file or be
    // data (the JSON-LD), never run inline code.
    let headers = read("_headers");
    let csp = headers
        .lines()
        .find_map(|line| line.trim().strip_prefix("Content-Security-Policy:"))
        .unwrap_or_else(|| panic!("_headers has no Content-Security-Policy"));
    let script_src = csp
        .split(';')
        .map(str::trim)
        .find(|part| part.starts_with("script-src "))
        .unwrap_or_else(|| panic!("the policy has no script-src"));
    assert!(
        !script_src.contains("'unsafe-inline'"),
        "{script_src} should allow no inline script"
    );
    // Nor JavaScript from a string: Blue Eel's own JavaScript is module
    // files (../blue_eel/src/device.rs), so only wasm is compiled (SPK-T15).
    assert_eq!(script_src, "script-src 'self' 'wasm-unsafe-eval'");
    let index = read("../blue_eel/index.html");
    for tag in index.split("<script").skip(1) {
        let opening = tag.split('>').next().unwrap_or_default();
        assert!(
            opening.contains(" src=") || opening.contains("application/ld+json"),
            "index.html runs an inline <script{opening}>"
        );
    }
}

/// The policy's directives, by name, from `_headers`' `/*` rule.
fn policy() -> Vec<(String, String)> {
    let headers = read("_headers");
    let csp = headers
        .lines()
        .find_map(|line| line.trim().strip_prefix("Content-Security-Policy:"))
        .unwrap_or_else(|| panic!("_headers has no Content-Security-Policy"));
    csp.split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            let (name, value) = part.split_once(' ').unwrap_or((part, ""));
            (name.to_owned(), value.to_owned())
        })
        .collect()
}

#[test]
fn styles_come_only_from_files_and_nothing_else_is_allowed() {
    // SPK-T15: no <style> element (style-src-elem falls back to style-src),
    // no style="" attribute,
    // no data: images, no form posts, workers, plugins or <base>. The
    // e2e tests run under the same policy (../blue_eel/e2e/csp.ts).
    let policy = policy();
    let get = |name: &str| {
        policy
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
            .unwrap_or_else(|| panic!("the policy has no {name}"))
    };
    assert_eq!(get("default-src"), "'none'");
    assert_eq!(get("style-src"), "'self'");
    assert!(
        !policy.iter().any(|(n, _)| n == "style-src-elem"),
        "style-src-elem would override style-src for <style> elements"
    );
    assert_eq!(get("style-src-attr"), "'none'");
    assert_eq!(get("img-src"), "'self'");
    for name in [
        "worker-src",
        "object-src",
        "base-uri",
        "form-action",
        "frame-ancestors",
    ] {
        assert_eq!(get(name), "'none'", "{name}");
    }
    let index = read("../blue_eel/index.html");
    assert!(
        !index.contains("<style"),
        "index.html has an inline <style>"
    );
    assert!(
        !index.contains(" style="),
        "index.html sets a style attribute"
    );
    assert!(index.contains(r#"<link rel="stylesheet" href="/assets/app.css">"#));
}

#[test]
fn every_route_loads_and_other_addresses_are_404() {
    // WEB-106: the Worker answers an address with no page of its own with
    // 404.html and a 404, so each of the app's routes needs its own copy of
    // the page.
    // site_files writes 404.html and one page per route.
    assert!(read("mise.toml").contains("--bin site_files -- dist/public"));
    assert!(read("src/bin/site_files.rs").contains("\"404.html\""));
    let mut copies: Vec<&str> = pages::routes().map(|page| page.name).collect();
    copies.sort_unstable();

    let app = read("../blue_eel/src/main.rs");
    let mut routes: Vec<&str> = app
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("#[route(\"/")?
                .strip_suffix("\")]")
                // A fragment, such as help's section, is no part of the
                // file, nor is a path parameter, such as a support link's
                // id (the Worker serves every /support/<id> support.html).
                .map(|path| path.split('#').next().unwrap_or(path))
                .map(|path| path.split("/:").next().unwrap_or(path))
        })
        .filter(|path| !path.is_empty() && !path.starts_with(':'))
        .collect();
    assert!(
        !routes.is_empty(),
        "no routes found in ../blue_eel/src/main.rs"
    );
    routes.sort_unstable();
    assert_eq!(
        copies, routes,
        "each of the app's routes should have one entry in ../blue_eel/src/site_pages.rs"
    );
    // Then the app prerenders each copy, 404.html and index.html: the
    // route's own title, description and page (../blue_eel/src/prerender.rs).
    let release = read("mise.toml");
    let site_files = release.find("--bin site_files").unwrap_or(usize::MAX);
    let prerender = release
        .find("\"cargo run --quiet --locked -- prerender dist/public\"")
        .unwrap_or_else(|| panic!("release should prerender the pages"));
    assert!(
        site_files < prerender,
        "prerender runs on site_files' copies"
    );
    for file in ["index", "404"] {
        assert!(pages::NAMES.contains(&file), "no entry for {file}.html");
    }
}

/// Every value `_headers` sets for `name` in the rule for exactly `path`.
fn rule_headers(headers: &str, path: &str, name: &str) -> Vec<String> {
    let prefix = format!("{name}:");
    let mut in_rule = false;
    let mut values = Vec::new();
    for line in headers.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if line.starts_with(char::is_whitespace) {
            if in_rule && let Some(value) = trimmed.strip_prefix(prefix.as_str()) {
                values.push(value.trim().to_string());
            }
        } else {
            in_rule = trimmed == path;
        }
    }
    values
}

#[test]
fn pages_and_bundle_are_cached_by_web_305() {
    const REVALIDATE: &str = "public, max-age=0, must-revalidate";
    // As site_files leaves it in the bundle.
    let headers = read("_headers") + &page_headers();
    // Cloudflare joins the values of every matching rule, so the catch-all rule
    // must not set one.
    assert!(rule_headers(&headers, "/*", "Cache-Control").is_empty());
    let mut checked: Vec<String> = [
        "/",
        "/index.html",
        "/version.json",
        "/assets/manifest.webmanifest",
        "/assets/first-answer.js",
        "/assets/first-paint.js",
        "/load-again.js",
        "/assets/app.css",
        "/assets/runway.css",
        "/assets/seasonal.css",
    ]
    .map(String::from)
    .to_vec();
    checked.extend(pages::routes().map(|page| format!("/{}", page.name)));
    // Search is asked to leave out what only a signed-in adult sees.
    for kept_out in ["/learners", "/experts", "/support", "/settings"] {
        assert_eq!(
            rule_headers(&headers, kept_out, "X-Robots-Tag"),
            ["noindex, nofollow"],
            "{kept_out} should stay out of search"
        );
    }
    for found in ["/", "/letter", "/help", "/privacy"] {
        assert!(rule_headers(&headers, found, "X-Robots-Tag").is_empty());
    }
    for page in &checked {
        assert_eq!(
            rule_headers(&headers, page, "Cache-Control"),
            [REVALIDATE],
            "{page} should revalidate"
        );
    }
    assert_eq!(
        rule_headers(&headers, "/bevy/*", "Cache-Control"),
        [REVALIDATE],
        "the Bevy build keeps its names across builds"
    );
    for folder in ["/assets/fonts/*", "/assets/icons/*"] {
        assert_eq!(
            rule_headers(&headers, folder, "Cache-Control"),
            ["public, max-age=86400"],
            "{folder} keeps its names across builds, so a day, not a year"
        );
    }
    // The hashed wasm and JavaScript get a year from release, one rule per
    // file, and never a rule that would also match the unhashed files.
    assert!(rule_headers(&headers, "/assets/*", "Cache-Control").is_empty());
    let mise = read("mise.toml");
    assert!(mise.contains("dist/public/assets/*-dxh*.wasm"));
    assert!(mise.contains("Cache-Control: public, max-age=31536000, immutable"));
}

#[test]
fn the_page_carries_search_and_sharing_tags() {
    // WEB-103, WEB-108 and WEB-205. src/site.rs swaps the canonical link
    // and og:url for each route, so the home page's must match ORIGIN.
    let index = read("../blue_eel/index.html");
    let origin = blue_eel_cloudflare::site::ORIGIN;
    for required in [
        format!("<link rel=\"canonical\" href=\"{origin}/\">"),
        format!("<meta property=\"og:url\" content=\"{origin}/\">"),
        format!("<meta property=\"og:image\" content=\"{origin}/assets/icons/share-card.png\">"),
        "<meta property=\"og:title\"".to_owned(),
        "<meta property=\"og:description\"".to_owned(),
        "<meta property=\"og:type\" content=\"website\">".to_owned(),
        "<meta name=\"twitter:card\" content=\"summary_large_image\">".to_owned(),
        "<script type=\"application/ld+json\">".to_owned(),
        "\"@type\": \"SoftwareApplication\"".to_owned(),
        "\"applicationCategory\": \"EducationalApplication\"".to_owned(),
        "\"offers\": { \"@type\": \"Offer\", \"price\": \"0\"".to_owned(),
    ] {
        assert!(
            index.contains(&required),
            "index.html should have {required}"
        );
    }
}

#[test]
fn the_share_card_is_a_1200_by_630_png() {
    // WEB-108: og:image is 1200 by 630. A PNG's IHDR holds the width and
    // height as big-endian u32s at bytes 16 to 23.
    let card = fs::read("../blue_eel/public/assets/icons/share-card.png")
        .unwrap_or_else(|e| panic!("reading the share card: {e}"));
    assert!(card.starts_with(b"\x89PNG\r\n\x1a\n"));
    let size = |at: usize| u32::from_be_bytes([card[at], card[at + 1], card[at + 2], card[at + 3]]);
    assert_eq!((size(16), size(20)), (1200, 630));
}

#[test]
fn the_bevy_screen_ships_under_bevy_from_its_own_build() {
    // ../blue_eel/src/bevy_js.rs fetches /bevy/game.js, which fetches
    // /bevy/game_bg.wasm beside it.
    let mise = read("mise.toml");
    assert!(mise.contains("cd ../blue_eel_bevy && mise run release:web"));
    assert!(
        mise.contains("dist/web/game.js ../blue_eel_bevy/dist/web/game_bg.wasm dist/public/bevy/")
    );
    assert!(read("../blue_eel/src/bevy_js.rs").contains("pub const BEVY_DIR: &str = \"/bevy/\";"));
    assert!(
        read("../../standards/scripts/bevy-release.sh").contains("--out-name game"),
        "the Bevy build names its files game.js and game_bg.wasm"
    );
}

/// The text after `from` in `text`, up to `to`.
fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
    let start = text
        .find(from)
        .unwrap_or_else(|| panic!("no `{from}` found"))
        + from.len();
    let rest = &text[start..];
    &rest[..rest.find(to).unwrap_or(rest.len())]
}

#[test]
fn llms_names_each_view_in_a_guests_left_bar() {
    // WEB-202 and sparkhill decision 0007 item 2: llms.txt names what a
    // guest sees in the left bar, by the bar's own names and routes, and
    // the Privacy link the bar always ends with.
    let actor = read("../blue_eel/src/actor.rs");
    let guest = between(&actor, "Actor::Guest => vec![", "Actor::Guardian");
    let views = between(&actor, "\nviews! {\n", "\n}\n");
    let app = read("../blue_eel/src/main.rs");
    let path_of = |variant: &str| -> String {
        let mut last = None;
        for line in app.lines().map(str::trim) {
            if let Some(path) = line
                .strip_prefix("#[route(\"/")
                .and_then(|l| l.strip_suffix("\")]"))
            {
                last = Some(path);
            } else if line.starts_with(&format!("{variant} {{")) {
                return last.unwrap_or_default().to_owned();
            }
        }
        panic!("no route for {variant} in ../blue_eel/src/main.rs")
    };
    let mut bar: Vec<(String, String)> = guest
        .split("View::")
        .skip(1)
        .map(|rest| {
            let view: String = rest
                .chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect();
            let entry = between(views, &format!("    {view} {{\n"), "\n    }");
            (
                between(entry, "name: \"", "\",").to_owned(),
                path_of(between(entry, "route: Route::", " {")),
            )
        })
        .collect();
    assert!(!bar.is_empty(), "no guest views found in actor.rs");
    bar.push(("Help".to_owned(), "help".to_owned()));
    bar.push(("Privacy".to_owned(), "privacy".to_owned()));
    let listed: Vec<(String, String)> = GUEST_VIEWS
        .iter()
        .map(|(name, route, _)| ((*name).to_owned(), (*route).to_owned()))
        .collect();
    assert_eq!(listed, bar, "GUEST_VIEWS should match a guest's left bar");
    let llms = llms();
    for (name, route) in &bar {
        assert!(
            llms.contains(&format!(
                "- [{name}](https://blue-eel.jimhillr.com/{route}): "
            )),
            "llms.txt should link {name} at /{route}"
        );
    }
}

#[test]
fn a_deploy_carries_the_live_files_and_the_page_asks_again() {
    // Deploy decision 0005, items 1 and 2. The Worker's release puts the live
    // build's files in the bundle after building it, from the address it
    // deploys to, and the page's script runs before the app's, which dx adds
    // at the end of the body.
    let worker = read("../blue_eel_manage_worker/mise.toml");
    let release = between(&worker, "[tasks.\"release:assets\"]", "[tasks.\"ci:");
    let build = release.find("mise run release").unwrap_or(usize::MAX);
    let carry = release
        .find("carry-files --dir ../blue_eel/dist/public --live \\\"$DEPLOY_URL\\\"")
        .unwrap_or_else(|| panic!("release:assets should run carry-files"));
    assert!(build < carry, "the build comes before what it carries");
    let index = read("../blue_eel/index.html");
    let tag = "<script src=\"/load-again.js\"></script>";
    assert!(between(&index, "<body>", "</body>").contains(tag));
}
