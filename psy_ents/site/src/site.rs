//! Write every file the Pages project serves into one folder.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use dioxus::prelude::*;
use sha2::{Digest as _, Sha256};

use crate::book_page::BookPage;
use crate::books::{self, Book};
use crate::downloads::Download;
use crate::pages::{DESCRIPTION, HomePage, MissingPage, PrivacyPage};
use crate::shell::{self, Fine, Head};
use crate::{SITE_NAME, SITE_URL, markdown, pack};

/// The deploy facts `/infoz` reports (deploy decision 0002).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Deploy {
    pub commit: String,
    /// When, as `2026-12-28T00:00:00Z`; its year is the copyright's.
    pub deployed_at: String,
    pub run: String,
}

/// Where the build reads from and writes to.
#[derive(Debug, Clone)]
pub struct Paths {
    /// This project's folder.
    pub site: PathBuf,
    /// The built flip book: `reader.js` and `reader_bg.wasm`.
    pub reader: PathBuf,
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

/// Health and status paths, each `ok` for a static site.
pub const PROBES: [&str; 3] = ["livez", "readyz", "startupz"];

/// Says a book is coming (`.soon` in `assets/style.css`).
const SOON: &str = "document.documentElement.classList.add(\"soon\");\n";
/// Starts the flip book. Without it, the strip of pages comes back.
const START: &str = "import start from \"./reader.js\";
start().catch(() => document.documentElement.classList.remove(\"soon\"));
";

/// How many Git LFS files a deploy brings at once.
const LANES: usize = 4;

/// A file the build found only the Git LFS pointer of.
enum Missing {
    Pictures(PathBuf, Book),
    Pdf(Download),
}

const READER_FILES: [&str; 2] = ["reader.js", "reader_bg.wasm"];

/// Build the site. Pictures and PDFs that are here are laid out; the
/// deploy's [`fetch_books`] brings the rest. Returns how many Git LFS files
/// the site still waits for.
///
/// # Errors
/// When a source file is missing or one can't be written.
#[expect(clippy::disallowed_methods, reason = "writes the built site")]
pub fn build(paths: &Paths, deploy: &Deploy) -> anyhow::Result<usize> {
    let books = books::load_all(&paths.site)?;
    let year = deploy
        .deployed_at
        .get(..4)
        .filter(|y| y.bytes().all(|b| b.is_ascii_digit()))
        .context("--deployed-at gives the copyright its year")?
        .to_string();
    if paths.out.exists() {
        fs::remove_dir_all(&paths.out)?;
    }
    copy_dir(&paths.site.join("assets"), &paths.out)?;
    fs::copy(
        paths.site.join("../docs/favicon.svg"),
        paths.out.join("favicon.svg"),
    )?;
    let reader = write_reader(&paths.reader, &paths.out)?;
    for (name, body) in files(&books, deploy, &year, &reader) {
        let path = paths.out.join(&name);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&path, body).with_context(|| name)?;
    }
    let mut waiting = 0;
    for book in &books {
        let zip = pack::path(&paths.site, &book.edition, &book.entry.slug);
        if pack::pointer(&fs::read(&zip)?).is_some() {
            waiting += 1;
        } else {
            pack::open(&zip, &folder(&paths.out, book))?;
        }
        for file in &book.downloads {
            if pack::pointer(&fs::read(&file.source)?).is_some() {
                waiting += 1;
            } else {
                fs::copy(&file.source, place(&paths.out, file)?)?;
            }
        }
    }
    Ok(waiting)
}

fn folder(out: &Path, book: &Book) -> PathBuf {
    out.join(book.folder().trim_start_matches('/'))
}

/// Where a PDF goes in the built site, with its folder made.
#[expect(
    clippy::disallowed_methods,
    reason = "makes a folder in the built site"
)]
fn place(out: &Path, file: &Download) -> anyhow::Result<PathBuf> {
    let path = out.join(file.path.trim_start_matches('/'));
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(path)
}

/// Bring every picture and PDF the build left out from the LFS store's
/// bucket. Returns how many files came.
///
/// # Errors
/// When a file can't be read, or isn't the one its pointer names.
#[expect(
    clippy::disallowed_methods,
    reason = "writes the books' files into the built site"
)]
pub fn fetch_books(site: &Path, out: &Path, bucket: &str) -> anyhow::Result<usize> {
    let work = out.with_extension("packs");
    fs::create_dir_all(&work)?;
    let mut missing = Vec::new();
    for book in books::load_all(site)? {
        let zip = pack::path(site, &book.edition, &book.entry.slug);
        if pack::pointer(&fs::read(&zip)?).is_some() {
            missing.push(Missing::Pictures(zip, book.clone()));
        }
        for file in book.downloads {
            if pack::pointer(&fs::read(&file.source)?).is_some() {
                missing.push(Missing::Pdf(file));
            }
        }
    }
    let bring = |file: &Missing| match file {
        Missing::Pictures(zip, book) => {
            let copy = work.join(format!("{}-{}.zip", book.entry.slug, book.edition));
            pack::fetch(bucket, zip, &copy)?;
            pack::open(&copy, &folder(out, book))
        }
        Missing::Pdf(file) => pack::fetch(bucket, &file.source, &place(out, file)?),
    };
    std::thread::scope(|threads| {
        let lanes: Vec<_> = (0..LANES)
            .map(|lane| {
                let mine = missing.iter().skip(lane).step_by(LANES);
                threads.spawn(move || mine.into_iter().try_for_each(bring))
            })
            .collect();
        lanes.into_iter().try_for_each(|lane| {
            lane.join()
                .map_err(|_| anyhow::anyhow!("a book's file did not arrive"))?
        })
    })?;
    fs::remove_dir_all(&work)?;
    Ok(missing.len())
}

/// Copy the flip book into a folder named by its content, so browsers can
/// keep it forever, and return the folder.
#[expect(
    clippy::disallowed_methods,
    reason = "copies the flip book into the built site"
)]
fn write_reader(from: &Path, out: &Path) -> anyhow::Result<String> {
    let mut hash = Sha256::new();
    hash.update(SOON);
    hash.update(START);
    let mut files = Vec::new();
    for name in READER_FILES {
        let path = from.join(name);
        let bytes = fs::read(&path)
            .with_context(|| format!("{}: run `mise run reader` first", path.display()))?;
        hash.update(&bytes);
        files.push((name, bytes));
    }
    let id = hash
        .finalize()
        .iter()
        .take(8)
        .fold(String::new(), |mut id, b| {
            let _ = write!(id, "{b:02x}");
            id
        });
    let folder = out.join("reader").join(&id);
    fs::create_dir_all(&folder)?;
    for (name, bytes) in files {
        fs::write(folder.join(name), bytes)?;
    }
    fs::write(folder.join("soon.js"), SOON)?;
    fs::write(folder.join("start.js"), START)?;
    Ok(format!("/reader/{id}"))
}

/// Every text file of the site, by its path. The home page, the sitemap and
/// `llms.txt` list each book once, at its newest edition.
fn files(all: &[Book], deploy: &Deploy, year: &str, reader: &str) -> Vec<(String, String)> {
    let newest: Vec<Book> = all.iter().filter(|b| b.is_newest()).cloned().collect();
    let books = newest.as_slice();
    let mut files = pages(books, all, year, reader);
    files.push(("index.md".into(), markdown::home(books, year)));
    files.push(("privacy.md".into(), markdown::privacy()));
    for book in all {
        files.push((file(book, "md"), markdown::book(book, year)));
    }
    files.push(("robots.txt".into(), robots()));
    files.push(("sitemap.xml".into(), sitemap(books, &deploy.deployed_at)));
    files.push(("llms.txt".into(), markdown::llms(books)));
    files.push(("_headers".into(), headers()));
    for probe in PROBES {
        files.push((probe.into(), "ok\n".into()));
    }
    files.push(("healthz".into(), healthz()));
    files.push(("infoz".into(), infoz(deploy)));
    files
}

/// The file of a book's page, or of its Markdown copy.
fn file(book: &Book, kind: &str) -> String {
    format!("{}.{kind}", book.path().trim_start_matches('/'))
}

fn pages(books: &[Book], all: &[Book], year: &str, reader: &str) -> Vec<(String, String)> {
    let fine = Fine {
        year: year.to_string(),
    };
    let picture = books.first().map_or_default(|b| b.picture(1));
    let home = Head {
        title: format!("{SITE_NAME}: picture books about real science"),
        description: DESCRIPTION.into(),
        path: Some("/".into()),
        markdown: Some("/index.md".into()),
        picture: picture.clone(),
        json_ld: Some(serde_json::json!({
            "@context": "https://schema.org",
            "@type": "BookSeries",
            "name": SITE_NAME,
            "url": format!("{SITE_URL}/"),
            "description": DESCRIPTION,
            "author": {"@type": "Person", "name": "Jim Hill"},
            "copyrightYear": year,
        })),
        reader: None,
    };
    let privacy = Head {
        title: format!("Privacy · {SITE_NAME}"),
        description: "The Psy-Ents site collects nothing: no sign-in, no cookies, no ads, no analytics, and nothing kept about the children who read here.".into(),
        path: Some("/privacy".into()),
        markdown: Some("/privacy.md".into()),
        picture,
        ..Head::default()
    };
    let missing = Head {
        title: format!("Page not found · {SITE_NAME}"),
        description: "That page isn't here, but all the Psy-Ents picture books are one tap away."
            .into(),
        ..Head::default()
    };
    let shelf = books.to_vec();
    let mut out = vec![
        (
            "index.html".to_string(),
            shell::document(&home, &fine, &rsx! { HomePage { books: shelf } }),
        ),
        (
            "privacy.html".to_string(),
            shell::document(&privacy, &fine, &rsx! { PrivacyPage {} }),
        ),
        (
            "404.html".to_string(),
            shell::document(&missing, &fine, &rsx! { MissingPage {} }),
        ),
    ];
    for book in all {
        // Books count from 1, so this is the one after it, or the first.
        let Some(next) = books.get(book.entry.n % books.len()) else {
            continue;
        };
        out.push((
            file(book, "html"),
            shell::document(
                &book_head(book, year, reader),
                &fine,
                &rsx! { BookPage { book: book.clone(), next: next.clone() } },
            ),
        ));
    }
    out
}

fn book_head(book: &Book, year: &str, reader: &str) -> Head {
    let path = book.path();
    let (title, description) = if book.is_newest() {
        (
            book.title.clone(),
            format!(
                "{} A rhyming picture book for ages 3 to 5 with ten real science words. Read it free.",
                book.entry.blurb
            ),
        )
    } else {
        let version = book.version();
        (
            format!("{}, version {version}", book.title),
            format!(
                "Version {version} of book {}, {} An older version of a rhyming picture book for ages 3 to 5. Read it free.",
                book.entry.n, book.title
            ),
        )
    };
    Head {
        title: format!("{title} · {SITE_NAME}"),
        description,
        json_ld: Some(serde_json::json!({
            "@context": "https://schema.org",
            "@type": "Book",
            "name": book.title,
            "url": format!("{SITE_URL}{path}"),
            "image": format!("{SITE_URL}{}", book.picture(1)),
            "bookEdition": book.edition,
            "position": book.entry.n,
            "typicalAgeRange": "3-5",
            "inLanguage": "en",
            "isAccessibleForFree": true,
            "keywords": book.words().join(", "),
            "author": {"@type": "Person", "name": "Jim Hill"},
            "copyrightYear": year,
            "isPartOf": {"@type": "BookSeries", "name": SITE_NAME, "url": format!("{SITE_URL}/")},
        })),
        markdown: Some(format!("{path}.md")),
        // Search engines are sent to the newest edition.
        path: Some(format!("/books/{}", book.entry.slug)),
        picture: book.picture(1),
        reader: Some(reader.to_string()),
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "copies assets into the built site"
)]
fn copy_dir(from: &Path, to: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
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

/// `sitemap.xml` (WEB-105). `lastmod` is the deploy's date.
#[must_use]
pub fn sitemap(books: &[Book], deployed_at: &str) -> String {
    let date = deployed_at.get(..10).unwrap_or_default();
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let paths = ["/".to_string(), "/privacy".to_string()];
    for path in paths.into_iter().chain(books.iter().map(Book::path)) {
        let _ = writeln!(
            out,
            "  <url><loc>{SITE_URL}{path}</loc><lastmod>{date}</lastmod></url>"
        );
    }
    out.push_str("</urlset>\n");
    out
}

/// `/healthz`: a static site is healthy when its files are there.
#[must_use]
pub fn healthz() -> String {
    serde_json::json!({
        "status": "pass",
        "serviceId": "psy_ents",
        "checks": {"deploy:files": [{"componentType": "system", "status": "pass"}]},
        "links": {"info": "/infoz"},
    })
    .to_string()
}

/// `/infoz`: what is running (deploy decision 0002, point 3).
#[must_use]
pub fn infoz(deploy: &Deploy) -> String {
    serde_json::json!({
        "serviceId": "psy_ents",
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
/// content types. The flip book is our own WebAssembly, so scripts come only
/// from this origin and `wasm-unsafe-eval` lets it compile.
#[must_use]
pub fn headers() -> String {
    let mut out = String::from(
        "# Written by psy-ents-site (src/site.rs). Cloudflare Pages headers:\n\
         # https://developers.cloudflare.com/pages/configuration/headers/\n\
         /*\n  \
         Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; img-src 'self'; style-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\n  \
         Referrer-Policy: strict-origin-when-cross-origin\n  \
         X-Content-Type-Options: nosniff\n  \
         X-Frame-Options: DENY\n  \
         Permissions-Policy: camera=(), microphone=(), geolocation=()\n  \
         Strict-Transport-Security: max-age=31536000; includeSubDomains\n\n",
    );
    // Cloudflare joins the values of every rule that matches, so caching is
    // set per folder and never on `/*`. Pages revalidates the rest itself.
    for folder in ["pictures", "downloads", "reader"] {
        let _ = write!(
            out,
            "/{folder}/*\n  Cache-Control: public, max-age=31536000, immutable\n\n"
        );
    }
    out.push_str("/fonts/*\n  Cache-Control: public, max-age=604800\n\n");
    out.push_str("/*.md\n  Content-Type: text/markdown; charset=utf-8\n\n");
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
