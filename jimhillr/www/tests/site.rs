//! Build the real site from the repository and check what it serves.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};

use design_system_copyright::{html, this_year};
use www::catalog::{self, Stage};
use www::site::{self, Deploy, Paths};
use www::{Features, SPONSOR_URL};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn build(name: &str) -> PathBuf {
    build_with(name, Features::PUBLIC)
}

fn build_with(name: &str, features: Features) -> PathBuf {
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
        features,
    };
    site::build(&paths, &deploy).expect("site builds");
    out
}

fn read(dir: &Path, file: &str) -> String {
    fs::read_to_string(dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

#[test]
fn lists_only_showcased_products() {
    let listings = catalog::load(&root().join("../..")).expect("catalog loads");
    let names: Vec<&str> = listings.iter().map(|l| l.entry.name.as_str()).collect();
    for name in ["Bear Down", "Cookbook"] {
        assert!(names.contains(&name), "{name} missing from {names:?}");
    }
    // Not products, or not part of Jim's free app suite (Jim, 2026-12-08).
    for hidden in [
        "pane",
        "forge",
        "chores",
        "pay",
        "sponsor",
        "design_system",
        "sparkhill",
        "psy_ents",
        "my_lang",
    ] {
        assert!(
            listings.iter().all(|l| l.project != hidden),
            "{hidden} must not be listed"
        );
    }
    for gone in ["Blue Eel", "Spark Hill"] {
        assert!(
            !names.contains(&gone),
            "{gone} is not in the free app suite"
        );
    }
    assert_eq!(names[..2], ["Bear Down", "Cookbook"]);
}

#[test]
fn sponsorable_apps_link_to_the_portal() {
    let listings = catalog::load(&root().join("../..")).expect("catalog loads");
    let sponsored: Vec<&str> = listings
        .iter()
        .filter_map(|l| l.sponsor.as_deref())
        .collect();
    assert_eq!(sponsored, ["bear-down", "cookbook"]);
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
    // The tab icon is the same sun over the hill as the one by the title
    // (Jim, 2026-12-08), for browsers without SVG favicons too, and its
    // links carry a fingerprint so a cached old icon is replaced.
    assert!(read(&out, "favicon.svg").contains("the sun rising over the hill"));
    assert!(out.join("favicon.ico").is_file());
    assert!(out.join("apple-touch-icon.png").is_file());
    let version = www::pages::fingerprint(&read(&out, "favicon.svg"));
    let html = read(&out, "index.html");
    for link in ["/favicon.svg", "/favicon.ico", "/apple-touch-icon.png"] {
        assert!(html.contains(&format!("{link}?v={version}")), "{link} link");
    }
    assert!(out.join("icons/bear_down.svg").is_file());
    assert!(read(&out, "404.html").contains("noindex"));
}

/// The security policy page is the `Policy` every site's
/// `/.well-known/security.txt` names (`risk/docs/security.txt`), so both
/// must agree on the address and the page.
#[test]
fn security_page_matches_security_txt() {
    let out = build("security");
    let html = read(&out, "security.html");
    let txt =
        fs::read_to_string(root().join("../../risk/docs/security.txt")).expect("security.txt");
    let contact = format!("mailto:{}", www::pages::SECURITY_CONTACT);
    assert!(txt.contains(&format!("Contact: {contact}")), "{txt}");
    assert!(html.contains(&format!(r#"href="{contact}""#)), "{html}");
    assert!(
        txt.contains(&format!("Policy: {}/security", www::SITE_URL)),
        "{txt}"
    );
    assert!(html.contains(&format!(
        r#"<link rel="canonical" href="{}/security">"#,
        www::SITE_URL
    )));
    assert!(!html.contains("<script"), "no JavaScript and no JSON-LD");
    assert!(read(&out, "sitemap.xml").contains("/security</loc>"));
}

#[test]
fn pages_follow_the_product_rules() {
    let out = build("rules");
    for file in [
        "index.html",
        "security.html",
        "404.html",
        "index.md",
        "llms.txt",
    ] {
        let text = read(&out, file).to_lowercase();
        for forge in ["github.com", "gitlab.com", "github.io"] {
            assert!(!text.contains(forge), "{file} links to a forge");
        }
        // Say "sponsor", never "donate" or "tip" (Jim, 2026-12-07).
        for word in ["donat", " tip ", " tips ", "tip jar"] {
            assert!(!text.contains(word), "{file} says {word:?}");
        }
        // Sponsorships support the whole suite; never promise the money goes
        // to the app picked (Jim, 2026-12-08).
        for claim in ["only to the app", "booked to the app", "pays for that app"] {
            assert!(!text.contains(claim), "{file} promises {claim:?}");
        }
    }
    let html = read(&out, "index.html");
    // No JavaScript: the only script is the JSON-LD description.
    assert_eq!(html.matches("<script").count(), 1);
    assert!(html.contains(r#"<script type="application/ld+json">"#));
    assert!(html.contains("Coming soon"), "financials say coming soon");
    assert!(
        html.contains("whole suite"),
        "sponsorships support the whole suite"
    );
    for stage in [Stage::Live, Stage::Building] {
        assert!(html.contains(&format!(r#"data-stage="{}""#, stage.slug())));
    }
}

#[test]
fn showcase_is_opt_in_and_needs_a_listing() {
    let repo = std::env::temp_dir().join(format!("jimhillr-www-fake-{}", std::process::id()));
    let _ = fs::remove_dir_all(&repo);
    fs::create_dir_all(repo.join("widget/docs")).expect("dir");
    fs::write(
        repo.join("widget/docs/project.toml"),
        "plane = \"product\"\n",
    )
    .expect("write");
    assert!(
        catalog::load(&repo).expect("loads").is_empty(),
        "a product is off the site until it opts in"
    );
    fs::write(
        repo.join("widget/docs/project.toml"),
        "plane = \"dev\"\nshowcase = true\n",
    )
    .expect("write");
    let err = catalog::load(&repo).expect_err("only products");
    assert!(err.to_string().contains("product-plane"));
    fs::write(
        repo.join("widget/docs/project.toml"),
        "plane = \"product\"\nshowcase = true\n",
    )
    .expect("write");
    let err = catalog::load(&repo).expect_err("no phase");
    assert!(err.to_string().contains("phase"));
    fs::write(
        repo.join("widget/docs/project.toml"),
        "plane = \"product\"\nshowcase = true\nphase = \"building\"\n",
    )
    .expect("write");
    let err = catalog::load(&repo).expect_err("no public.toml");
    assert!(err.to_string().contains("widget"));

    fs::write(
        repo.join("widget/docs/public.toml"),
        "[[listing]]\nname = \"Widget\"\ntagline = \"A widget.\"\nnext = \"More.\"\nurl = \"https://github.com/x\"\n",
    )
    .expect("write");
    let err = catalog::load(&repo).expect_err("forge link");
    assert!(err.to_string().contains("forge"));

    fs::write(
        repo.join("widget/docs/public.toml"),
        "[[listing]]\nname = \"Widget\"\ntagline = \"A widget.\"\nnext = \"More.\"\n",
    )
    .expect("write");
    let listings = catalog::load(&repo).expect("loads");
    assert!(listings[0].icon_svg.contains(">W</text>"), "fallback icon");
    assert_eq!(
        listings[0].stage,
        Stage::Building,
        "the badge follows the phase"
    );

    // On hold shows as paused; a promoted product is live; retired leaves.
    for (meta, stage) in [
        ("phase = \"on-hold\"\n", Some(Stage::Paused)),
        ("phase = \"promoted\"\n", Some(Stage::Live)),
        ("phase = \"retired\"\n", None),
    ] {
        fs::write(
            repo.join("widget/docs/project.toml"),
            format!("plane = \"product\"\nshowcase = true\n{meta}"),
        )
        .expect("write");
        let listings = catalog::load(&repo).expect("loads");
        assert_eq!(listings.first().map(|l| l.stage), stage, "{meta}");
    }
    let _ = fs::remove_dir_all(&repo);
}

#[test]
fn uses_the_design_systems_jimhillr_theme() {
    let out = build_with("theme", Features::PREVIEW);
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

/// The home page as `previewer` sees it through the edge Worker's rules
/// with the sponsor flag in `state`.
fn through_worker(out: &Path, state: &str, previewer: bool) -> String {
    let stored = Ok(Some(format!(r#"{{"sponsor":"{state}"}}"#)));
    let states = www_worker::edge::States::resolve(www_worker::edge::FLAGS, &stored);
    www_worker::edge::page(&read(out, "index.html"), &states, previewer, this_year())
        .expect("rewrites")
}

/// The sponsor buttons stay off the public site until the portal takes
/// live payments; only Jim, signed in at /preview, sees them (Jim,
/// 2026-12-12: "only I can see them when testing"). The home page carries
/// them all, flagged, and the edge Worker takes them out.
#[test]
fn sponsor_buttons_show_only_where_the_flag_allows() {
    let out = build("flags");
    let has_sponsor = |html: &str| html.matches(r#"data-kind="sponsor""#).count();
    // Every sponsor part is flagged: with the flag off nobody sees one.
    for previewer in [false, true] {
        let html = through_worker(&out, "off", previewer);
        assert_eq!(has_sponsor(&html), 0, "off, previewer {previewer}");
        assert!(!html.contains("jimhillr-sponsor"));
        assert!(html.contains("The apps"), "the rest of the page stays");
    }
    // Preview: only previewers.
    assert_eq!(has_sponsor(&through_worker(&out, "preview", false)), 0);
    assert!(has_sponsor(&through_worker(&out, "preview", true)) >= 6);
    // On: everyone.
    assert!(has_sponsor(&through_worker(&out, "on", false)) >= 6);
    // A KV failure falls back to the code default, preview.
    let failed = Err(www_worker::edge::StoreError("KV down".into()));
    let states = www_worker::edge::States::resolve(www_worker::edge::FLAGS, &failed);
    let html = www_worker::edge::page(&read(&out, "index.html"), &states, false, this_year())
        .expect("rewrites");
    assert_eq!(has_sponsor(&html), 0);
}

/// Built in one year and read in the next, each page shows the next
/// (COPY-103): the edge Worker brings the line up to date.
#[test]
fn every_page_has_the_copyright_of_the_year_it_is_read() {
    let out = build("copyright");
    let states = www_worker::edge::States::resolve(www_worker::edge::FLAGS, &Ok(None));
    let next = this_year() + 1;
    for page in ["index.html", "security.html", "404.html"] {
        let built = read(&out, page);
        let (_, footer) = built.split_once("<footer").expect("a footer");
        assert!(footer.contains(&html(this_year())), "{page} as built");
        let served = www_worker::edge::page(&built, &states, false, next).expect("rewrites");
        assert!(served.contains(&html(next)), "{page} next year");
        assert!(!served.contains(&html(this_year())), "{page} next year");
    }
}

/// Files the Worker doesn't rewrite never carry a sponsor part.
#[test]
fn unflagged_files_have_no_sponsor_parts() {
    let out = build("public");
    for file in ["404.html", "security.html", "index.md", "llms.txt"] {
        let text = read(&out, file);
        assert!(
            !text.contains(SPONSOR_URL),
            "{file} links to the sponsor portal"
        );
        assert!(!text.contains(r#"data-kind="sponsor""#), "{file}");
    }
    let flagged = read(&out, "index.html");
    let unflagged = flagged
        .split('<')
        .filter(|tag| tag.contains(r#"data-kind="sponsor""#) && !tag.contains("data-flag"))
        .count();
    // The band's and the footer's buttons sit inside a flagged parent.
    assert_eq!(
        unflagged, 2,
        "only the band and footer buttons rely on a parent's flag"
    );
    assert!(!read(&out, "_headers").contains("X-Robots-Tag"));
    let preview = build_with("preview", Features::PREVIEW);
    assert!(read(&preview, "llms.txt").contains(SPONSOR_URL));
    assert!(read(&preview, "_headers").contains("X-Robots-Tag: noindex"));
}
