//! Write every file the Pages project serves into one folder.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::apps;
use crate::content;
use crate::pages::{self, Content, Page};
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
    pub content: PathBuf,
    pub assets: PathBuf,
    pub out: PathBuf,
    /// The repo root, whose product projects fill the projects section.
    pub repo: PathBuf,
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

/// The design system's generated sheets each page loads before its own
/// `style.css`: the tokens of every theme, then the reset, elements and
/// jimhillr components (`design_system/README.md`).
pub const DESIGN_SYSTEM_SHEETS: [&str; 2] = ["tokens.css", "base.css"];

/// Health and status paths, each `ok` for a static site (deploy decision
/// 0002, point 4).
pub const PROBES: [&str; 3] = ["livez", "readyz", "startupz"];

/// Read the content and write the whole site into `paths.out`, replacing
/// what was there.
///
/// # Errors
/// When content is missing or a file can't be written.
pub fn build(paths: &Paths, deploy: &Deploy) -> anyhow::Result<Vec<String>> {
    let content = Content {
        home: content::load(&paths.content.join("home.md"))?,
        resume: content::load(&paths.content.join("resume.md"))?,
        apps: apps::load(&paths.repo)?,
        features: deploy.features,
    };
    check_icons(&content, &paths.assets)?;
    if paths.out.exists() {
        fs::remove_dir_all(&paths.out)?;
    }
    fs::create_dir_all(&paths.out)?;
    let mut files: Vec<(String, String)> = Vec::new();
    for page in Page::ALL {
        files.push((page.file().to_string(), pages::document(page, &content)));
    }
    for sheet in DESIGN_SYSTEM_SHEETS {
        let path = paths.repo.join("design_system/dist").join(sheet);
        let css =
            fs::read_to_string(&path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        files.push((sheet.to_string(), css));
    }
    files.push(("index.md".into(), content.home.source.clone()));
    files.push(("resume.md".into(), content.resume.source.clone()));
    files.push(("robots.txt".into(), robots()));
    files.push(("sitemap.xml".into(), sitemap(&deploy.deployed_at)));
    files.push(("llms.txt".into(), llms(&content)));
    files.push(("_headers".into(), headers()));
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
    copy_dir(&paths.assets, &paths.out, &mut written)?;
    write_icons(&content, &paths.out, &mut written)?;
    written.sort();
    Ok(written)
}

/// Every `Icon:` a content file names must exist in `assets/icons/`, drawn
/// by the favicon system from an `[[extra]]` in `docs/favicon.toml`.
fn check_icons(content: &Content, assets: &Path) -> anyhow::Result<()> {
    for doc in [&content.home, &content.resume] {
        for item in doc.sections.iter().flat_map(|s| &s.items) {
            if let Some(icon) = item.block.field("Icon") {
                let path = assets.join("icons").join(format!("{icon}.svg"));
                anyhow::ensure!(
                    path.is_file(),
                    "{} names a missing icon {icon} (add it to docs/favicon.toml)",
                    item.title
                );
            }
        }
    }
    Ok(())
}

/// Each shown app's favicon, served at `/icons/<project>.svg`.
fn write_icons(content: &Content, out: &Path, written: &mut Vec<String>) -> anyhow::Result<()> {
    let dir = out.join("icons");
    for app in &content.apps {
        if let Some(svg) = &app.icon {
            fs::create_dir_all(&dir)?;
            fs::write(dir.join(&app.icon_file), svg)?;
            written.push(format!("icons/{}", app.icon_file));
        }
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path, written: &mut Vec<String>) -> anyhow::Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir_all(&target)?;
            copy_dir(&entry.path(), &target, written)?;
        } else {
            fs::copy(entry.path(), &target)?;
            written.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(())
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

/// `sitemap.xml` from the page list (WEB-105). `lastmod` is the deploy's
/// date.
#[must_use]
pub fn sitemap(deployed_at: &str) -> String {
    let date = deployed_at.get(..10).unwrap_or("");
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in Page::ALL.into_iter().filter(|p| p.indexed()) {
        let _ = write!(out, "  <url><loc>{}</loc>", page.url());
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
pub fn llms(content: &Content) -> String {
    let mut out = format!(
        "# {SITE_NAME}\n\n> {}\n\n## Pages\n\n- [Home]({SITE_URL}/index.md): passions, projects and hobbies\n- [Resume]({SITE_URL}/resume.md): experience, education and skills\n",
        content.home.description()
    );
    if content.features.sponsor {
        let _ = writeln!(
            out,
            "- [Sponsor my apps]({SPONSOR_URL}/?from=other): every app is free; sponsors pay for the whole suite"
        );
    }
    out
}

/// `/healthz`: a static site is healthy when its files are there.
#[must_use]
pub fn healthz() -> String {
    serde_json::json!({
        "status": "pass",
        "serviceId": "me",
        "checks": {"deploy:files": [{"componentType": "system", "status": "pass"}]},
        "links": {"info": "/infoz"},
    })
    .to_string()
}

/// `/infoz`: what is running (deploy decision 0002, point 3).
#[must_use]
pub fn infoz(deploy: &Deploy) -> String {
    serde_json::json!({
        "serviceId": "me",
        "plane": "product",
        "kind": "service",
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
pub fn headers() -> String {
    let mut out = String::from(
        "# Written by `me` (src/site.rs). Cloudflare Pages headers:\n\
         # https://developers.cloudflare.com/pages/configuration/headers/\n\
         /*\n  \
         Content-Security-Policy: default-src 'none'; img-src 'self'; style-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\n  \
         Referrer-Policy: strict-origin-when-cross-origin\n  \
         X-Content-Type-Options: nosniff\n  \
         X-Frame-Options: DENY\n  \
         Permissions-Policy: camera=(), microphone=(), geolocation=()\n  \
         Strict-Transport-Security: max-age=31536000; includeSubDomains\n  \
         Cache-Control: public, max-age=0, must-revalidate\n\n\
         /images/*\n  \
         Cache-Control: public, max-age=86400\n\n\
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
    out
}
