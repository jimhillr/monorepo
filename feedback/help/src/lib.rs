//! In-app user guides
//! ([plan](../../../standards/docs/plans/2026-11-user-feedback.md#in-app-user-guides),
//! FDBK-005, FDBK-009).
//!
//! Every project already writes its user guide in `docs/user/*.md`
//! (decision 0017). At build time [`build::embed`] turns those pages into
//! sections, each a heading with its anchor and its body as plain HTML, and
//! writes them as Rust; the app then has the guide compiled in with
//! [`include_guide!`], so help works offline and fetches nothing.
//!
//! ```ignore
//! // build.rs (build-dependency `feedback_help` with feature `build`)
//! fn main() {
//!     feedback_help::build::embed("../docs/user");
//! }
//!
//! // src/help.rs
//! feedback_help::include_guide!();
//! // GUIDE: feedback_help::Guide
//! ```
//!
//! This side has no Markdown parser and no I/O, so it costs the app's wasm
//! only the guide's own text. `feedback_dioxus` draws it (`HelpPanel`,
//! `HelpLink`); other hosts (a Perseus site, a Bevy game) can draw the same
//! [`Section`]s their own way.

#[cfg(feature = "build")]
pub mod build;

/// The name of the file [`build::embed`] writes in `OUT_DIR`, which
/// [`include_guide!`] includes.
pub const GENERATED: &str = "feedback_help_guide.rs";

/// The title of the section shown first: decision 0017 has every guide
/// say how to get help, and someone opening help most likely needs it.
pub const GETTING_HELP: &str = "Getting help";

/// Includes the guide [`build::embed`] wrote, as `GUIDE`.
#[macro_export]
macro_rules! include_guide {
    () => {
        include!(concat!(env!("OUT_DIR"), "/feedback_help_guide.rs"));
    };
}

/// A project's whole user guide: its `docs/user/` pages, `README.md` first
/// and then the rest by file name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guide {
    pub pages: &'static [Page],
}

/// One page of the guide, one Markdown file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    /// The file's name, such as `blue-eel.md`.
    pub file: &'static str,
    /// Its sections in order. The first is the page's own `#` title.
    pub sections: &'static [Section],
}

/// A heading and what follows it up to the next heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section {
    /// The anchor: the heading's GitHub-style slug, after the page's name
    /// for every page but `README.md` (`blue-eel-getting-help`), or the
    /// page's name for its title (`blue-eel`, and `guide` for the
    /// README). Unique in the guide, so `#id` deep links to it.
    pub id: &'static str,
    /// The Markdown heading level, 1 to 6.
    pub level: u8,
    /// The heading's words, as plain text.
    pub title: &'static str,
    /// The body as HTML: no raw HTML from the Markdown, no pictures (their
    /// words instead), links within the guide as `#id`, links to the web
    /// opening in a new tab, and links to the repository dropped (apps
    /// never link to a forge).
    pub html: &'static str,
}

impl Page {
    /// The page's title, its `#` heading.
    #[must_use]
    pub fn title(&self) -> &'static str {
        self.sections.first().map_or("", |s| s.title)
    }
}

/// A section as help shows it: `heading` is the HTML heading level to
/// draw it at, 2 to 6, under the panel's own `h1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub heading: u8,
    pub section: &'static Section,
}

impl Guide {
    /// Every section, as help shows them: the first page's
    /// [`GETTING_HELP`] section (and the sections under it) first, then
    /// every page in order without it. Each page's title is an `h2`.
    #[must_use]
    pub fn in_help_order(&self) -> Vec<Entry> {
        let first_help = self.getting_help();
        let mut out = Vec::new();
        if let Some(help) = first_help {
            let top = help.first().map_or(2, |s| s.level);
            out.extend(help.iter().map(|section| Entry {
                heading: shift(section.level, top),
                section,
            }));
        }
        for page in self.pages {
            for section in page.sections {
                let moved = first_help.is_some_and(|help| help.iter().any(|h| h.id == section.id));
                if !moved {
                    out.push(Entry {
                        heading: shift(section.level, 1),
                        section,
                    });
                }
            }
        }
        out
    }

    /// The first page's [`GETTING_HELP`] section and the sections under
    /// it, if it has one.
    #[must_use]
    pub fn getting_help(&self) -> Option<&'static [Section]> {
        let sections = self.pages.first()?.sections;
        let at = sections
            .iter()
            .position(|s| s.level > 1 && s.title.eq_ignore_ascii_case(GETTING_HELP))?;
        let level = sections[at].level;
        let end = sections[at + 1..]
            .iter()
            .position(|s| s.level <= level)
            .map_or(sections.len(), |n| at + 1 + n);
        Some(&sections[at..end])
    }

    /// The sections whose heading holds every word of `query`, ignoring
    /// case, in help order. An empty query matches every section.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<Entry> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        self.in_help_order()
            .into_iter()
            .filter(|entry| {
                let title = entry.section.title.to_lowercase();
                words.iter().all(|w| title.contains(w.as_str()))
            })
            .collect()
    }

    /// The section with anchor `id`.
    #[must_use]
    pub fn find(&self, id: &str) -> Option<&'static Section> {
        self.pages
            .iter()
            .flat_map(|p| p.sections.iter())
            .find(|s| s.id == id)
    }
}

/// A Markdown level as an HTML heading under the panel's `h1`: `top`
/// becomes `h2`, and nothing goes past `h6`.
fn shift(level: u8, top: u8) -> u8 {
    (level.saturating_sub(top) + 2).min(6)
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn section(id: &'static str, level: u8, title: &'static str) -> Section {
        Section {
            id,
            level,
            title,
            html: "",
        }
    }

    static README: [Section; 4] = [
        section("guide", 1, "A user guide"),
        section("who-its-for", 2, "Who it's for"),
        section("getting-help", 2, "Getting help"),
        section("getting-help-by-email", 3, "By email"),
    ];
    static APP: [Section; 3] = [
        section("app", 1, "Using the app"),
        section("app-getting-started", 2, "Getting started"),
        section("app-getting-help", 2, "Getting help"),
    ];
    static PAGES: [Page; 2] = [
        Page {
            file: "README.md",
            sections: &README,
        },
        Page {
            file: "app.md",
            sections: &APP,
        },
    ];
    const GUIDE: Guide = Guide { pages: &PAGES };

    fn ids(entries: &[Entry]) -> Vec<(&str, u8)> {
        entries.iter().map(|e| (e.section.id, e.heading)).collect()
    }

    #[test]
    fn getting_help_comes_first_and_every_page_title_is_an_h2() {
        assert_eq!(
            ids(&GUIDE.in_help_order()),
            [
                ("getting-help", 2),
                ("getting-help-by-email", 3),
                ("guide", 2),
                ("who-its-for", 3),
                ("app", 2),
                ("app-getting-started", 3),
                ("app-getting-help", 3),
            ]
        );
    }

    #[test]
    fn search_matches_every_word_of_a_heading_ignoring_case() {
        assert_eq!(
            ids(&GUIDE.search("  HELP getting ")),
            [("getting-help", 2), ("app-getting-help", 3)]
        );
        assert_eq!(GUIDE.search("").len(), 7);
        assert_eq!(GUIDE.search("nothing like this"), []);
    }

    #[test]
    fn a_guide_without_getting_help_keeps_its_order() {
        static ONLY: [Page; 1] = [Page {
            file: "app.md",
            sections: &[section("app", 1, "Using the app"), section("x", 2, "X")],
        }];
        let guide = Guide { pages: &ONLY };
        assert!(guide.getting_help().is_none());
        assert_eq!(ids(&guide.in_help_order()), [("app", 2), ("x", 3)]);
        assert_eq!(ONLY[0].title(), "Using the app");
    }

    #[test]
    fn find_opens_a_section_by_its_anchor() {
        assert_eq!(
            GUIDE.find("app-getting-started").map(|s| s.title),
            Some("Getting started")
        );
        assert!(GUIDE.find("missing").is_none());
    }

    #[test]
    fn headings_stop_at_h6() {
        assert_eq!(shift(6, 1), 6);
        assert_eq!(shift(1, 1), 2);
    }
}
