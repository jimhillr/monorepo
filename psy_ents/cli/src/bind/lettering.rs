//! The books' lettering: Fredoka for the verses and Young Serif for the
//! titles (Jim's pick, 2026-12-24), built into the CLI so a book never
//! depends on the fonts of the machine that sets it, measured rather than
//! guessed so a line always fits its panel.

use std::fmt::Write as _;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider as _};
use usvg::fontdb::Database;

use crate::scaffold::compose::{INK, rich};

const MEDIUM: &[u8] = include_bytes!("../../fonts/Fredoka-Medium.ttf");
const BOLD: &[u8] = include_bytes!("../../fonts/Fredoka-Bold.ttf");
const TITLE: &[u8] = include_bytes!("../../fonts/YoungSerif-Regular.ttf");
/// The painted bark in the cover titles, put together from Moss's, Fern's and
/// Twig's character sheets.
const BARK: &[u8] = include_bytes!("../../fonts/bark.jpg");
/// The name pages use for the bark picture, and its shape.
pub const BARK_NAME: &str = "bark";
const BARK_SHAPE: f64 = 1214.0 / 650.0;
/// The edge of the bark and of the plain title lettering, a dark bark brown.
pub const BARK_EDGE: &str = "#4A2C19";
/// The font files the books use.
pub const FONTS: [&[u8]; 3] = [MEDIUM, BOLD, TITLE];

/// The two weights the books use, ready to measure and to set.
pub struct Lettering {
    medium: FontRef<'static>,
    bold: FontRef<'static>,
    title: FontRef<'static>,
    fonts: Arc<Database>,
}

impl std::fmt::Debug for Lettering {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Lettering")
    }
}

/// How a line of text looks.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub size: f64,
    pub color: &'static str,
    pub bold: bool,
    /// Start at `x` instead of being centered on it.
    pub start: bool,
    /// Width of a paper-colored outline, for text on a picture; 0 for none.
    pub halo: f64,
}

impl Style {
    /// Plain centered text.
    #[must_use]
    pub const fn new(size: f64) -> Self {
        Self {
            size,
            color: INK,
            bold: false,
            start: false,
            halo: 0.0,
        }
    }

    /// Bold centered text in a color.
    #[must_use]
    pub const fn bold(size: f64, color: &'static str) -> Self {
        Self {
            color,
            bold: true,
            ..Self::new(size)
        }
    }

    #[must_use]
    pub const fn color(self, color: &'static str) -> Self {
        Self { color, ..self }
    }

    #[must_use]
    pub const fn from_start(self) -> Self {
        Self {
            start: true,
            ..self
        }
    }

    #[must_use]
    pub const fn halo(self, halo: f64) -> Self {
        Self { halo, ..self }
    }
}

/// A line of text as SVG. `*science*` and `~power~` marks are set as in the
/// verse.
#[must_use]
pub fn text(x: f64, y: f64, line: &str, style: Style) -> String {
    let line = rich(&apart(line));
    let place = format!(
        r#"<text x="{x:.2}" y="{y:.2}" font-family="Fredoka" font-weight="{}" font-size="{:.2}" text-anchor="{}""#,
        if style.bold { 700 } else { 500 },
        style.size,
        if style.start { "start" } else { "middle" },
    );
    let mut out = String::new();
    // The whole line's outline goes under the whole line's letters: outlined
    // one by one, each letter would cut into the one before it.
    if style.halo > 0.0 {
        let _ = write!(
            out,
            r##"{place} fill="#FFFDF4" stroke="#FFFDF4" stroke-width="{}" stroke-linejoin="round">{line}</text>"##,
            style.halo
        );
    }
    let _ = write!(out, r#"{place} fill="{}">{line}</text>"#, style.color);
    out
}

/// Keep "fi" and "fl" as two letters. Fredoka shapes each pair as one
/// cluster of two glyphs, and usvg then moves on by the first one only, so
/// the next letter would land on the "i" or "l".
fn apart(line: &str) -> String {
    line.replace("fi", "f\u{200c}i").replace("fl", "f\u{200c}l")
}

/// Plain title lettering, centered on `x`.
#[must_use]
pub fn heading(x: f64, y: f64, line: &str, size: f64) -> String {
    format!(
        r#"<text x="{x:.2}" y="{y:.2}" font-family="Young Serif" font-size="{size:.2}" fill="{BARK_EDGE}" text-anchor="middle">{line}</text>"#
    )
}

/// A cream glow around `lines` of title lettering: ever narrower outlines,
/// each a little stronger, so it stays drawn lines in the PDF.
fn glow(lines: &str, reach: f64) -> String {
    let mut out = String::new();
    for (share, opacity) in [(1.0, 0.12), (0.8, 0.2), (0.6, 0.35), (0.42, 0.7)] {
        let _ = write!(
            out,
            r##"<g fill="none" stroke="#FFFBEF" stroke-linejoin="round" stroke-width="{:.2}" opacity="{opacity}">{lines}</g>"##,
            reach * share,
        );
    }
    out
}

/// A cover title: lines of bark with a thin dark edge and a soft glow.
/// Needs [`BARK_NAME`] among the page's pictures.
#[must_use]
pub fn bark(x: f64, lines: &[(f64, &str)], size: f64) -> String {
    let words = lines.iter().fold(String::new(), |mut out, (y, line)| {
        let _ = write!(
            out,
            r#"<text x="{x:.2}" y="{y:.2}" font-family="Young Serif" font-size="{size:.2}" text-anchor="middle">{line}</text>"#
        );
        out
    });
    let top = lines.first().map_or(0.0, |(y, _)| y - size);
    let width = 2.0 * x;
    format!(
        r#"{}<g fill="{BARK_EDGE}" stroke="{BARK_EDGE}" stroke-width="2.8" stroke-linejoin="round">{words}</g><clipPath id="title">{words}</clipPath><g clip-path="url(#title)"><image href="{BARK_NAME}" x="0" y="{top:.2}" width="{width}" height="{:.2}"/></g>"#,
        glow(&words, 26.0),
        width / BARK_SHAPE,
    )
}

/// One tiny leaf on its twig, growing from a point toward `turn` degrees.
fn leaf((x, y): (f64, f64), turn: f64, scale: f64, light: bool) -> String {
    let (fill, shade) = if light {
        ("#93C467", "#5E9A42")
    } else {
        ("#7DB557", "#4E8A3A")
    };
    format!(
        r##"<g transform="translate({x:.2} {y:.2}) rotate({turn}) scale({scale:.3})"><path d="M-2 0 Q2 -1 5 0" stroke="#5B3A20" stroke-width="1.5" fill="none" stroke-linecap="round"/><path d="M4 0 C8 -7 16 -7.5 23 -1.5 C17 5.5 9 6 4 0Z" fill="{fill}" stroke="#4A3A1E" stroke-width="1.1" stroke-linejoin="round"/><path d="M4 0 C9 5.5 17 5.3 23 -1.5 C16 0 10 .8 4 0Z" fill="{shade}" opacity="0.55"/><path d="M5 0 Q13 -.8 19 -1.3" stroke="#3F6B2E" stroke-width="0.8" fill="none"/></g>"##
    )
}

/// The points of a letter's outline, at size 1 with y down.
#[derive(Default)]
struct Points(Vec<(f64, f64)>);

impl OutlinePen for Points {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.push((x.into(), -f64::from(y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.move_to(x, y);
    }
    fn quad_to(&mut self, _: f32, _: f32, x: f32, y: f32) {
        self.move_to(x, y);
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, x: f32, y: f32) {
        self.move_to(x, y);
    }
    fn close(&mut self) {}
}

/// A small line of plain title lettering with the same glow.
#[must_use]
pub fn byline(x: f64, y: f64, line: &str, size: f64) -> String {
    let words = heading(x, y, line, size);
    let outline = words.replace(&format!(r#" fill="{BARK_EDGE}""#), "");
    format!("{}{words}", glow(&outline, 13.0))
}

/// The bark picture's bytes.
#[must_use]
pub fn bark_picture() -> Vec<u8> {
    BARK.to_vec()
}

impl Lettering {
    /// Load the built-in fonts.
    ///
    /// # Errors
    ///
    /// Never in practice: the fonts are part of the program.
    pub fn new() -> Result<Self> {
        let mut fonts = Database::new();
        for font in FONTS {
            fonts.load_font_data(font.to_vec());
        }
        Ok(Self {
            medium: FontRef::new(MEDIUM).context("reading Fredoka Medium")?,
            bold: FontRef::new(BOLD).context("reading Fredoka Bold")?,
            title: FontRef::new(TITLE).context("reading Young Serif")?,
            fonts: Arc::new(fonts),
        })
    }

    /// The fonts for setting a page.
    #[must_use]
    pub fn fonts(&self) -> Arc<Database> {
        Arc::clone(&self.fonts)
    }

    /// How wide a line is at size 1. Marked words are bold.
    #[must_use]
    pub fn width(&self, line: &str, bold: bool) -> f64 {
        let mut marked = false;
        let mut width = 0.0;
        for c in line.chars() {
            if matches!(c, '*' | '~') {
                marked = !marked;
                continue;
            }
            let face = if bold || marked {
                &self.bold
            } else {
                &self.medium
            };
            width += face.charmap().map(c).map_or(0.0, |glyph| {
                face.glyph_metrics(Size::new(1.0), LocationRef::default())
                    .advance_width(glyph)
                    .map_or(0.0, f64::from)
            });
        }
        width
    }

    /// The largest title size up to `most` at which every line of a title is
    /// no wider than `room`.
    #[must_use]
    pub fn fit_title(&self, lines: &[&str], room: f64, most: f64) -> f64 {
        lines.iter().fold(most, |size, line| {
            let width = self.title_width(line);
            if width > 0.0 {
                size.min(room / width)
            } else {
                size
            }
        })
    }

    /// The point of the letter at `at` in a centered title line that lies
    /// farthest toward `(dx, dy)`.
    fn tip(
        &self,
        (x, y, line): (f64, f64, &str),
        size: f64,
        at: usize,
        (dx, dy): (f64, f64),
    ) -> Option<(f64, f64)> {
        let c = line.chars().nth(at)?;
        let before = line.char_indices().nth(at)?.0;
        let mut points = Points::default();
        self.title
            .outline_glyphs()
            .get(self.title.charmap().map(c)?)?
            .draw(
                DrawSettings::unhinted(Size::new(1.0), LocationRef::default()),
                &mut points,
            )
            .ok()?;
        let toward = |p: &(f64, f64)| p.0.mul_add(dx, p.1 * dy);
        let (px, py) = points
            .0
            .into_iter()
            .max_by(|a, b| toward(a).total_cmp(&toward(b)))?;
        let left = self
            .title_width(line)
            .mul_add(-0.5, self.title_width(&line[..before]));
        Some(((left + px).mul_add(size, x), py.mul_add(size, y)))
    }

    /// Four tiny leaves on a two-line cover title (Jim: "VERY subtle"): on
    /// the first letter, on the last, and a pair on the tail of the "y" in
    /// "Psy-Ents", which is the same on every book.
    #[must_use]
    pub fn leaves(&self, x: f64, [name, series]: [(f64, &str); 2], size: f64) -> String {
        let (name, series) = ((x, name.0, name.1), (x, series.0, series.1));
        let last = name.2.chars().count().saturating_sub(1);
        let tail = series.2.chars().position(|c| c == 'y').unwrap_or(0);
        let scale = size / 78.0;
        [
            (name, 0, (-1.0, -1.0), -128.0, 0.62, true),
            (name, last, (1.0, -1.0), -38.0, 0.72, false),
            (series, tail, (-1.0, 1.0), 168.0, 0.72, false),
            (series, tail, (-1.0, 1.0), 118.0, 0.55, true),
        ]
        .into_iter()
        .filter_map(|(line, at, toward, turn, share, light)| {
            let (px, py) = self.tip(line, size, at, toward)?;
            // The twig starts a little inside the letter.
            let inside = 2.0 * scale;
            Some(leaf(
                (toward.0.mul_add(-inside, px), toward.1.mul_add(-inside, py)),
                turn,
                share * scale,
                light,
            ))
        })
        .collect()
    }

    /// How wide a line of title lettering is at size 1.
    fn title_width(&self, line: &str) -> f64 {
        let glyphs = self
            .title
            .glyph_metrics(Size::new(1.0), LocationRef::default());
        let map = self.title.charmap();
        line.chars()
            .filter_map(|c| glyphs.advance_width(map.map(c)?))
            .map(f64::from)
            .sum()
    }

    /// The largest size up to `most` at which `line` is no wider than `room`.
    #[must_use]
    pub fn fit(&self, line: &str, bold: bool, room: f64, most: f64) -> f64 {
        let width = self.width(line, bold);
        if width > 0.0 {
            (room / width).min(most)
        } else {
            most
        }
    }

    /// Refuse text with a character the fonts can't draw, which would
    /// otherwise be missing from the printed page without a word.
    ///
    /// # Errors
    ///
    /// When a character has no glyph.
    pub fn check(&self, text: &str) -> Result<()> {
        for c in text.chars() {
            if self.medium.charmap().map(c).is_none() || self.bold.charmap().map(c).is_none() {
                bail!("Fredoka has no {c:?}, in {text:?}");
            }
        }
        Ok(())
    }

    /// The same for a title, set in Young Serif.
    ///
    /// # Errors
    ///
    /// When a character has no glyph.
    pub fn check_title(&self, title: &str) -> Result<()> {
        for c in title.chars() {
            if self.title.charmap().map(c).is_none() {
                bail!("Young Serif has no {c:?}, in {title:?}");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_fits_and_refuses_what_it_cannot_draw() -> Result<()> {
        let l = Lettering::new()?;
        assert!(l.width("mm", false) > l.width("ii", false));
        assert!((l.width("*a*", false) - l.width("a", true)).abs() < 1e-9);
        let line = "It pulls all things straight to the ground.”";
        let size = l.fit(line, false, 300.0, 25.0);
        assert!(size < 25.0 && (l.width(line, false) * size - 300.0).abs() < 1e-6);
        assert!((l.fit("hi", false, 300.0, 25.0) - 25.0).abs() < f64::EPSILON);
        l.check("“You see,” Kate’s · 10 niños")?;
        assert!(l.check("漢").is_err());
        Ok(())
    }

    #[test]
    fn a_cover_title_fits_and_grows_four_leaves() -> Result<()> {
        let l = Lettering::new()?;
        let lines = ["Treehouse-Building", "Psy-Ents"];
        let size = l.fit_title(&lines, 600.0, 87.0);
        assert!(size < 87.0 && (l.title_width(lines[0]) * size - 600.0).abs() < 1e-6);
        let leaves = l.leaves(337.5, [(100.0, lines[0]), (180.0, lines[1])], size);
        assert_eq!(leaves.matches("<g ").count(), 4);
        l.check_title("Storm-Chasing Psy-Ents")?;
        assert!(l.check_title("漢").is_err());
        Ok(())
    }

    #[test]
    fn letters_after_fi_and_fl_do_not_overlap() -> Result<()> {
        let l = Lettering::new()?;
        let wide = |word: &str| -> Result<f64> {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9">{}</svg>"#,
                text(0.0, 5.0, word, Style::new(100.0).from_start())
            );
            let options = usvg::Options {
                fontdb: l.fonts(),
                ..usvg::Options::default()
            };
            let tree = usvg::Tree::from_str(&svg, &options)?;
            Ok(f64::from(tree.root().bounding_box().width()))
        };
        for word in ["flew", "fingers", "fluffy", "puffing", "left"] {
            let (set, measured) = (wide(word)?, 100.0 * l.width(word, false));
            assert!((set - measured).abs() < 12.0, "{word}: {set} {measured}");
        }
        Ok(())
    }
}
