//! The build side: a project's `docs/user/*.md` turned into a [`Guide`]
//! written as Rust, for a product's `build.rs`.
//!
//! - **Sections.** Each heading starts a section with a GitHub-style
//!   anchor, so a link written for the forge's view of the guide
//!   (`blue-eel.md#getting-help`) opens the same section in the app.
//! - **Plain HTML.** Raw HTML in the Markdown is dropped, and so are
//!   pictures (their words stay, in italics), so the guide can't run or
//!   fetch anything under the app's Content Security Policy.
//! - **Links stay true.** A link to another guide page or heading becomes
//!   `#id`; one to a page or heading that doesn't exist fails the build.
//!   A link to the web opens in a new tab. A link to anywhere else in the
//!   repository, or to a forge, keeps its words but stops being a link:
//!   apps never link to GitHub (Jim, 2026-12-05).
//!
//! [`Guide`]: crate::Guide

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};
use std::collections::{HashMap, HashSet};
use std::fmt::{self, Write as _};
use std::path::Path;
use std::{env, fs};

/// The page every guide starts with, shown first.
pub const README: &str = "README.md";

/// Hosts the guide never links to: forges, where our repositories live.
const FORGES: [&str; 3] = ["github.com", "gitlab.com", "githubusercontent.com"];

/// A section, owned, as the build makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedSection {
    pub id: String,
    pub level: u8,
    pub title: String,
    pub html: String,
}

/// A page, owned, as the build makes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedPage {
    pub file: String,
    pub sections: Vec<OwnedSection>,
}

/// Why a guide can't be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Reading the folder or a page.
    Read { path: String, error: String },
    /// The folder has no Markdown pages.
    NoPages(String),
    /// A page doesn't start with a `#` title.
    NoTitle(String),
    /// A link to a guide page or heading that doesn't exist.
    BrokenLink { file: String, link: String },
    /// Two sections would have the same anchor.
    DuplicateId(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, error } => write!(f, "reading {path}: {error}"),
            Self::NoPages(dir) => write!(f, "{dir} has no .md pages"),
            Self::NoTitle(file) => write!(f, "{file} should start with a `#` title"),
            Self::BrokenLink { file, link } => write!(
                f,
                "{file} links to {link}, which isn't a page or heading of the guide"
            ),
            Self::DuplicateId(id) => write!(f, "two sections would both have the anchor #{id}"),
        }
    }
}

impl std::error::Error for Error {}

/// For a `build.rs`: compiles `dir` (the project's `docs/user`) and writes
/// it to `OUT_DIR` for [`include_guide!`](crate::include_guide), and tells
/// Cargo to build again when the guide changes.
///
/// # Panics
///
/// When the guide can't be built (a broken link fails the build, FDBK-009)
/// or `OUT_DIR` isn't set (outside a build script).
#[expect(
    clippy::disallowed_methods,
    reason = "a build script reads OUT_DIR and writes the guide there"
)]
pub fn embed(dir: impl AsRef<Path>) {
    let dir = dir.as_ref();
    println!("cargo::rerun-if-changed={}", dir.display());
    let out = env::var("OUT_DIR")
        .unwrap_or_else(|_| panic!("feedback_help::build::embed runs in a build.rs"));
    let pages = read_dir(dir)
        .and_then(|files| compile(&files))
        .unwrap_or_else(|e| panic!("feedback_help: the user guide in {}: {e}", dir.display()));
    let path = Path::new(&out).join(crate::GENERATED);
    fs::write(&path, to_rust(&pages)).unwrap_or_else(|e| panic!("writing {}: {e}", path.display()));
}

/// Every `.md` file directly in `dir`, as its name and text.
///
/// # Errors
///
/// [`Error::Read`] when the folder or a page can't be read.
#[expect(clippy::disallowed_methods, reason = "reads the guide's pages")]
pub fn read_dir(dir: &Path) -> Result<Vec<(String, String)>, Error> {
    let read_error = |path: &Path, e: std::io::Error| Error::Read {
        path: path.display().to_string(),
        error: e.to_string(),
    };
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| read_error(dir, e))? {
        let path = entry.map_err(|e| read_error(dir, e))?.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if path.is_file() && is_markdown(name) {
            let text = fs::read_to_string(&path).map_err(|e| read_error(&path, e))?;
            files.push((name.to_owned(), text));
        }
    }
    if files.is_empty() {
        return Err(Error::NoPages(dir.display().to_string()));
    }
    Ok(files)
}

/// The guide from its pages (each a file name and its Markdown):
/// [`README`] first, then the rest by name. Perseus sites and Bevy games
/// can call this and draw the sections their own way.
///
/// # Errors
///
/// [`Error::NoTitle`], [`Error::BrokenLink`] or [`Error::DuplicateId`].
pub fn compile(files: &[(String, String)]) -> Result<Vec<OwnedPage>, Error> {
    let mut files: Vec<&(String, String)> = files.iter().collect();
    files.sort_by_key(|(name, _)| (name != README, name.clone()));
    // First every heading's anchor, so links can point forwards.
    let names: HashSet<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    let mut anchors: HashMap<(String, String), String> = HashMap::new();
    let mut ids: HashMap<String, Vec<String>> = HashMap::new();
    let mut seen = HashSet::new();
    for (name, text) in &files {
        let mut slugs: HashMap<String, usize> = HashMap::new();
        let mut page_ids = Vec::new();
        for (n, (level, title)) in headings(text).into_iter().enumerate() {
            if n == 0 && level != 1 {
                return Err(Error::NoTitle(name.clone()));
            }
            let mut slug = slug(&title);
            let count = slugs.entry(slug.clone()).or_insert(0);
            if *count > 0 {
                slug = format!("{slug}-{count}");
            }
            *count += 1;
            let id = if n == 0 {
                page_id(name)
            } else if name == README {
                slug.clone()
            } else {
                format!("{}-{slug}", page_id(name))
            };
            if !seen.insert(id.clone()) {
                return Err(Error::DuplicateId(id));
            }
            anchors.insert((name.clone(), slug), id.clone());
            page_ids.push(id);
        }
        if page_ids.is_empty() {
            return Err(Error::NoTitle(name.clone()));
        }
        ids.insert(name.clone(), page_ids);
    }
    let links = Links {
        names: &names,
        anchors: &anchors,
    };
    files
        .iter()
        .map(|(name, text)| {
            let page_ids = ids.get(name).map_or(&[][..], Vec::as_slice);
            page(name, text, page_ids, &links)
        })
        .collect()
}

/// The guide as Rust: `pub static GUIDE: feedback_help::Guide`.
#[must_use]
pub fn to_rust(pages: &[OwnedPage]) -> String {
    let mut out = String::from(
        "// The user guide, written by feedback_help::build from docs/user. Don't edit.\n\
         /// The project's user guide, compiled in.\n\
         pub static GUIDE: ::feedback_help::Guide = ::feedback_help::Guide { pages: &[\n",
    );
    for page in pages {
        let _ = writeln!(
            out,
            "    ::feedback_help::Page {{ file: {:?}, sections: &[",
            page.file
        );
        for s in &page.sections {
            let _ = writeln!(
                out,
                "        ::feedback_help::Section {{ id: {:?}, level: {}, title: {:?}, html: {:?} }},",
                s.id, s.level, s.title, s.html
            );
        }
        out.push_str("    ] },\n");
    }
    out.push_str("] };\n");
    out
}

fn options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH
}

/// Each heading's level and plain words, in order.
fn headings(text: &str) -> Vec<(u8, String)> {
    let mut out = Vec::new();
    let mut current: Option<(u8, String)> = None;
    for event in Parser::new_ext(text, options()) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current = Some((number(level), String::new()));
            }
            Event::End(TagEnd::Heading(_)) => out.extend(current.take()),
            Event::Text(t) | Event::Code(t) => {
                if let Some((_, title)) = current.as_mut() {
                    title.push_str(&t);
                }
            }
            _ => {}
        }
    }
    out
}

fn number(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Whether `file` is a Markdown page (`.md`, any case).
fn is_markdown(file: &str) -> bool {
    Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
}

/// A heading's anchor as GitHub and GitLab make it: lower case, spaces as
/// hyphens, and every other mark but `-` and `_` left out.
#[must_use]
pub fn slug(title: &str) -> String {
    title
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// A page's own anchor: its file name without `.md`, and `guide` for the
/// README.
fn page_id(file: &str) -> String {
    if file == README {
        "guide".to_owned()
    } else {
        slug(file.trim_end_matches(".md"))
    }
}

/// What the guide's links can point at.
struct Links<'a> {
    names: &'a HashSet<&'a str>,
    anchors: &'a HashMap<(String, String), String>,
}

/// Where a link in the guide goes in the app.
#[derive(Debug, PartialEq, Eq)]
enum Target {
    /// A section of the guide, by anchor.
    Section(String),
    /// A web page, opened in a new tab.
    Web(String),
    /// An email address.
    Mail(String),
    /// Nowhere: the words stay, the link goes.
    Words,
}

impl Links<'_> {
    fn target(&self, file: &str, dest: &str) -> Result<Target, Error> {
        let broken = || Error::BrokenLink {
            file: file.to_owned(),
            link: dest.to_owned(),
        };
        if let Some(fragment) = dest.strip_prefix('#') {
            return self.section(file, fragment).ok_or_else(broken);
        }
        let lower = dest.to_ascii_lowercase();
        if let Some(rest) = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("http://"))
        {
            let host = rest.split(['/', '?', '#', ':']).next().unwrap_or_default();
            let forge = FORGES
                .iter()
                .any(|f| host == *f || host.ends_with(&format!(".{f}")));
            return Ok(if forge {
                Target::Words
            } else {
                Target::Web(dest.to_owned())
            });
        }
        if lower.starts_with("mailto:") {
            return Ok(Target::Mail(dest.to_owned()));
        }
        if lower.contains(':') {
            return Ok(Target::Words);
        }
        let (path, fragment) = dest.split_once('#').unwrap_or((dest, ""));
        let path = path.trim_start_matches("./");
        if path.contains('/') || !is_markdown(path) {
            // Elsewhere in the repository: never linked from an app.
            return Ok(Target::Words);
        }
        if !self.names.contains(path) {
            return Err(broken());
        }
        if fragment.is_empty() {
            return Ok(Target::Section(page_id(path)));
        }
        self.section(path, fragment).ok_or_else(broken)
    }

    fn section(&self, file: &str, fragment: &str) -> Option<Target> {
        self.anchors
            .get(&(file.to_owned(), fragment.to_owned()))
            .map(|id| Target::Section(id.clone()))
    }
}

/// `text` for an HTML attribute.
fn attribute(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// One page's sections, with `ids` from the first pass.
fn page(file: &str, text: &str, ids: &[String], links: &Links) -> Result<OwnedPage, Error> {
    let titles = headings(text);
    let mut sections: Vec<OwnedSection> = Vec::new();
    let mut body: Vec<Event> = Vec::new();
    let mut in_heading = false;
    let mut heading = 0;
    // For each open link, whether it was written as an `<a>`.
    let mut open: Vec<bool> = Vec::new();
    let flush = |sections: &mut Vec<OwnedSection>, body: &mut Vec<Event>| {
        if let Some(last) = sections.last_mut() {
            html::push_html(&mut last.html, body.drain(..));
            last.html = last.html.trim_end().to_owned();
        }
    };
    for event in Parser::new_ext(text, options()) {
        match event {
            Event::Start(Tag::Heading { .. }) => {
                flush(&mut sections, &mut body);
                in_heading = true;
            }
            Event::End(TagEnd::Heading(_)) => {
                in_heading = false;
                let (level, title) = titles.get(heading).cloned().unwrap_or_default();
                let id = ids.get(heading).cloned().unwrap_or_default();
                sections.push(OwnedSection {
                    id,
                    level,
                    title: title.trim().to_owned(),
                    html: String::new(),
                });
                heading += 1;
            }
            _ if in_heading => {}
            // Raw HTML never reaches the app.
            Event::Html(_)
            | Event::InlineHtml(_)
            | Event::Start(Tag::HtmlBlock)
            | Event::End(TagEnd::HtmlBlock) => {}
            Event::Start(Tag::Link { dest_url, .. }) => {
                let a = match links.target(file, &dest_url)? {
                    Target::Section(id) => Some(format!("<a href=\"#{}\">", attribute(&id))),
                    Target::Web(url) => Some(format!(
                        "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">",
                        attribute(&url)
                    )),
                    Target::Mail(to) => Some(format!("<a href=\"{}\">", attribute(&to))),
                    Target::Words => None,
                };
                open.push(a.is_some());
                body.extend(a.map(|a| Event::Html(a.into())));
            }
            Event::End(TagEnd::Link) => {
                if open.pop() == Some(true) {
                    body.push(Event::Html("</a>".into()));
                }
            }
            // A picture's words, not the picture: nothing is fetched.
            Event::Start(Tag::Image { .. }) => {
                body.push(Event::Html("<em class=\"help-picture\">".into()));
            }
            Event::End(TagEnd::Image) => body.push(Event::Html("</em>".into())),
            other => {
                if sections.is_empty() {
                    if matches!(&other, Event::Text(t) if t.trim().is_empty()) {
                        continue;
                    }
                    return Err(Error::NoTitle(file.to_owned()));
                }
                body.push(other);
            }
        }
    }
    flush(&mut sections, &mut body);
    Ok(OwnedPage {
        file: file.to_owned(),
        sections,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(pages: &[(&str, &str)]) -> Vec<(String, String)> {
        pages
            .iter()
            .map(|(n, t)| ((*n).to_owned(), (*t).to_owned()))
            .collect()
    }

    fn one(text: &str) -> Vec<OwnedSection> {
        let mut pages = compile(&files(&[(README, text)])).expect("compiles");
        pages.remove(0).sections
    }

    const README_MD: &str = "# A guide\n\nRead [the app](app.md) first.\n\n## Getting help\n\nSee [app help](app.md#getting-help).\n";
    const APP_MD: &str = "# Using the app\n\n## Who it's for\n\nEveryone. See [help](#getting-help).\n\n## Getting help\n\nAsk.\n";

    #[test]
    fn every_page_becomes_sections_with_anchors_readme_first() {
        let pages = compile(&files(&[("app.md", APP_MD), (README, README_MD)])).expect("compiles");
        assert_eq!(pages[0].file, README);
        let ids: Vec<Vec<(&str, u8, &str)>> = pages
            .iter()
            .map(|p| {
                p.sections
                    .iter()
                    .map(|s| (s.id.as_str(), s.level, s.title.as_str()))
                    .collect()
            })
            .collect();
        assert_eq!(
            ids,
            [
                vec![("guide", 1, "A guide"), ("getting-help", 2, "Getting help")],
                vec![
                    ("app", 1, "Using the app"),
                    ("app-who-its-for", 2, "Who it's for"),
                    ("app-getting-help", 2, "Getting help"),
                ],
            ]
        );
    }

    #[test]
    fn links_between_guide_pages_open_their_sections() {
        let pages = compile(&files(&[(README, README_MD), ("app.md", APP_MD)])).expect("compiles");
        assert_eq!(
            pages[0].sections[0].html,
            "<p>Read <a href=\"#app\">the app</a> first.</p>"
        );
        assert_eq!(
            pages[0].sections[1].html,
            "<p>See <a href=\"#app-getting-help\">app help</a>.</p>"
        );
        assert_eq!(
            pages[1].sections[1].html,
            "<p>Everyone. See <a href=\"#app-getting-help\">help</a>.</p>"
        );
    }

    #[test]
    fn a_broken_link_fails_the_build() {
        for link in ["missing.md", "app.md#no-such-heading", "#nowhere"] {
            let readme = format!("# A guide\n\n[x]({link})\n");
            assert_eq!(
                compile(&files(&[(README, &readme), ("app.md", APP_MD)])),
                Err(Error::BrokenLink {
                    file: README.to_owned(),
                    link: link.to_owned()
                }),
                "{link}"
            );
        }
    }

    #[test]
    fn raw_html_and_pictures_are_dropped() {
        let sections = one(
            "# A guide\n\n<script>alert(1)</script>\n\nHi <b onclick=\"x\">there</b>.\n\n![A phone](phone.png) ![Remote](https://example.com/x.png)\n",
        );
        assert_eq!(
            sections[0].html,
            "<p>Hi there.</p>\n<p><em class=\"help-picture\">A phone</em> <em class=\"help-picture\">Remote</em></p>"
        );
    }

    #[test]
    fn web_links_open_in_a_new_tab_and_the_repository_is_never_linked() {
        let sections = one(
            "# A guide\n\n<https://blue-eel.jimhillr.com>, [code](../src/main.rs), [a decision](../decisions/0006.md), [GitHub](https://github.com/jimhillr/monorepo), [GitLab](https://gitlab.com/x), [mail](mailto:a@example.com) and [pic](phone.png).\n",
        );
        assert_eq!(
            sections[0].html,
            "<p><a href=\"https://blue-eel.jimhillr.com\" target=\"_blank\" rel=\"noopener noreferrer\">https://blue-eel.jimhillr.com</a>, code, a decision, GitHub, GitLab, <a href=\"mailto:a@example.com\">mail</a> and pic.</p>"
        );
    }

    #[test]
    fn headings_get_forge_style_slugs_and_repeats_are_numbered() {
        assert_eq!(
            slug("How to try the experts' modes (the Practice lab)"),
            "how-to-try-the-experts-modes-the-practice-lab"
        );
        assert_eq!(slug("For teachers: My class"), "for-teachers-my-class");
        let sections = one("# A guide\n\n## Notes\n\n## Notes\n\n## `code` *words*\n");
        let ids: Vec<&str> = sections.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["guide", "notes", "notes-1", "code-words"]);
        assert_eq!(sections[3].title, "code words");
    }

    #[test]
    fn a_page_must_start_with_its_title() {
        assert_eq!(
            compile(&files(&[(README, "Hello\n\n# Later\n")])),
            Err(Error::NoTitle(README.to_owned()))
        );
        assert_eq!(
            compile(&files(&[(README, "## Not a title\n")])),
            Err(Error::NoTitle(README.to_owned()))
        );
        assert_eq!(
            compile(&files(&[(README, "no heading at all\n")])),
            Err(Error::NoTitle(README.to_owned()))
        );
    }

    #[test]
    fn two_sections_with_one_anchor_fail_the_build() {
        // README's "app-notes" heading and app.md's "Notes" both want #app-notes.
        let readme = "# A guide\n\n## App notes\n";
        let app = "# The app\n\n## Notes\n";
        assert_eq!(
            compile(&files(&[(README, readme), ("app.md", app)])),
            Err(Error::DuplicateId("app-notes".to_owned()))
        );
    }

    #[test]
    fn the_rust_holds_every_section_and_escapes_text() {
        let pages = compile(&files(&[(
            README,
            "# A \"guide\"\n\nTables, code and `<tags>`:\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
        )]))
        .expect("compiles");
        let rust = to_rust(&pages);
        assert!(rust.contains("pub static GUIDE: ::feedback_help::Guide"));
        assert!(rust.contains("title: \"A \\\"guide\\\"\""), "{rust}");
        assert!(rust.contains("<code>&lt;tags&gt;</code>"), "{rust}");
        assert!(rust.contains("<table>"), "{rust}");
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "a guide folder of its own in the temp dir"
    )]
    fn read_dir_takes_only_markdown_pages() {
        let dir = std::env::temp_dir().join(format!("feedback-help-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("nested")).expect("dir");
        fs::write(dir.join(README), "# A guide\n").expect("write");
        fs::write(dir.join("phone.png"), [0u8; 4]).expect("write");
        fs::write(dir.join("nested/inner.md"), "# Inner\n").expect("write");
        let files = read_dir(&dir).expect("reads");
        assert_eq!(files, vec![(README.to_owned(), "# A guide\n".to_owned())]);
        fs::remove_file(dir.join(README)).expect("remove");
        assert!(matches!(read_dir(&dir), Err(Error::NoPages(_))));
        let _ = fs::remove_dir_all(&dir);
    }
}
