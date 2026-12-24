//! The verse on a spread: its paper panel, the lines, and the science word
//! in a badge under them. It sits where the manuscript's "words:" note puts
//! it, the same calm area the scaffold kept quiet.

use std::fmt::Write as _;

use super::lettering::{Lettering, Style, text};
use super::{FOLD, PAGE, SPREAD_W, Side};
use crate::scaffold::book::{Rect, Spread, calm_rect};
use crate::scaffold::compose::{PAPER, SCIENCE};

/// One line's height.
const LEADING: f64 = 33.0;
/// The room the science word's badge takes under the panel.
const BADGE: f64 = 26.0;
/// The largest a verse is set.
const MOST: f64 = 25.0;
const WORD: f64 = 21.0;

/// A magnifying glass, the mark of a science word.
#[must_use]
pub fn magnifier(x: f64, y: f64, scale: f64) -> String {
    format!(
        r##"<g transform="translate({x:.2} {y:.2}) scale({scale})"><circle r="8" fill="#fff" stroke="{SCIENCE}" stroke-width="3.5"/><line x1="6" y1="6" x2="13" y2="13" stroke="{SCIENCE}" stroke-width="4.5" stroke-linecap="round"/></g>"##
    )
}

/// A verse laid out on its spread.
#[derive(Clone, Debug)]
pub struct Verse {
    panel: Rect,
    size: f64,
    /// Each line, the middle of it, its baseline and its width.
    lines: Vec<(String, f64, f64, f64)>,
    /// The science word, the middle of its badge and the badge's width.
    badge: Option<(String, f64, f64)>,
}

/// Lay out a spread's verse.
#[must_use]
pub fn lay_out(spread: &Spread, letters: &Lettering) -> Verse {
    let calm = calm_rect(spread);
    let badge_room = if spread.word.is_empty() { 0.0 } else { BADGE };
    let panel = Rect {
        h: calm.h - badge_room,
        ..calm
    };
    let count = spread.lines.len();
    let columns = if panel.w > PAGE { 2 } else { 1 };
    let rows = count.div_ceil(columns).max(1);
    let column_w = panel.w / f64::from(u8::try_from(columns).unwrap_or(1));
    let size = spread
        .lines
        .iter()
        .map(|l| letters.fit(l, false, column_w - 40.0, MOST))
        .fold(MOST, f64::min);
    let mut middle = panel.w.mul_add(0.5, panel.x);
    let mut lines = Vec::new();
    for (i, line) in spread.lines.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a verse has a few lines")]
        let (column, row) = ((i / rows) as f64, (i % rows) as f64);
        let x = column_w.mul_add(column + 0.5, panel.x);
        // Across both pages the badge goes under its own column, so it is
        // never cut by the fold.
        if columns == 2 && (i == 0 || line.contains('*')) {
            middle = x;
        }
        lines.push((
            line.clone(),
            x,
            LEADING.mul_add(row, size.mul_add(0.82, panel.y + 20.0)),
            letters.width(line, false) * size,
        ));
    }
    let badge = (!spread.word.is_empty()).then(|| {
        let w = letters.width(&spread.word, true).mul_add(WORD, 58.0);
        (spread.word.clone(), middle, w)
    });
    Verse {
        panel,
        size,
        lines,
        badge,
    }
}

impl Verse {
    /// The verse as SVG on the spread. With a `side`, only the text that
    /// reaches that page, so a printed page holds no hidden words.
    #[must_use]
    pub fn svg(&self, side: Option<Side>) -> String {
        let (from, to) = side.map_or((0.0, SPREAD_W), |s| (s.x(), s.x() + PAGE));
        let on = |x: f64, w: f64| x + w / 2.0 > from && x - w / 2.0 < to;
        let p = self.panel;
        // The paper covers the whole calm area, badge and all: the painted
        // page has a pale box there that would show under a shorter panel.
        let paper_h = p.h + self.badge.as_ref().map_or(0.0, |_| BADGE);
        let mut out = String::new();
        if !self.lines.is_empty() {
            let _ = write!(
                out,
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="24" fill="{PAPER}" opacity="0.93"/>"#,
                p.x, p.y, p.w, paper_h
            );
        }
        for (line, x, y, w) in &self.lines {
            if on(*x, *w) {
                out.push_str(&text(*x, *y, line, Style::new(self.size)));
            }
        }
        if let Some((word, x, w)) = self.badge.as_ref().filter(|(_, x, w)| on(*x, *w)) {
            let (left, bottom) = (x - w / 2.0, p.y + p.h);
            let _ = write!(
                out,
                r##"<rect x="{left:.2}" y="{:.2}" width="{w:.2}" height="34" rx="17" fill="#fff" stroke="{SCIENCE}" stroke-width="3"/>"##,
                bottom - 14.0
            );
            out.push_str(&magnifier(left + 22.0, bottom + 1.0, 1.0));
            out.push_str(&text(
                x + 12.0,
                bottom + 10.0,
                word,
                Style::bold(WORD, SCIENCE),
            ));
        }
        out
    }

    /// Whether the fold cuts through a line or the badge.
    #[must_use]
    pub fn crosses_fold(&self) -> bool {
        let cut = |x: f64, w: f64| (x - FOLD).abs() < w / 2.0;
        self.lines.iter().any(|(_, x, _, w)| cut(*x, *w))
            || self.badge.as_ref().is_some_and(|(_, x, w)| cut(*x, *w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Result;

    fn spread(place: &str) -> Spread {
        Spread {
            word: "friction".into(),
            lines: vec![
                "Twig ~heard Kate think~, “This rock is rough.".into(),
                "My shoes and fingers grip enough.”".into(),
                "Rough things that rub will hold on tight.".into(),
                "That rub is *friction*. Kate’s all right!".into(),
            ],
            place: place.into(),
            pic: String::new(),
        }
    }

    #[test]
    fn a_verse_across_both_pages_keeps_each_word_on_its_page() -> Result<()> {
        let v = lay_out(&spread("bottom, across both pages"), &Lettering::new()?);
        assert!(!v.crosses_fold());
        let (left, right) = (v.svg(Some(Side::Left)), v.svg(Some(Side::Right)));
        assert!(left.contains("heard Kate think") && !left.contains("friction"));
        assert!(!right.contains("heard Kate think"));
        // Once in the verse, once in the badge.
        assert_eq!(right.matches("friction").count(), 2);
        assert_eq!(v.svg(None).matches("<text").count(), 5);
        Ok(())
    }

    #[test]
    fn a_verse_on_one_page_fits_its_panel() -> Result<()> {
        let mut s = spread("top right");
        s.lines[0] =
            "A much longer line than any verse in the books should ever have, really".into();
        let letters = Lettering::new()?;
        let v = lay_out(&s, &letters);
        assert!(v.lines.iter().all(|(_, _, _, w)| *w <= v.panel.w - 39.0));
        assert!(!v.svg(Some(Side::Left)).contains("<text"));
        assert!(lay_out(&spread("in the loop"), &letters).crosses_fold());
        Ok(())
    }
}
