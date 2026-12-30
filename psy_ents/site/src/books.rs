//! Which editions of each book are on the site (`books.toml`), and the words
//! of each from its manuscripts.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::Context as _;
use serde::Deserialize;

use crate::downloads::{self, Download};
use crate::manuscript::{self, Manuscript, Spread};

/// One book as `books.toml` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub n: usize,
    /// Its address, `/books/<slug>`, the same for every edition.
    pub slug: String,
    /// The version folders people can read it from, such as `v4`, newest
    /// first.
    pub editions: Vec<String>,
    /// One sentence about the newest edition's story, for its card.
    pub blurb: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    book: Vec<Entry>,
}

/// One edition of a book on the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    pub entry: Entry,
    /// Which of the entry's editions this is.
    pub edition: String,
    pub title: String,
    /// The part of science it is about, where the edition names one.
    pub topic: Option<String>,
    pub spreads: Vec<Spread>,
    /// The SHA-256 of its picture pack, which names its picture folder, so
    /// browsers can keep pictures forever and a new edition shows at once.
    pub pictures: String,
    /// The PDFs to keep or print. Only the newest edition offers them, so a
    /// deploy doesn't bring every PDF there ever was.
    pub downloads: Vec<Download>,
}

impl Book {
    /// Whether this is the edition the book opens on.
    #[must_use]
    pub fn is_newest(&self) -> bool {
        self.entry.editions.first() == Some(&self.edition)
    }

    /// Its page's path.
    #[must_use]
    pub fn path(&self) -> String {
        self.entry.path_of(&self.edition)
    }

    /// Its number, such as `4` for `v4`.
    #[must_use]
    pub fn version(&self) -> &str {
        number(&self.edition)
    }

    /// One sentence under its title. An older edition can tell another story
    /// than the blurb, so it says what it is instead.
    #[must_use]
    pub fn about(&self) -> String {
        if self.is_newest() {
            return self.entry.blurb.clone();
        }
        let newest = self.entry.editions.first().map_or("", |e| number(e));
        format!("This is an older version of the book. The newest is version {newest}.")
    }

    /// The folder of its pictures, under the site's root.
    #[must_use]
    pub fn folder(&self) -> String {
        format!("/pictures/{}", self.pictures.get(..16).unwrap_or_default())
    }

    /// Page `page`'s picture, counting from 1.
    #[must_use]
    pub fn picture(&self, page: usize) -> String {
        format!("{}/{page:02}.webp", self.folder())
    }

    /// The small cover its card shows.
    #[must_use]
    pub fn cover(&self) -> String {
        format!("{}/cover.webp", self.folder())
    }

    /// Its ten science words, in story order.
    #[must_use]
    pub fn words(&self) -> Vec<&str> {
        let words = self.spreads.iter().map(|s| s.word.as_str());
        words.filter(|w| !w.is_empty()).collect()
    }
}

impl Entry {
    /// The page of one of its editions. The newest has the book's own
    /// address, so a link to the book always opens the newest.
    #[must_use]
    pub fn path_of(&self, edition: &str) -> String {
        if self
            .editions
            .first()
            .is_some_and(|newest| newest == edition)
        {
            format!("/books/{}", self.slug)
        } else {
            format!("/books/{}/{edition}", self.slug)
        }
    }
}

/// An edition's number, such as `4` for `v4`.
#[must_use]
pub fn number(edition: &str) -> &str {
    edition.trim_start_matches('v')
}

/// The entries of `books.toml`.
///
/// # Errors
/// When the file can't be read, its numbers don't run from 1, or a book's
/// editions aren't newest first.
#[expect(clippy::disallowed_methods, reason = "reads books.toml")]
pub fn entries(site: &Path) -> anyhow::Result<Vec<Entry>> {
    let path = site.join("books.toml");
    let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let list: List = toml::from_str(&text).with_context(|| path.display().to_string())?;
    for (i, entry) in list.book.iter().enumerate() {
        anyhow::ensure!(entry.n == i + 1, "{} is out of order", entry.slug);
        let numbers: Vec<u32> = entry
            .editions
            .iter()
            .map(|e| number(e).parse())
            .collect::<Result<_, _>>()
            .with_context(|| format!("{}: an edition is a v and a number", entry.slug))?;
        anyhow::ensure!(
            !numbers.is_empty() && numbers.is_sorted_by(|a, b| a > b),
            "{}: list its editions newest first",
            entry.slug
        );
    }
    Ok(list.book)
}

/// The newest edition of every book.
///
/// # Errors
/// As [`load_all`].
pub fn load(site: &Path) -> anyhow::Result<Vec<Book>> {
    let mut books = load_all(site)?;
    books.retain(Book::is_newest);
    Ok(books)
}

/// Every edition of every book on the site, with its words and the name of
/// its pictures: in reading order, each book's newest first.
///
/// # Errors
/// When a book has no manuscript or no picture pack in one of its editions,
/// or its newest edition has no PDFs.
pub fn load_all(site: &Path) -> anyhow::Result<Vec<Book>> {
    let mut editions: BTreeMap<String, Vec<Manuscript>> = BTreeMap::new();
    let mut books = Vec::new();
    for entry in entries(site)? {
        for (age, edition) in entry.editions.iter().enumerate() {
            if !editions.contains_key(edition) {
                let folder = site.join("..").join(edition).join("manuscripts");
                editions.insert(edition.clone(), manuscript::read(&folder)?);
            }
            let words = editions
                .get(edition)
                .and_then(|all| all.iter().find(|m| m.n == entry.n))
                .with_context(|| format!("{} has no {edition} manuscript", entry.slug))?;
            anyhow::ensure!(
                words.spreads.len() == crate::pack::SPREADS,
                "{} {edition} has {} spreads",
                entry.slug,
                words.spreads.len()
            );
            books.push(Book {
                title: words.title.clone(),
                topic: words.sub.clone(),
                spreads: words.spreads.clone(),
                pictures: crate::pack::digest(&crate::pack::path(site, edition, &entry.slug))?,
                downloads: if age == 0 {
                    downloads::find(site, edition, entry.n, &entry.slug)?
                } else {
                    Vec::new()
                },
                edition: edition.clone(),
                entry: entry.clone(),
            });
        }
    }
    Ok(books)
}

/// What a stretch of verse is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Plain,
    /// `*word*`: real science.
    Science,
    /// `~word~`: a pretend power.
    Pretend,
}

/// Split a line of verse at its marks.
#[must_use]
pub fn inked(line: &str) -> Vec<(Ink, String)> {
    let mut out: Vec<(Ink, String)> = Vec::new();
    let mut ink = Ink::Plain;
    let mut text = String::new();
    for c in line.chars() {
        let mark = match c {
            '*' => Ink::Science,
            '~' => Ink::Pretend,
            _ => {
                text.push(c);
                continue;
            }
        };
        if !text.is_empty() {
            out.push((ink, std::mem::take(&mut text)));
        }
        ink = if ink == mark { Ink::Plain } else { mark };
    }
    if !text.is_empty() {
        out.push((ink, text));
    }
    out
}

/// A line of verse with its marks taken off.
#[must_use]
pub fn plain(line: &str) -> String {
    line.replace(['*', '~'], "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_become_ink() {
        assert_eq!(
            inked("that’s *condensation*, and ~shrank~"),
            [
                (Ink::Plain, "that’s ".to_string()),
                (Ink::Science, "condensation".to_string()),
                (Ink::Plain, ", and ".to_string()),
                (Ink::Pretend, "shrank".to_string()),
            ]
        );
        assert_eq!(plain("*a* ~b~"), "a b");
    }
}
