//! The books' lettering: Fredoka, built into the CLI so a book never
//! depends on the fonts of the machine that sets it, measured rather than
//! guessed so a line always fits its panel.

use std::fmt::Write as _;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider as _};
use usvg::fontdb::Database;

use crate::scaffold::compose::{INK, rich};

const MEDIUM: &[u8] = include_bytes!("../../fonts/Fredoka-Medium.ttf");
const BOLD: &[u8] = include_bytes!("../../fonts/Fredoka-Bold.ttf");
/// The font files the books use.
pub const FONTS: [&[u8]; 2] = [MEDIUM, BOLD];

/// The two weights the books use, ready to measure and to set.
pub struct Lettering {
    medium: FontRef<'static>,
    bold: FontRef<'static>,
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
    let mut out = format!(
        r#"<text x="{x:.2}" y="{y:.2}" font-family="Fredoka" font-weight="{}" font-size="{:.2}" fill="{}" text-anchor="{}""#,
        if style.bold { 700 } else { 500 },
        style.size,
        style.color,
        if style.start { "start" } else { "middle" },
    );
    if style.halo > 0.0 {
        let _ = write!(
            out,
            r##" stroke="#FFFDF4" stroke-width="{}" stroke-linejoin="round" paint-order="stroke""##,
            style.halo
        );
    }
    let _ = write!(out, ">{}</text>", rich(&apart(line)));
    out
}

/// Keep "fi" and "fl" as two letters. Fredoka shapes each pair as one
/// cluster of two glyphs, and usvg then moves on by the first one only, so
/// the next letter would land on the "i" or "l".
fn apart(line: &str) -> String {
    line.replace("fi", "f\u{200c}i").replace("fl", "f\u{200c}l")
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
