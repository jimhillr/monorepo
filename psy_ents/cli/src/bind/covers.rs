//! The words on the two covers, over their pictures: the title, the author
//! and the book's number in front; the science words and what the colors
//! mean at the back.

use super::PAGE;
use super::lettering::{Lettering, Style, bark, byline, heading, text};
use super::verse::magnifier;
use crate::scaffold::book::{Book, Rect};
use crate::scaffold::compose::{PAPER, POWER, SCIENCE};

/// Quiet text.
pub const SOFT: &str = "#7A6A5E";
/// The author on every cover.
pub const AUTHOR: &str = "Jim Hill";
/// The series name, the last words of every title.
pub const SERIES: &str = "Psy-Ents";
/// Where the front cover's title goes: kept calm by the model. The author
/// line is in it too.
pub const FRONT_WORDS: Rect = Rect {
    x: 40.0,
    y: 40.0,
    w: 595.0,
    h: 215.0,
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

/// The front cover's words on a page: what the book is about, then the
/// series name, in one bark for every book, then the author and the number.
/// All in one plain block, so no badge can land on a character.
#[must_use]
pub fn front(book: &Book, count: usize, letters: &Lettering) -> String {
    let name = book.activity();
    let size = letters.fit_title(&[name, SERIES], 600.0, 87.0);
    let (first, second) = (size.mul_add(1.0, 28.0), size.mul_add(2.0, 28.0));
    let mut out = bark(MIDDLE, &[(first, name), (second, SERIES)], size);
    out.push_str(&letters.leaves(MIDDLE, [(first, name), (second, SERIES)], size));
    out.push_str(&byline(
        MIDDLE,
        second + 48.0,
        &format!("by {AUTHOR}  ·  Book {} of {count}", book.n),
        22.0,
    ));
    out
}

/// The back cover's words on a page.
#[must_use]
pub fn back(book: &Book, letters: &Lettering) -> String {
    let words = book.science_words();
    let Rect { x, y, w, h } = BACK_WORDS;
    let mut out = format!(
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="24" fill="{PAPER}" opacity="0.95"/>"#
    );
    out.push_str(&heading(
        MIDDLE,
        100.0,
        "A Psy-Ents science adventure",
        27.0,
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
    // One clue in words. The hidden thing itself never shows on a cover
    // (Jim, 2026-12-24).
    let hint = if book.hint.is_empty() {
        "Look closely. Small things hide on every page."
    } else {
        book.hint.as_str()
    };
    out.push_str(&text(
        MIDDLE,
        376.0,
        hint,
        Style::bold(letters.fit(hint, true, w - 36.0, 19.0), POWER),
    ));
    out
}
