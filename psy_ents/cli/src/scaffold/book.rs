//! The manuscript side of a scaffold: a book from `books.json` (the
//! version 3 manuscript data), who is in it, and where each spread's verse
//! sits (its calm area).

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// One book from `books.json`. Fields the scaffold doesn't use are ignored.
#[derive(Clone, Debug, Deserialize)]
pub struct Book {
    pub n: u32,
    pub slug: String,
    pub title: String,
    /// The people, for example `Kate (a child who climbs) and Ben (...)`.
    #[serde(default)]
    pub humans: String,
    /// The psy-ents, for example `Twig (can hear thoughts), ..., with Miss Willow (...)`.
    #[serde(default)]
    pub cast: String,
    /// A clue in words to one hidden thing, for the back cover.
    #[serde(default)]
    pub hint: String,
    pub spreads: Vec<Spread>,
}

/// One spread of a book.
#[derive(Clone, Debug, Deserialize)]
pub struct Spread {
    /// The science word, empty on a spread without one.
    #[serde(default)]
    pub word: String,
    /// The verse; `*word*` marks science, `~words~` marks a power.
    pub lines: Vec<String>,
    /// Where the verse sits, the manuscript's "words:" note, for example
    /// `top left` or `across the top`.
    #[serde(default)]
    pub place: String,
    /// What the picture shows, the manuscript's staging note.
    #[serde(default)]
    pub pic: String,
}

/// Read every book from `books.json`.
///
/// # Errors
///
/// When the text is not a list of books.
pub fn parse_books(json: &str) -> Result<Vec<Book>> {
    serde_json::from_str(json).context("reading books.json")
}

/// Find a book by its slug (`01-go-climbing`), its slug without the number
/// (`go-climbing`) or its number (`1`).
///
/// # Errors
///
/// When no book matches.
pub fn find<'a>(books: &'a [Book], key: &str) -> Result<&'a Book> {
    let by_number = key.parse::<u32>().ok();
    books
        .iter()
        .find(|b| {
            b.slug == key
                || b.slug.split_once('-').is_some_and(|(_, rest)| rest == key)
                || Some(b.n) == by_number
        })
        .with_context(|| format!("no book {key} in books.json"))
}

/// A name as used in layer ids: `Miss Willow` becomes `miss-willow`.
#[must_use]
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// What the book calls each entry of a character list: `his Aunt Lou` is
/// `Lou`, `their mom walking behind` is `Mom` and `cooking for Gran` is
/// `Gran`. An entry that only says who the next one is (`her grandfather,
/// Pop`) has no name of its own.
#[must_use]
pub fn called(entries: &[String]) -> Vec<Option<String>> {
    let capital = |w: &&str| w.starts_with(char::is_uppercase);
    let one = |i: usize| {
        let words: Vec<&str> = entries[i].split_whitespace().collect();
        let name: Vec<&str> = words
            .iter()
            .filter(|w| !matches!(**w, "Aunt" | "Uncle"))
            .filter(|w| capital(w))
            .copied()
            .collect();
        if !name.is_empty() {
            return Some(name.join(" "));
        }
        if entries.get(i + 1).is_some_and(|next| {
            let mut next = next.split_whitespace();
            next.next().as_ref().is_some_and(capital) && next.next().is_none()
        }) {
            return None;
        }
        let whose = words
            .iter()
            .position(|w| matches!(*w, "their" | "his" | "her"));
        let kin = whose.and_then(|at| words.get(at + 1))?;
        let kin = kin.trim_end_matches("'s").trim_end_matches("’s");
        let mut letters = kin.chars();
        let first = letters.next()?;
        Some(first.to_uppercase().chain(letters).collect())
    };
    (0..entries.len()).map(one).collect()
}

/// The names in a list such as `Twig (can hear thoughts), Fern (...), with
/// Miss Willow (...)` or `Sam (...) and his Aunt Lou (...)`.
#[must_use]
pub fn names(list: &str) -> Vec<String> {
    let mut bare = String::new();
    let mut depth = 0_u32;
    for c in list.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => bare.push(c),
            _ => {}
        }
    }
    let entries: Vec<String> = bare
        .replace(" and ", ",")
        .split(',')
        .map(|n| n.trim().trim_start_matches("with ").trim().to_owned())
        .filter(|n| !n.is_empty())
        .collect();
    called(&entries).into_iter().flatten().collect()
}

/// Whether `text` has `name` as whole words: `Ben` is not in `bench`.
fn mentions(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        ![before, after]
            .into_iter()
            .flatten()
            .any(char::is_alphanumeric)
    })
}

impl Book {
    /// Everyone who should get a layer of their own: the psy-ents, then the
    /// people, as layer slugs.
    #[must_use]
    pub fn figures(&self) -> Vec<String> {
        names(&self.cast)
            .iter()
            .chain(&names(&self.humans))
            .map(|n| slug(n))
            .collect()
    }

    /// Whom a spread's staging note names, as layer slugs. A spread with no
    /// note is taken to show everyone.
    #[must_use]
    pub fn expected(&self, spread: &Spread) -> Vec<String> {
        let everyone = [names(&self.cast), names(&self.humans)].concat();
        everyone
            .iter()
            .filter(|n| spread.pic.is_empty() || mentions(&spread.pic, n))
            .map(|n| slug(n))
            .collect()
    }

    /// What the book is about: "Swimming" in "Swimming Psy-Ents".
    #[must_use]
    pub fn activity(&self) -> &str {
        let title = self.title.as_str();
        title
            .strip_suffix("Psy-Ents")
            .or_else(|| title.strip_prefix("The Psy-Ents"))
            .unwrap_or(title)
            .trim()
    }

    /// The book's science words, in the order they come up.
    #[must_use]
    pub fn science_words(&self) -> Vec<String> {
        self.spreads
            .iter()
            .filter(|s| !s.word.is_empty())
            .map(|s| s.word.clone())
            .collect()
    }

    /// Spread `number`, counted from 1.
    ///
    /// # Errors
    ///
    /// When the book has no such spread.
    pub fn spread(&self, number: usize) -> Result<&Spread> {
        if number == 0 || number > self.spreads.len() {
            bail!(
                "{} has spreads 1 to {}, not {number}",
                self.slug,
                self.spreads.len()
            );
        }
        Ok(&self.spreads[number - 1])
    }
}

/// A rectangle in the drawing kit's spread units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The drawing kit's spread: two square pages with bleed, 1325 x 675.
pub const KIT_SPREAD: (f64, f64) = (1325.0, 675.0);
/// One square page with bleed, 675 x 675: a cover.
pub const KIT_PAGE: f64 = 675.0;
/// One verse line's height in the kit's units.
const LINE: f64 = 33.0;
/// The science word's badge under the verse.
const BADGE: f64 = 26.0;

/// Where the verse sits (the calm area), the same rule the version 3 kit
/// uses to place its verse panel, so the scaffold and the book agree.
#[must_use]
pub fn calm_rect(spread: &Spread) -> Rect {
    let place = spread.place.to_lowercase();
    let wide = place.contains("across") || place.contains("both pages");
    let lines = spread.lines.len();
    let rows = if wide { lines.div_ceil(2) } else { lines };
    #[expect(clippy::cast_precision_loss, reason = "a verse has a few lines")]
    let h = rows as f64 * LINE + 34.0;
    let badge = if spread.word.is_empty() { 0.0 } else { BADGE };
    let w = if wide { 1175.0 } else { 575.0 };
    let x = if wide {
        75.0
    } else if place.contains("loop") {
        375.0
    } else if place.contains("right") {
        705.0
    } else {
        45.0
    };
    let y = if place.contains("top") || place.is_empty() {
        36.0
    } else if place.contains("lower") || place.contains("bottom") {
        KIT_SPREAD.1 - 34.0 - h - badge
    } else {
        (KIT_SPREAD.1 - h - badge) / 2.0
    };
    Rect {
        x,
        y,
        w,
        h: h + badge,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spread(place: &str, lines: usize, word: &str) -> Spread {
        Spread {
            word: word.into(),
            lines: vec!["a line".into(); lines],
            place: place.into(),
            pic: String::new(),
        }
    }

    #[test]
    fn names_and_slugs() {
        let cast = "Twig (can hear thoughts), Fern (can move things with a thought), Pip (can shrink), with Miss Willow (can peek through time)";
        assert_eq!(names(cast), ["Twig", "Fern", "Pip", "Miss Willow"]);
        let humans = "Kate (a child who climbs) and Ben (the grown-up who holds her rope)";
        assert_eq!(names(humans), ["Kate", "Ben"]);
        for (list, who) in [
            ("Sam (a child) and his Aunt Lou (a grown-up)", "Sam Lou"),
            ("Rose (a child) and her grandfather, Pop", "Rose Pop"),
            (
                "Jack and his big sister May (children), with their dad",
                "Jack May Dad",
            ),
            (
                "Tess and Ray (children), with their dad, cooking for Gran",
                "Tess Ray Dad Gran",
            ),
            (
                "Jo and Kai (children), with their mom walking behind",
                "Jo Kai Mom",
            ),
            (
                "Ty and Ida (children), with their mom, rafting to their dad's camp",
                "Ty Ida Mom Dad",
            ),
            ("Nia, Leo and little Joy (children)", "Nia Leo Joy"),
        ] {
            assert_eq!(names(list).join(" "), who, "{list}");
        }
        assert_eq!(slug("Miss Willow"), "miss-willow");
        assert_eq!(slug(" Mr. Rowan "), "mr-rowan");
    }

    #[test]
    fn calm_area_follows_the_place_note() {
        let tl = calm_rect(&spread("top left", 4, "granite"));
        assert_eq!((tl.x, tl.y, tl.w), (45.0, 36.0, 575.0));
        assert!((tl.h - (4.0 * 33.0 + 34.0 + 26.0)).abs() < 1e-9);
        let br = calm_rect(&spread("bottom right", 4, ""));
        assert_eq!(br.x, 705.0);
        assert!((br.y + br.h - (675.0 - 34.0)).abs() < 1e-9);
        let wide = calm_rect(&spread("across the top, both pages", 6, ""));
        assert_eq!((wide.x, wide.w), (75.0, 1175.0));
        assert!((wide.h - (3.0 * 33.0 + 34.0)).abs() < 1e-9);
    }

    #[test]
    fn a_staging_note_says_who_to_expect() -> Result<()> {
        let books = parse_books(
            r#"[{"n": 1, "slug": "01-go-climbing", "title": "Go Climbing", "spreads": [],
              "cast": "Twig (can hear thoughts), with Miss Willow (can peek through time)",
              "humans": "Kate (a child) and Ben (a grown-up)"}]"#,
        )?;
        let mut page = spread("top left", 4, "");
        assert_eq!(books[0].expected(&page).len(), 4);
        page.pic = "Kate sits on a bench. Miss Willow holds Twig’s hand.".into();
        assert_eq!(books[0].expected(&page), ["twig", "miss-willow", "kate"]);
        Ok(())
    }

    #[test]
    fn finds_a_book_three_ways() -> Result<()> {
        let books = parse_books(
            r#"[{"n": 1, "slug": "01-go-climbing", "title": "Go Climbing", "spreads": []}]"#,
        )?;
        assert_eq!(find(&books, "01-go-climbing")?.n, 1);
        assert_eq!(find(&books, "go-climbing")?.n, 1);
        assert_eq!(find(&books, "1")?.n, 1);
        assert!(find(&books, "2").is_err());
        Ok(())
    }
}
