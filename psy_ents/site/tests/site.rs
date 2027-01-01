//! Build the whole site into a temporary folder and check what it serves.
//! In CI the picture packs are Git LFS pointers, so these tests never need
//! the pictures themselves.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use design_system_copyright::{html, notice};
use psy_ents_site::books::{self, Book};
use psy_ents_site::pack;
use psy_ents_site::site::{self, Deploy, Paths};
use psy_ents_site::{MAIL, SITE_URL};
use tempfile::TempDir;

struct Built {
    folder: TempDir,
}

impl Built {
    #[expect(
        clippy::disallowed_methods,
        reason = "builds into its own temporary folder"
    )]
    fn new() -> Self {
        let folder = TempDir::new().unwrap();
        let reader = folder.path().join("reader");
        fs::create_dir_all(&reader).unwrap();
        fs::write(reader.join("reader.js"), "export default () => {};").unwrap();
        fs::write(reader.join("reader_bg.wasm"), b"\0asm").unwrap();
        let paths = Paths {
            site: root(),
            reader,
            out: folder.path().join("dist"),
        };
        let deploy = Deploy {
            commit: "0123456789abcdef".into(),
            deployed_at: "2031-02-03T18:00:00Z".into(),
            run: String::new(),
        };
        site::build(&paths, &deploy).unwrap();
        Self { folder }
    }

    #[expect(clippy::disallowed_methods, reason = "reads what it built")]
    fn read(&self, file: &str) -> String {
        let path = self.folder.path().join("dist").join(file);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"))
    }

    /// Every HTML page, by file name.
    fn pages(&self) -> Vec<(String, String)> {
        let books = books::load_all(&root()).unwrap();
        let mut names: Vec<String> = vec![
            "index.html".into(),
            "privacy.html".into(),
            "404.html".into(),
        ];
        names.extend(books.iter().map(file));
        names
            .into_iter()
            .map(|n| (n.clone(), self.read(&n)))
            .collect()
    }
}

/// The file of a book's page.
fn file(book: &Book) -> String {
    format!("{}.html", book.path().trim_start_matches('/'))
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Visible words, near enough to look for a phrase in.
fn text(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => inside = true,
            '>' => {
                inside = false;
            }
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn every_book_is_on_the_shelf_and_has_its_own_page() {
    let built = Built::new();
    let home = built.read("index.html");
    let books = books::load(&root()).unwrap();
    assert_eq!(books.len(), 20);
    for book in &books {
        assert!(home.contains(&format!("href=\"{}\"", book.path())));
    }
    for book in &books::load_all(&root()).unwrap() {
        let page = built.read(&file(book));
        assert!(page.contains(&format!("<h1>{}</h1>", book.title)));
        assert_eq!(book.words().len(), 10, "{} {}", book.title, book.edition);
        for number in 1..=pack::PAGES {
            assert!(page.contains(&book.picture(number)), "page {number}");
        }
    }
}

#[test]
fn every_verse_is_in_the_page_without_javascript() {
    let built = Built::new();
    for book in books::load_all(&root()).unwrap() {
        let page = text(&built.read(&file(&book)));
        for spread in &book.spreads {
            for line in &spread.lines {
                let line = books::plain(line);
                assert!(page.contains(&line), "{}: {line}", book.title);
            }
        }
    }
}

#[test]
fn a_book_opens_on_its_newest_version_and_offers_the_others() {
    let built = Built::new();
    let all = books::load_all(&root()).unwrap();
    for book in &all {
        let html = built.read(&file(book));
        let name = format!("{} {}", book.entry.slug, book.edition);
        let editions = &book.entry.editions;
        if editions.len() == 1 {
            assert!(!html.contains("class=\"versions\""), "{name}");
            continue;
        }
        let picker = html.split_once("class=\"versions\"").unwrap().1;
        let picker = picker.split_once("</nav>").unwrap().0;
        assert_eq!(picker.matches("<a ").count(), editions.len(), "{name}");
        for edition in editions {
            let link = format!("href=\"{}\"", book.entry.path_of(edition));
            assert!(picker.contains(&link), "{name}: {link}");
        }
        let here = picker
            .split("<a ")
            .find(|a| a.contains("aria-current=\"page\""));
        assert!(here.unwrap().contains(&format!("href=\"{}\"", book.path())));
        // Only the version on the page is loaded, never the others.
        for other in all.iter().filter(|b| b.entry == book.entry && *b != book) {
            assert!(!html.contains(&other.folder()), "{name}");
        }
        assert_eq!(html.contains("This is an older version"), !book.is_newest());
        let newest = format!(
            "rel=\"canonical\" href=\"{SITE_URL}/books/{}\"",
            book.entry.slug
        );
        assert!(html.contains(&newest), "{name}");
    }
    assert!(
        built
            .read("books/climbing.html")
            .contains("class=\"versions\"")
    );
}

#[test]
fn the_newest_version_of_every_book_can_be_downloaded() {
    let built = Built::new();
    for book in books::load_all(&root()).unwrap() {
        let html = built.read(&file(&book));
        let markdown = built.read(&file(&book).replace(".html", ".md"));
        let name = format!("{} {}", book.entry.slug, book.edition);
        let offered = if book.is_newest() { 2 } else { 0 };
        assert_eq!(book.downloads.len(), offered, "{name}");
        assert_eq!(
            html.matches("href=\"/downloads/").count(),
            offered,
            "{name}"
        );
        for file in &book.downloads {
            // `load_all` refuses a PDF Pages would not serve.
            assert!(file.bytes > 1_000_000, "{name}: {}", file.path);
            assert!(html.contains(&format!("href=\"{}\" download", file.path)));
            assert!(html.contains(&format!("PDF, {}", file.size())), "{name}");
            assert!(markdown.contains(&file.path), "{name}");
        }
    }
    let headers = built.read("_headers");
    assert!(headers.contains("/downloads/*\n  Cache-Control: public, max-age=31536000"));
}

#[test]
fn every_page_has_this_years_copyright() {
    let built = Built::new();
    // The year comes from the deploy's date, here one in 2031.
    for (name, page) in built.pages() {
        let (_, footer) = page.split_once("<footer").unwrap_or_default();
        assert!(footer.contains(&html(2031)), "{name}");
        if name != "404.html" {
            let copy = built.read(&name.replace(".html", ".md"));
            assert!(copy.ends_with(&format!("\n{}\n", notice(2031))), "{name}");
        }
    }
}

#[test]
fn nothing_is_collected_and_no_other_company_is_loaded() {
    let built = Built::new();
    for (name, html) in built.pages() {
        for part in html.split("src=\"").skip(1) {
            assert!(part.starts_with('/'), "{name} loads from another site");
        }
        for word in ["<form", "<iframe", "posthog", "cookie=", "localStorage"] {
            assert!(!html.contains(word), "{name}: {word}");
        }
        assert!(html.contains("href=\"/privacy\""), "{name}");
    }
    let headers = built.read("_headers");
    assert!(headers.contains("default-src 'none'; script-src 'self' 'wasm-unsafe-eval'"));
    assert!(headers.contains("connect-src 'self'"));
}

#[test]
fn pages_never_link_to_a_forge() {
    let built = Built::new();
    let mut files = built.pages();
    files.push(("llms.txt".into(), built.read("llms.txt")));
    for (name, body) in files {
        for forge in ["github", "gitlab"] {
            assert!(!body.to_lowercase().contains(forge), "{name}: {forge}");
        }
    }
}

#[test]
fn pages_meet_the_web_standard() {
    let built = Built::new();
    let mut titles = Vec::new();
    let mut descriptions = Vec::new();
    for (name, html) in built.pages() {
        assert!(html.starts_with("<!DOCTYPE html>\n<html lang=\"en\">"));
        assert_eq!(html.matches("<h1").count(), 1, "{name}");
        assert!(html.contains("<main id=\"main\""), "{name}");
        let between = |from: &str, to: &str| {
            let rest = html.split_once(from).unwrap().1;
            rest.split_once(to).unwrap().0.to_string()
        };
        let title = between("<title>", "</title>");
        assert!(title.chars().count() <= 60, "{title}");
        titles.push(title);
        let description = between("name=\"description\" content=\"", "\"");
        let length = description.chars().count();
        assert!((70..=200).contains(&length), "{name}: {length}");
        descriptions.push(description);
        if name != "404.html" {
            assert!(html.contains(&format!("rel=\"canonical\" href=\"{SITE_URL}/")));
            assert!(html.contains("property=\"og:image\""), "{name}");
            assert!(html.contains("rel=\"alternate\" type=\"text/markdown\""));
        }
    }
    for mut list in [titles, descriptions] {
        let all = list.len();
        list.sort();
        list.dedup();
        assert_eq!(list.len(), all, "two pages share a title or description");
    }
    let sitemap = built.read("sitemap.xml");
    assert_eq!(sitemap.matches("<loc>").count(), 22);
    assert!(
        built
            .read("robots.txt")
            .contains("User-agent: GPTBot\nDisallow: /")
    );
    assert!(
        built
            .read("books/camping.md")
            .starts_with("# Camping Psy-Ents")
    );
}

#[test]
fn status_files_are_written() {
    let built = Built::new();
    for probe in site::PROBES {
        assert_eq!(built.read(probe), "ok\n");
    }
    assert!(built.read("healthz").contains("\"status\":\"pass\""));
    assert!(built.read("infoz").contains("0123456789abcdef"));
}

#[test]
#[expect(clippy::disallowed_methods, reason = "reads mise.toml")]
fn the_deploy_goes_to_the_products_own_host() {
    let text = fs::read_to_string(root().join("mise.toml")).unwrap();
    assert!(text.contains(&format!("DEPLOY_URL = \"{SITE_URL}\"")));
    assert!(MAIL.starts_with("privacy@"));
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "writes a zip in its own temporary folder"
)]
fn a_pack_with_a_missing_picture_is_refused() {
    let folder = TempDir::new().unwrap();
    let zip = folder.path().join("empty.zip");
    // An empty zip is just its end record.
    let mut bytes = b"PK\x05\x06".to_vec();
    bytes.resize(22, 0);
    fs::write(&zip, bytes).unwrap();
    let opened = pack::open(&zip, &folder.path().join("out"));
    assert!(opened.unwrap_err().to_string().contains("cover.webp"));
}
