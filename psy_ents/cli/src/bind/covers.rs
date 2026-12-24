//! The words on the two covers, over their pictures: the title, the author
//! and the book's number in front; the science words and what the colors
//! mean at the back.

use std::fmt::Write as _;

use super::PAGE;
use super::lettering::{Lettering, Style, text};
use super::verse::magnifier;
use crate::scaffold::book::{Book, Rect};
use crate::scaffold::compose::{PAPER, POWER, SCIENCE};

/// The warm color of a book's own name.
pub const TITLE: &str = "#FF6B4A";
/// Quiet text.
pub const SOFT: &str = "#7A6A5E";
/// The author on every cover.
pub const AUTHOR: &str = "Jim Hill";
const SERIES: &str = "The Psy-Ents";
/// Where the front cover's title goes: kept calm by the model. The author
/// line under it has an outline and needs no calm.
pub const FRONT_WORDS: Rect = Rect {
    x: 40.0,
    y: 40.0,
    w: 595.0,
    h: 160.0,
};
/// The back cover's panel.
pub const BACK_WORDS: Rect = Rect {
    x: 50.0,
    y: 56.0,
    w: 575.0,
    h: 338.0,
};
const MIDDLE: f64 = PAGE / 2.0;

/// The one line that says what the colors mean.
#[must_use]
pub fn color_key(y: f64, size: f64) -> String {
    text(
        MIDDLE,
        y,
        "*Orange words* are real science. ~Purple words~ are just for fun.",
        Style::new(size).color(SOFT),
    )
}

/// The front cover's words on a page.
#[must_use]
pub fn front(book: &Book, count: usize, letters: &Lettering) -> String {
    let name = book
        .title
        .strip_prefix(SERIES)
        .map_or(book.title.as_str(), str::trim);
    let size = letters.fit(name, true, 580.0, 64.0);
    let mut out = text(MIDDLE, 112.0, SERIES, Style::bold(78.0, POWER).halo(12.0));
    out.push_str(&text(
        MIDDLE,
        126.0 + size,
        name,
        Style::bold(size, TITLE).halo(12.0),
    ));
    out.push_str(&text(
        MIDDLE,
        168.0 + size,
        &format!("by {AUTHOR}"),
        Style::bold(25.0, crate::scaffold::compose::INK).halo(7.0),
    ));
    let _ = write!(
        out,
        r#"<circle cx="596" cy="604" r="38" fill="{SCIENCE}"/>"#
    );
    out.push_str(&text(
        596.0,
        600.0,
        &book.n.to_string(),
        Style::bold(34.0, "#fff"),
    ));
    out.push_str(&text(
        596.0,
        620.0,
        &format!("of {count}"),
        Style::bold(13.0, "#fff"),
    ));
    out
}

/// The back cover's words on a page.
#[must_use]
pub fn back(book: &Book) -> String {
    let words = book.science_words();
    let Rect { x, y, w, h } = BACK_WORDS;
    let mut out = format!(
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="24" fill="{PAPER}" opacity="0.95"/>"#
    );
    out.push_str(&text(
        MIDDLE,
        100.0,
        "A Psy-Ents science adventure",
        Style::bold(27.0, TITLE),
    ));
    out.push_str(&text(
        MIDDLE,
        136.0,
        if words.len() == 10 {
            "Ten real science words to spot, say and wonder about:"
        } else {
            "Real science words to spot, say and wonder about:"
        },
        Style::new(19.0),
    ));
    let rows = words.len().div_ceil(2).max(5);
    #[expect(clippy::cast_precision_loss, reason = "a book has ten words")]
    let step = 155.0 / rows as f64;
    for (i, word) in words.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a book has ten words")]
        let (column, row) = ((i % 2) as f64, (i / 2) as f64);
        let (x, y) = (column.mul_add(270.0, 96.0), row.mul_add(step, 172.0));
        out.push_str(&magnifier(x, y, 0.8));
        out.push_str(&text(
            x + 18.0,
            y + 7.0,
            word,
            Style::bold(20.5, SCIENCE).from_start(),
        ));
    }
    out.push_str(&color_key(346.0, 17.0));
    out.push_str(&text(
        MIDDLE,
        376.0,
        "Look closely. Small things hide on every page.",
        Style::bold(19.0, POWER),
    ));
    out
}
