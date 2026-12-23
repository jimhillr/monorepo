//! Write every file the Pages project serves into one folder.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::catalog::{self, Listing};
use crate::pages::{self, Page};
use crate::{Features, SITE_NAME, SITE_URL, SPONSOR_URL};

/// The deploy facts `/infoz` reports (deploy decision 0002).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deploy {
    pub commit: String,
    pub deployed_at: String,
    pub run: String,
    /// What this build shows; off on the public build.
    pub features: Features,
}

/// Where the build reads from and writes to.
#[derive(Debug, Clone)]
pub struct Paths {
    /// The repository root, where every product's folder is.
    pub repo: PathBuf,
    pub assets: PathBuf,
    pub out: PathBuf,
}

/// Crawlers that collect training data, blocked by WEB-206 ("Agents yes,
/// training no", Jim 2026-11-28).
pub const TRAINING_CRAWLERS: [&str; 7] = [
    "GPTBot",
    "ClaudeBot",
    "CCBot",
    "Google-Extended",
    "Applebot-Extended",
    "Bytespider",
    "meta-externalagent",
];

/// The design system's generated sheets the page loads before its own
/// `style.css`: the tokens of every theme, then the reset, elements and
/// components (design_system/README.md).
pub const DESIGN_SYSTEM_SHEETS: [&str; 2] = ["tokens.css", "base.css"];

/// Health and status paths, each `ok` for a static site (deploy decision
/// 0002, point 4).
pub const PROBES: [&str; 3] = ["livez", "readyz", "startupz"];

/// Read every product's listing and write the whole site into
/// `paths.out`, replacing what was there.
///
/// # Errors
/// When a listing is missing or malformed, or a file can't be written.
pub fn build(paths: &Paths, deploy: &Deploy) -> anyhow::Result<Vec<String>> {
    let listings = catalog::load(&paths.repo)?;
    if paths.out.exists() {
        fs::remove_dir_all(&paths.out)?;
    }
    fs::create_dir_all(paths.out.join("icons"))?;
    let favicon = brand_icon(&paths.repo)?;
    let mut files: Vec<(String, String)> = Vec::new();
    for page in Page::ALL {
        files.push((
            page.file().to_string(),
            pages::document(page, &listings, &favicon),
        ));
    }
    for listing in &listings {
        files.push((
            format!("icons/{}", listing.icon_file),
            listing.icon_svg.clone(),
        ));
    }
    files.push(("favicon.svg".into(), favicon));
    for sheet in DESIGN_SYSTEM_SHEETS {
        let path = paths.repo.join("design_system/dist").join(sheet);
        let css =
            fs::read_to_string(&path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        files.push((sheet.to_string(), css));
    }
    files.push(("index.md".into(), markdown(&listings, deploy.features)));
    files.push(("robots.txt".into(), robots()));
    files.push(("sitemap.xml".into(), sitemap(&deploy.deployed_at)));
    files.push(("llms.txt".into(), llms(&listings, deploy.features)));
    files.push(("_headers".into(), headers(deploy.features)));
    for probe in PROBES {
        files.push((probe.into(), "ok\n".into()));
    }
    files.push(("healthz".into(), healthz()));
    files.push(("infoz".into(), infoz(deploy)));
    let mut written = Vec::new();
    for (name, body) in files {
        fs::write(paths.out.join(&name), body)?;
        written.push(name);
    }
    for entry in fs::read_dir(&paths.assets)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::copy(entry.path(), paths.out.join(entry.file_name()))?;
            written.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    written.sort();
    Ok(written)
}

/// The jimhillr project's own icon from the favicon system (the sun rising
/// over the hill), or a plain tile until it exists.
fn brand_icon(repo: &Path) -> anyhow::Result<String> {
    let path = repo.join("jimhillr/docs/favicon.svg");
    Ok(if path.is_file() {
        fs::read_to_string(path)?
    } else {
        catalog::fallback_icon(SITE_NAME)
    })
}

/// `index.md`, the page as Markdown for agents (WEB-203).
#[must_use]
pub fn markdown(listings: &[Listing], features: Features) -> String {
    let mut out = format!(
        "# {}\n\n{}\n\n## The apps\n\n",
        pages::TITLE,
        pages::DESCRIPTION
    );
    for l in listings {
        let e = &l.entry;
        let name = e
            .url
            .as_ref()
            .map_or_else(|| e.name.clone(), |u| format!("[{}]({u})", e.name));
        let _ = writeln!(
            out,
            "- **{name}** ({}): {} Next: {}",
            l.stage, e.tagline, e.next
        );
        if let Some(link) = l.sponsor_link(SPONSOR_URL).filter(|_| features.sponsor) {
            let _ = writeln!(out, "  [Sponsor {}]({link})", e.name);
        }
    }
    out.push_str("\n## What we promise\n\n");
    for (heading, body) in pages::PROMISES {
        let _ = writeln!(out, "- **{heading}.** {body}");
    }
    out.push_str("\n## Where the money goes\n\nEvery app is free. Sponsorships pay for the whole suite of apps; the app you pick tells us what brings people here, not where the money goes. Open books are coming soon.\n");
    if features.sponsor {
        let _ = write!(
            out,
            "\n[Sponsor an app]({})\n",
            pages::sponsor_home("money-page")
        );
    }
    out
}

/// `robots.txt`: search and on-demand agents yes, training crawlers no
/// (WEB-105, WEB-206).
#[must_use]
pub fn robots() -> String {
    let mut out = String::new();
    for bot in TRAINING_CRAWLERS {
        let _ = write!(out, "User-agent: {bot}\nDisallow: /\n\n");
    }
    let _ = write!(
        out,
        "User-agent: *\nAllow: /\n\nSitemap: {SITE_URL}/sitemap.xml\n"
    );
    out
}

/// `sitemap.xml` (WEB-105). `lastmod` is the deploy's date.
#[must_use]
pub fn sitemap(deployed_at: &str) -> String {
    let date = deployed_at.get(..10).unwrap_or("");
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in Page::ALL.into_iter().filter(|p| p.indexed()) {
        let _ = write!(out, "  <url><loc>{SITE_URL}{}</loc>", page.path());
        if !date.is_empty() {
            let _ = write!(out, "<lastmod>{date}</lastmod>");
        }
        out.push_str("</url>\n");
    }
    out.push_str("</urlset>\n");
    out
}

/// `llms.txt` (WEB-202).
#[must_use]
pub fn llms(listings: &[Listing], features: Features) -> String {
    let mut out = format!(
        "# {SITE_NAME}\n\n> {}\n\n## Pages\n\n- [Home]({SITE_URL}/index.md): every app, its stage and what's next\n- [Report a security problem]({SITE_URL}/security): where security reports go and what to send\n\n## Apps\n\n",
        pages::DESCRIPTION
    );
    for l in listings.iter().filter(|l| l.entry.url.is_some()) {
        let _ = writeln!(
            out,
            "- [{}]({}): {}",
            l.entry.name,
            l.entry.url.as_deref().unwrap_or_default(),
            l.entry.tagline
        );
    }
    if features.sponsor {
        let _ = write!(out, "\n## Sponsor\n\n- [Sponsor an app]({SPONSOR_URL}/)\n");
    }
    out
}

/// `/healthz`: a static site is healthy when its files are there.
#[must_use]
pub fn healthz() -> String {
    serde_json::json!({
        "status": "pass",
        "serviceId": "jimhillr-www",
        "checks": {"deploy:files": [{"componentType": "system", "status": "pass"}]},
        "links": {"info": "/infoz"},
    })
    .to_string()
}

/// `/infoz`: what is running (deploy decision 0002, point 3).
#[must_use]
pub fn infoz(deploy: &Deploy) -> String {
    serde_json::json!({
        "serviceId": "jimhillr-www",
        "plane": "dev",
        "kind": "app",
        "version": env!("CARGO_PKG_VERSION"),
        "commit": deploy.commit,
        "deployed_at": deploy.deployed_at,
        "run": deploy.run,
        "dependencies": {"services": []},
        "links": {"health": "/healthz"},
    })
    .to_string()
}

/// `_headers`: security headers, caching (WEB-305) and the status files'
/// content types (deploy decision 0002).
#[must_use]
pub fn headers(features: Features) -> String {
    let mut out = String::from(
        "# Written by `www` (src/site.rs). Workers static assets headers:\n\
         # https://developers.cloudflare.com/workers/static-assets/headers/\n\
         /*\n  \
         Content-Security-Policy: default-src 'none'; img-src 'self'; style-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\n  \
         Referrer-Policy: strict-origin-when-cross-origin\n  \
         X-Content-Type-Options: nosniff\n  \
         X-Frame-Options: DENY\n  \
         Permissions-Policy: camera=(), microphone=(), geolocation=()\n  \
         Strict-Transport-Security: max-age=31536000; includeSubDomains\n  \
         Cache-Control: public, max-age=0, must-revalidate\n\n\
         /icons/*\n  \
         Cache-Control: public, max-age=86400\n\n\
         /*.md\n  \
         Content-Type: text/markdown; charset=utf-8\n\n",
    );
    for probe in PROBES {
        let _ = write!(
            out,
            "/{probe}\n  Content-Type: text/plain; charset=utf-8\n  Cache-Control: no-store\n\n"
        );
    }
    out.push_str(
        "/healthz\n  Content-Type: application/health+json\n  Cache-Control: no-store\n\n",
    );
    out.push_str(
        "/infoz\n  Content-Type: application/json\n  Cache-Control: public, max-age=300\n\n",
    );
    out.push_str("/version.json\n  Cache-Control: no-store\n");
    if features != Features::PUBLIC {
        // The private preview build: never in a search index.
        out.push_str("\n/*\n  X-Robots-Tag: noindex\n");
    }
    out
}
