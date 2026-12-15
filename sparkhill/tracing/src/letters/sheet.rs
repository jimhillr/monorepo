//! The contact sheets: every letter file of a set on its guide lines, in
//! one picture, for the domain experts to review (`docs/letters.svg` for
//! the traced set, `docs/letters-rigid.svg` for the rigid one,
//! `docs/letters-aligned.svg` for the traced set aligned), titled with
//! the set's lettering version. Each stroke shows a green dot where it
//! starts, its number in writing order, and an arrow where it ends.
//!
//! The sheets in `docs/` are generated, never edited by hand: a test
//! fails when one is out of date.
//! Rewrite them with `UPDATE_LETTER_SHEET=1 cargo test letter_sheet` in
//! `tracing`.

#[cfg(test)]
use super::LetterSet;
use super::svg::number;
use super::{Letter, Letters, file_stem, letter};
use std::fmt::Write as _;

const COLUMNS: u8 = 13;
/// Width and height of one letter's cell, in line units.
const CELL: (f64, f64) = (120.0, 210.0);
/// Where a cell's letter starts, from the cell's top left.
const ORIGIN: (f64, f64) = (12.0, 20.0);
/// Height of the band at the top that names the lettering version.
const HEADER: f64 = 28.0;

/// The contact sheet of `set` as SVG text: what the docs hold, and what
/// Blue Eel's experts' pages (`../blue_eel/src/experts`) show the experts.
#[must_use]
pub fn render(set: impl Into<Letters>) -> String {
    let set: Letters = set.into();
    let all: Vec<char> = ('a'..='z').chain('A'..='Z').collect();
    let rows = all.len().div_ceil(usize::from(COLUMNS));
    let (width, height) = (
        CELL.0 * f64::from(COLUMNS),
        HEADER + CELL.1 * f64::from(u8::try_from(rows).unwrap_or(u8::MAX)),
    );
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" \
         font-family=\"sans-serif\" font-size=\"11\">\n\
         <title>Blue Eel letters, lettering version {version}: every letter file on its guide lines</title>\n\
         <defs><marker id=\"end\" viewBox=\"0 0 10 10\" refX=\"5\" refY=\"5\" \
         markerWidth=\"4\" markerHeight=\"4\" orient=\"auto-start-reverse\">\
         <path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"#b42318\"/></marker></defs>\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"white\"/>\n\
         <text x=\"12\" y=\"19\" font-size=\"14\" font-weight=\"bold\" fill=\"#072A40\">\
         Lettering version {version}</text>\n",
        w = number(width),
        h = number(height),
        version = set.version(),
    );
    for row in 0..rows {
        guide_lines(&mut out, row_top(row), width);
    }
    for (i, &c) in all.iter().enumerate() {
        let (col, row) = (i % usize::from(COLUMNS), i / usize::from(COLUMNS));
        let x = cell_left(col) + ORIGIN.0;
        let y = row_top(row) + ORIGIN.1;
        let _ = writeln!(
            out,
            "<g transform=\"translate({} {})\">",
            number(x),
            number(y)
        );
        if let Some(l) = letter(set, c) {
            draw(&mut out, l);
        }
        let _ = writeln!(
            out,
            "<text x=\"0\" y=\"178\" fill=\"#444\">{c} ({})</text>\n</g>",
            file_stem(c)
        );
    }
    out.push_str("</svg>\n");
    out
}

fn row_top(row: usize) -> f64 {
    HEADER + CELL.1 * f64::from(u8::try_from(row).unwrap_or(u8::MAX))
}

fn cell_left(col: usize) -> f64 {
    CELL.0 * f64::from(u8::try_from(col).unwrap_or(u8::MAX))
}

/// The cap, mean, base and beard lines across a row.
fn guide_lines(out: &mut String, top: f64, width: f64) {
    for (y, dash) in [
        (0.0, ""),
        (50.0, " stroke-dasharray=\"4 4\""),
        (100.0, ""),
        (150.0, " stroke-dasharray=\"2 6\""),
    ] {
        let at = number(top + ORIGIN.1 + y);
        let _ = writeln!(
            out,
            "<line x1=\"0\" y1=\"{at}\" x2=\"{}\" y2=\"{at}\" stroke=\"#9db4d0\"{dash}/>",
            number(width)
        );
    }
}

/// One letter's strokes, start dots, numbers and end arrows.
fn draw(out: &mut String, letter: &Letter) {
    let mut starts: Vec<(f64, f64)> = Vec::new();
    for (n, segments) in letter.strokes.iter().enumerate() {
        let Some(start) = segments.first().map(|s| s[0]) else {
            continue;
        };
        // Strokes that start together get their numbers side by side.
        let shift = 9.0
            * starts
                .iter()
                .filter(|s| (s.0 - start.0).hypot(s.1 - start.1) < 8.0)
                .map(|_| 1.0)
                .sum::<f64>();
        starts.push(start);
        let mut d = format!("M {} {}", number(start.0), number(start.1));
        for seg in segments {
            let _ = write!(d, " C");
            for p in &seg[1..] {
                let _ = write!(d, " {} {}", number(p.0), number(p.1));
            }
        }
        let _ = writeln!(
            out,
            "<path d=\"{d}\" fill=\"none\" stroke=\"#1d2939\" stroke-width=\"3\" \
             stroke-linecap=\"round\" stroke-linejoin=\"round\" marker-end=\"url(#end)\"/>\n\
             <circle cx=\"{x}\" cy=\"{y}\" r=\"4\" fill=\"#12b76a\"/>\n\
             <text x=\"{tx}\" y=\"{ty}\" fill=\"#067647\" font-weight=\"bold\">{num}</text>",
            x = number(start.0),
            y = number(start.1),
            tx = number(start.0 + 5.0 + shift),
            ty = number(start.1 - 5.0),
            num = n + 1,
        );
    }
}

#[cfg(test)]
#[test]
fn letter_sheets_are_current() {
    for (set, name) in [
        (Letters::of(LetterSet::Traced), "letters.svg"),
        (LetterSet::Rigid.into(), "letters-rigid.svg"),
        (LetterSet::Ideal.into(), "letters-ideal.svg"),
        (Letters::aligned(LetterSet::Traced), "letters-aligned.svg"),
    ] {
        let file = format!("{}/../docs/{name}", env!("CARGO_MANIFEST_DIR"));
        let fresh = render(set);
        if std::env::var_os("UPDATE_LETTER_SHEET").is_some()
            && let Err(e) = std::fs::write(&file, &fresh)
        {
            panic!("can't write {file}: {e}");
        }
        let committed = std::fs::read_to_string(&file).unwrap_or_default();
        assert!(
            committed == fresh,
            "docs/{name} is out of date: run UPDATE_LETTER_SHEET=1 cargo test letter_sheet"
        );
    }
}
