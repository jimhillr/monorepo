//! Which edition of each book is on the site (`books.toml`), and the words
//! of that edition from its manuscripts.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::Context as _;
use serde::Deserialize;

/// One book as `books.toml` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub n: usize,
    /// Its address, `/books/<slug>`, the same for every edition.
    pub slug: String,
    /// The version folder it comes from, such as `v4`.
    pub edition: String,
    /// One sentence for its card.
    pub blurb: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    book: Vec<Entry>,
}

/// One two-page opening of the story.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Spread {
    /// Its science word; empty on the first and last.
    pub word: String,
    /// The verse, with `*science*` and `~pretend power~` marks.
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Manuscript {
    n: usize,
    title: String,
    /// The part of science it is about, such as `Forces and motion`.
    sub: String,
    spreads: Vec<Spread>,
}

/// A book on the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    pub entry: Entry,
    pub title: String,
    pub topic: String,
    pub spreads: Vec<Spread>,
    /// The SHA-256 of its picture pack, which names its picture folder, so
    /// browsers can keep pictures forever and a new edition shows at once.
    pub pictures: String,
}

impl Book {
    /// Its page's path.
    #[must_use]
    pub fn path(&self) -> String {
        format!("/books/{}", self.entry.slug)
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

/// The entries of `books.toml`.
///
/// # Errors
/// When the file can't be read, or its numbers don't run from 1.
#[expect(clippy::disallowed_methods, reason = "reads books.toml")]
pub fn entries(site: &Path) -> anyhow::Result<Vec<Entry>> {
    let path = site.join("books.toml");
    let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    let list: List = toml::from_str(&text).with_context(|| path.display().to_string())?;
    for (i, entry) in list.book.iter().enumerate() {
        anyhow::ensure!(entry.n == i + 1, "{} is out of order", entry.slug);
    }
    Ok(list.book)
}

/// Every book on the site, with its words and the name of its pictures.
///
/// # Errors
/// When a book has no manuscript in its edition, or no picture pack.
#[expect(clippy::disallowed_methods, reason = "reads the manuscripts")]
pub fn load(site: &Path) -> anyhow::Result<Vec<Book>> {
    let mut editions: BTreeMap<String, Vec<Manuscript>> = BTreeMap::new();
    let mut books = Vec::new();
    for entry in entries(site)? {
        if !editions.contains_key(&entry.edition) {
            let path = site
                .join("..")
                .join(&entry.edition)
                .join("manuscripts/books.json");
            let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
            editions.insert(entry.edition.clone(), serde_json::from_str(&text)?);
        }
        let manuscript = editions
            .get(&entry.edition)
            .and_then(|all| all.iter().find(|m| m.n == entry.n))
            .with_context(|| format!("{} has no {} manuscript", entry.slug, entry.edition))?;
        anyhow::ensure!(
            manuscript.spreads.len() == crate::pack::SPREADS,
            "{} has {} spreads",
            entry.slug,
            manuscript.spreads.len()
        );
        let pack = crate::pack::path(site, &entry.slug);
        books.push(Book {
            title: manuscript.title.clone(),
            topic: manuscript.sub.clone(),
            spreads: manuscript.spreads.clone(),
            pictures: crate::pack::digest(&pack)?,
            entry,
        });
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
