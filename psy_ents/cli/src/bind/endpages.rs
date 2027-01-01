//! The two pages after the story: "Meet the Psy-Ents" (who was in the book,
//! the proper word for each pretend power, the science words)
//! and "More Psy-Ents adventures".

use std::fmt::Write as _;

use anyhow::{Result, bail};
use design_system_copyright::notice;

use super::PAGE;
use super::covers::{SOFT, color_key};
use super::lettering::{Lettering, Style, heading, text};
use super::verse::magnifier;
use crate::batch::described;
use crate::scaffold::book::Book;
use crate::scaffold::compose::{PAPER, POWER, SCIENCE};

/// The most psy-ents the Meet page has room for.
const MOST: usize = 4;
const MIDDLE: f64 = PAGE / 2.0;
/// A portrait's radius.
const ROUND: f64 = 56.0;

/// The proper word for each pretend power (Jim, 2026-12-22: "has
/// telekinesis (can move things with a thought)").
const POWERS: [(&str, &str); 11] = [
    ("can hear thoughts", "telepathy"),
    ("can move things with a thought", "telekinesis"),
    ("can shrink", "size-shifting"),
    ("can see through things", "x-ray vision"),
    ("can talk to animals", "animal speech"),
    ("can feel what others feel", "empathy"),
    ("can fly", "levitation"),
    ("can slow down time", "chronokinesis"),
    ("can peek through time", "clairvoyance"),
    ("can glow", "luminescence"),
    ("can make a safe bubble", "a force field"),
];

/// The proper word for a power, when it has one.
#[must_use]
pub fn power_name(note: &str) -> Option<&'static str> {
    POWERS.iter().find(|(n, _)| *n == note).map(|(_, w)| *w)
}

/// A portrait's name among the book's pictures.
#[must_use]
pub fn portrait(slug: &str) -> String {
    format!("portrait-{slug}")
}

fn paper() -> String {
    format!(r#"<rect width="{PAGE}" height="{PAGE}" fill="{PAPER}"/>"#)
}

/// The Meet page. `portraits` names the psy-ents a picture was found for.
/// Nothing hides here or on the covers (Jim, 2026-12-24).
///
/// # Errors
///
/// When the book has more psy-ents than the page has room for.
pub fn meet(book: &Book, portraits: &[String], letters: &Lettering) -> Result<String> {
    let cast = described(&book.cast);
    if cast.len() > MOST {
        bail!(
            "{} has {} psy-ents; the Meet page has room for {MOST}",
            book.slug,
            cast.len()
        );
    }
    let mut out = paper();
    out.push_str(&heading(MIDDLE, 70.0, "Meet the Psy-Ents", 40.0));
    out.push_str(&text(MIDDLE, 98.0, "in this book", Style::new(20.0)));
    for (i, (slug, name, note)) in cast.iter().enumerate() {
        let alone = i + 1 == cast.len() && i % 2 == 0;
        let x = if alone {
            MIDDLE
        } else if i % 2 == 0 {
            180.0
        } else {
            495.0
        };
        let y = if i < 2 { 232.0 } else { 428.0 };
        if portraits.contains(slug) {
            let _ = write!(
                out,
                r#"<clipPath id="round-{slug}"><circle cx="{x}" cy="{cy}" r="{ROUND}"/></clipPath><image href="{href}" x="{left}" y="{top}" width="{d}" height="{d}" clip-path="url(#round-{slug})"/><circle cx="{x}" cy="{cy}" r="{ROUND}" fill="none" stroke="{POWER}" stroke-width="4"/>"#,
                href = portrait(slug),
                cy = y - ROUND - 4.0,
                left = x - ROUND,
                top = y - 2.0 * ROUND - 4.0,
                d = 2.0 * ROUND,
            );
        }
        out.push_str(&text(
            x,
            y + 22.0,
            name,
            Style::bold(23.0, crate::scaffold::compose::INK),
        ));
        let proper = power_name(note);
        out.push_str(&text(
            x,
            y + 44.0,
            &proper.map_or_else(|| note.clone(), |p| format!("has {p}")),
            Style::bold(17.5, POWER),
        ));
        if proper.is_some() {
            out.push_str(&text(
                x,
                y + 63.0,
                &format!("({note})"),
                Style::new(14.5).color(SOFT),
            ));
        }
    }
    out.push_str(&science(book, letters));
    out.push_str(&color_key(648.0, 14.5));
    Ok(out)
}

/// The science words under a rule, four and then three to a row.
fn science(book: &Book, letters: &Lettering) -> String {
    let words = book.science_words();
    let title = "Real science in this book";
    let half = letters.width(title, true) * 10.0;
    let mut out =
        r##"<line x1="80" y1="506" x2="595" y2="506" stroke="#E8DCC0" stroke-width="3"/>"##
            .to_owned();
    out.push_str(&magnifier(MIDDLE - half - 20.0, 529.0, 0.9));
    out.push_str(&text(MIDDLE, 536.0, title, Style::bold(20.0, SCIENCE)));
    let (first, rest) = words.split_at(words.len().min(4));
    let rows = std::iter::once(first).chain(rest.chunks(3));
    for (row, y) in rows.zip([564.0, 589.0, 614.0]) {
        out.push_str(&text(MIDDLE, y, &row.join("  ·  "), Style::new(17.5)));
    }
    out
}

/// The page of every book in the series, this one marked, and the copyright
/// line with the `year` the book was made (COPY-102, COPY-103).
#[must_use]
pub fn more(books: &[Book], this: &Book, year: i64) -> String {
    let mut out = paper();
    out.push_str(&heading(MIDDLE, 70.0, "More Psy-Ents adventures", 34.0));
    #[expect(clippy::cast_precision_loss, reason = "a series has a few dozen books")]
    let step = (500.0 / books.len().max(1) as f64).min(25.0);
    let mut y = 105.0;
    for book in books {
        let line = format!("{}. {}", book.n, book.title);
        let style = if book.n == this.n {
            Style::bold(step * 0.67, SCIENCE)
        } else {
            Style::new(step * 0.67)
        };
        out.push_str(&text(MIDDLE, y, &line, style));
        y += step;
    }
    out.push_str(&text(
        MIDDLE,
        624.0,
        "Small things hide in every book. Look closely!",
        Style::bold(17.0, POWER),
    ));
    out.push_str(&text(
        MIDDLE,
        647.0,
        &notice(year),
        Style::new(13.0).color(SOFT),
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scaffold::book::parse_books;

    fn book(cast: &str) -> Result<Book> {
        let json = format!(
            r#"[{{"n": 1, "slug": "01-go-climbing", "title": "Go Climbing", "cast": "{cast}",
                "spreads": [{{"lines": []}}, {{"word": "gravity", "lines": []}}]}}]"#
        );
        Ok(parse_books(&json)?.remove(0))
    }

    #[test]
    fn meet_names_each_power_and_its_proper_word() -> Result<()> {
        let letters = Lettering::new()?;
        let b = book("Fern (can move things with a thought), Pip (can juggle)")?;
        let page = meet(&b, &["fern".into()], &letters)?;
        for part in [
            ">has telekinesis<",
            ">(can move things with a thought)<",
            ">can juggle<",
            ">gravity<",
            r#"href="portrait-fern""#,
        ] {
            assert!(page.contains(part), "{part}");
        }
        assert!(!page.contains("portrait-pip"));
        let five = book("A (a), B (b), C (c), D (d), E (e)")?;
        assert!(meet(&five, &[], &letters).is_err());
        Ok(())
    }

    #[test]
    fn more_marks_this_book() -> Result<()> {
        let b = book("")?;
        let page = more(std::slice::from_ref(&b), &b, 2031);
        assert!(page.contains(&format!(
            r#"text-anchor="middle" fill="{SCIENCE}">1. Go Climbing"#
        )));
        assert!(page.contains(">© 2031 Jim Hill<"), "{page}");
        Ok(())
    }
}
