//! Put a split spread back together as one layered SVG on the paint canvas:
//! Flow's own wide shape, the page in the middle, what is left over filled
//! from the scene so the model has something to continue (decision 0002
//! point 4). A spread gets a thin strip above and below, its edge pulled
//! out; a cover a wide one on each side, a mirror.
//! Each layer is a named Inkscape layer, so a person can open the file and
//! switch layers on and off.

use std::fmt::Write as _;

use super::book::{KIT_PAGE, KIT_SPREAD, Rect, Spread, calm_rect};
use super::layer::Layer;
use super::split::{Split, escape};

/// The paint canvas's shape, width to height (decision 0002 point 4). It is
/// the shape Flow answers in: a 21:9 canvas came back squeezed into 16:9, so
/// everyone on the page came out a third too wide.
pub const PAINT_ASPECT: (u32, u32) = (16, 9);
/// How much of the scene's edge is pulled out to fill the strips above and
/// below, in source units.
const EDGE: f64 = 4.0;
/// The verse panel's paper color in the version 3 books.
pub(crate) const PAPER: &str = "#FFF8E7";
pub(crate) const SCIENCE: &str = "#E4572E";
pub(crate) const POWER: &str = "#7A3FE0";
pub(crate) const INK: &str = "#3A2A22";

/// Which parts to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    /// Every layer and the mirrored sides: the file that is kept.
    All,
    /// What the model is sent: the painted layers and the mirrored sides.
    Paint,
    /// One layer alone, for its mask. The scene's mask includes the sides.
    Only(Layer),
    /// The source's own layers on the spread alone, no sides and nothing
    /// added from the manuscript: to compare with the kit's picture.
    Source,
}

/// The words that go over a picture, and so where it stays calm.
#[derive(Clone, Debug)]
pub enum Text<'a> {
    /// A spread's page of the manuscript.
    Verse(&'a Spread),
    /// A cover's words as markup, and the area they cover, in page units.
    Cover { calm: Rect, words: String },
}

/// A picture ready to compose: the split SVG and its words.
#[derive(Clone, Debug)]
pub struct Parts<'a> {
    pub split: &'a Split,
    pub text: Text<'a>,
}

impl Parts<'_> {
    /// The padding on each side, and above and below, that turns the page
    /// into the paint shape. One of the two is zero.
    #[must_use]
    pub fn pad(&self) -> (f64, f64) {
        let v = self.split.view;
        let aspect = f64::from(PAINT_ASPECT.0) / f64::from(PAINT_ASPECT.1);
        (
            (v.h.mul_add(aspect, -v.w) / 2.0).max(0.0),
            ((v.w / aspect - v.h) / 2.0).max(0.0),
        )
    }

    fn pad_in(&self, view: &View) -> (f64, f64) {
        if *view == View::Source {
            (0.0, 0.0)
        } else {
            self.pad()
        }
    }

    /// The scene carried on into the padding: mirrored at the sides, its
    /// edge pulled out above and below.
    fn sides(&self, shift: &str) -> String {
        let v = self.split.view;
        let (across, down) = self.pad();
        let (w, h) = self.canvas(&View::All);
        let strips = if across > 0.0 {
            [
                (
                    [0.0, 0.0, across, h],
                    (2.0 * across, 0.0),
                    "-1 1".to_owned(),
                ),
                (
                    [across + v.w, 0.0, across, h],
                    (2.0 * (across + v.w), 0.0),
                    "-1 1".to_owned(),
                ),
            ]
        } else {
            // Trunks run on up and the ground runs on down: a mirror would
            // show what lies near the edge a second time.
            let pull = down / EDGE;
            [
                (
                    [0.0, 0.0, w, down],
                    (0.0, -down * pull),
                    format!("1 {pull}"),
                ),
                (
                    [0.0, down + v.h, w, down],
                    (0.0, (down + v.h).mul_add(-pull, h)),
                    format!("1 {pull}"),
                ),
            ]
        };
        let mut out =
            r#"<g id="layer-sides" inkscape:groupmode="layer" inkscape:label="sides">"#.to_owned();
        for (i, ([x, y, w, h], (to_x, to_y), flip)) in strips.into_iter().enumerate() {
            let _ = write!(
                out,
                r##"<clipPath id="psy-side-{i}"><rect x="{x}" y="{y}" width="{w}" height="{h}"/></clipPath><g clip-path="url(#psy-side-{i})"><use xlink:href="#psy-scene-art" transform="translate({to_x} {to_y}) scale({flip}) {shift}"/></g>"##
            );
        }
        out.push_str("</g>");
        out
    }

    /// The canvas size in source units for a view.
    #[must_use]
    pub fn canvas(&self, view: &View) -> (f64, f64) {
        let v = self.split.view;
        let (across, down) = self.pad_in(view);
        (2.0f64.mul_add(across, v.w), 2.0f64.mul_add(down, v.h))
    }

    /// Every layer the composed file has, bottom first: the source's, plus
    /// `calm` and `words` from the manuscript.
    #[must_use]
    pub fn layers(&self) -> Vec<Layer> {
        let mut all: Vec<Layer> = self.split.layers.iter().map(|(l, _)| l.clone()).collect();
        for extra in [Layer::Calm, Layer::Words] {
            if !all.contains(&extra) {
                all.push(extra);
            }
        }
        all.sort_by(Layer::stack_order);
        all
    }

    /// The calm area in source units.
    #[must_use]
    pub fn calm(&self) -> Rect {
        let v = self.split.view;
        let r = match &self.text {
            Text::Verse(spread) => calm_rect(spread),
            Text::Cover { calm, .. } => *calm,
        };
        let (sx, sy) = self.scale();
        Rect {
            x: r.x.mul_add(sx, v.x),
            y: r.y.mul_add(sy, v.y),
            w: r.w * sx,
            h: r.h * sy,
        }
    }

    /// Source units per kit unit, across and down.
    fn scale(&self) -> (f64, f64) {
        let v = self.split.view;
        let (w, h) = match self.text {
            Text::Verse(_) => KIT_SPREAD,
            Text::Cover { .. } => (KIT_PAGE, KIT_PAGE),
        };
        (v.w / w, v.h / h)
    }

    /// The layered SVG for a view.
    #[must_use]
    pub fn svg(&self, view: &View) -> String {
        let v = self.split.view;
        let (across, down) = self.pad_in(view);
        let (w, h) = self.canvas(view);
        let mut out = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" viewBox="0 0 {w} {h}" width="{w}" height="{h}">"#
        );
        let _ = write!(out, "<defs>{}</defs>", self.split.defs);
        let shift = format!("translate({} {})", across - v.x, down - v.y);
        let scene_shown = match view {
            View::All | View::Paint => true,
            View::Only(l) => *l == Layer::Scene,
            View::Source => false,
        };
        // The scene is drawn once in <defs> so the sides can mirror it.
        if across + down > 0.0 && scene_shown {
            let _ = write!(
                out,
                r#"<defs><g id="psy-scene-art">{}</g></defs>"#,
                self.split.layer(&Layer::Scene).unwrap_or_default()
            );
            out.push_str(&self.sides(&shift));
        }
        for layer in self.layers() {
            let shown = match view {
                View::All | View::Source => true,
                View::Paint => layer.painted(),
                View::Only(l) => *l == layer,
            };
            if !shown {
                continue;
            }
            let mut body = self.split.layer(&layer).unwrap_or_default().to_owned();
            if *view != View::Source {
                match layer {
                    Layer::Calm => body.insert_str(0, &self.calm_markup()),
                    Layer::Words => body.push_str(&self.words_markup()),
                    _ => {}
                }
            }
            let _ = write!(
                out,
                r#"<g id="layer-{name}" inkscape:groupmode="layer" inkscape:label="{label}" transform="{shift}">{body}</g>"#,
                name = layer.name(),
                label = escape(&layer.to_string(), true),
            );
        }
        if *view == View::All {
            let calm = self.calm();
            let _ = write!(
                out,
                r#"<g id="layer-guides" inkscape:groupmode="layer" inkscape:label="guides" style="display:none" transform="{shift}" fill="none" stroke-width="2"><rect x="{}" y="{}" width="{}" height="{}" stroke="{POWER}"/><line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{INK}"/></g>"#,
                calm.x,
                calm.y,
                calm.w,
                calm.h,
                v.w.mul_add(0.5, v.x),
                v.y,
                v.w.mul_add(0.5, v.x),
                v.y + v.h,
            );
        }
        out.push_str("</svg>");
        out
    }

    /// The calm area as a faint paper wash: enough for the model to keep
    /// that part quiet, too faint to read as a sign to paint.
    /// A cover has none to see: its title stands on the sky, and the wash
    /// came back as a pale box behind it (Jim, 2026-12-24).
    fn calm_markup(&self) -> String {
        let r = self.calm();
        let wash = match self.text {
            Text::Verse(_) => 0.35,
            Text::Cover { .. } => 0.0,
        };
        format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="24" fill="{PAPER}" opacity="{wash}"/>"#,
            r.x, r.y, r.w, r.h
        )
    }

    /// The words as vector text, as the book sets them.
    fn words_markup(&self) -> String {
        match &self.text {
            Text::Verse(spread) => self.verse_markup(spread),
            Text::Cover { words, .. } => {
                let (v, (sx, sy)) = (self.split.view, self.scale());
                format!(
                    r#"<g transform="translate({} {}) scale({sx} {sy})">{words}</g>"#,
                    v.x, v.y
                )
            }
        }
    }

    /// The verse inside the calm area, science words in orange and powers
    /// in purple, as the version 3 books set them.
    fn verse_markup(&self, spread: &Spread) -> String {
        let r = self.calm();
        let lines = &spread.lines;
        if lines.is_empty() {
            return String::new();
        }
        let wide = r.w > self.split.view.w * 0.6;
        let rows = if wide {
            lines.len().div_ceil(2)
        } else {
            lines.len()
        };
        let col_w = if wide { r.w / 2.0 } else { r.w };
        let longest = lines
            .iter()
            .map(|l| bare(l).chars().count())
            .max()
            .unwrap_or(1);
        #[expect(clippy::cast_precision_loss, reason = "a verse line is short")]
        let size = ((col_w - 40.0) / (longest.max(1) as f64 * 0.5)).min(25.0);
        let mut out = format!(
            r#"<g font-family="Fredoka, sans-serif" font-weight="500" font-size="{size:.1}" fill="{INK}" text-anchor="middle">"#
        );
        for (i, line) in lines.iter().enumerate() {
            let (col, row) = if wide { (i / rows, i % rows) } else { (0, i) };
            #[expect(clippy::cast_precision_loss, reason = "a verse has a few lines")]
            let (x, y) = (
                r.x + col_w / 2.0 + col as f64 * col_w,
                r.y + 20.0 + size * 0.82 + row as f64 * 33.0,
            );
            let _ = write!(out, r#"<text x="{x:.1}" y="{y:.1}">{}</text>"#, rich(line));
        }
        if !spread.word.is_empty() {
            let _ = write!(
                out,
                r#"<text x="{:.1}" y="{:.1}" font-weight="700" font-size="21" fill="{SCIENCE}">{}</text>"#,
                r.x + r.w / 2.0,
                r.y + r.h - 6.0,
                escape(&spread.word, false)
            );
        }
        out.push_str("</g>");
        out
    }
}

/// A verse line without its marks.
fn bare(line: &str) -> String {
    line.replace(['*', '~'], "")
}

/// A verse line as SVG text: `*science*` bold orange, `~power~` bold purple.
pub(crate) fn rich(line: &str) -> String {
    let mut out = String::new();
    let mut open: Option<char> = None;
    for part in line.split_inclusive(['*', '~']) {
        let (text, mark) = match part.chars().last() {
            Some(c @ ('*' | '~')) => (&part[..part.len() - 1], Some(c)),
            _ => (part, None),
        };
        out.push_str(&escape(text, false));
        match (mark, open) {
            (Some(m), Some(o)) if m == o => {
                out.push_str("</tspan>");
                open = None;
            }
            (Some(m), None) => {
                let color = if m == '*' { SCIENCE } else { POWER };
                let _ = write!(out, r#"<tspan font-weight="700" fill="{color}">"#);
                open = Some(m);
            }
            (Some(m), Some(_)) => out.push(m),
            (None, _) => {}
        }
    }
    if open.is_some() {
        out.push_str("</tspan>");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scaffold::split::split;
    use anyhow::Result;

    const KIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1325 675"><rect width="1325" height="675" fill="green"/><g data-layer="figure:pip"><circle cx="600" cy="400" r="30"/></g><g data-layer="eggs"><circle cx="100" cy="600" r="5"/></g></svg>"#;

    fn spread() -> Spread {
        Spread {
            word: "gravity".into(),
            lines: vec![
                "It pulls all things & *gravity* too,".into(),
                "Pip ~shrank~ down.".into(),
            ],
            place: "top right".into(),
            pic: String::new(),
        }
    }

    #[test]
    fn pads_to_flows_shape_and_names_layers() -> Result<()> {
        let s = split(KIT)?;
        let sp = spread();
        let parts = Parts {
            split: &s,
            text: Text::Verse(&sp),
        };
        assert_eq!(parts.pad(), (0.0, 35.15625));
        let (w, h) = parts.canvas(&View::All);
        assert!((w / h - 16.0 / 9.0).abs() < 1e-9);
        let names: Vec<String> = parts.layers().iter().map(Layer::name).collect();
        assert_eq!(names, ["scene", "figure-pip", "calm", "eggs", "words"]);

        let all = parts.svg(&View::All);
        roxmltree::Document::parse(&all)?;
        assert!(all.contains(r#"inkscape:label="figure:pip""#));
        assert!(all.contains("layer-sides") && all.contains("layer-guides"));
        assert!(
            all.contains("&amp; <tspan font-weight=\"700\" fill=\"#E4572E\">gravity</tspan> too,")
        );
        assert!(all.contains(r##"<tspan font-weight="700" fill="#7A3FE0">shrank</tspan>"##));

        let paint = parts.svg(&View::Paint);
        assert!(paint.contains("layer-figure-pip") && paint.contains("layer-calm"));
        assert!(!paint.contains("layer-eggs") && !paint.contains("layer-words"));

        let only = parts.svg(&View::Only(Layer::Figure("pip".into())));
        assert!(!only.contains("layer-sides") && !only.contains("layer-scene"));

        let source = parts.svg(&View::Source);
        assert!(source.contains(r#"viewBox="0 0 1325 675""#));
        assert!(!source.contains("layer-sides") && !source.contains("<text"));
        Ok(())
    }

    #[test]
    fn a_cover_sits_in_the_middle_of_the_same_canvas() -> Result<()> {
        let s = split(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 675 675"><rect width="1325" height="675" fill="green"/></svg>"#,
        )?;
        let calm = Rect {
            x: 50.0,
            y: 40.0,
            w: 575.0,
            h: 200.0,
        };
        let parts = Parts {
            split: &s,
            text: Text::Cover {
                calm,
                words: "<text>The Psy-Ents</text>".into(),
            },
        };
        let (across, down) = parts.pad();
        assert!((across - 262.5).abs() < 1e-9 && down == 0.0);
        assert!((parts.canvas(&View::All).0 - 1200.0).abs() < 1e-9);
        assert_eq!(parts.calm(), calm);
        assert!(parts.svg(&View::All).contains("The Psy-Ents"));
        assert!(!parts.svg(&View::Paint).contains("The Psy-Ents"));
        Ok(())
    }

    #[test]
    fn calm_area_is_on_the_right_page() -> Result<()> {
        let s = split(KIT)?;
        let sp = spread();
        let calm = Parts {
            split: &s,
            text: Text::Verse(&sp),
        }
        .calm();
        assert!(calm.x > 662.5);
        Ok(())
    }
}
