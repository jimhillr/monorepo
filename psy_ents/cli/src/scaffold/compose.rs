//! Put a split spread back together as one layered SVG on the paint canvas:
//! 21:9, the spread in the middle, the sides filled with a mirror of the
//! scene so the model has something to continue (decision 0002 point 4).
//! Each layer is a named Inkscape layer, so a person can open the file and
//! switch layers on and off.

use std::fmt::Write as _;

use super::book::{KIT_SPREAD, Rect, Spread, calm_rect};
use super::layer::Layer;
use super::split::{Split, escape};

/// The paint canvas's shape, width to height (decision 0002 point 4).
pub const PAINT_ASPECT: (u32, u32) = (21, 9);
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

/// A spread ready to compose: the split SVG and its page of the manuscript.
#[derive(Clone, Debug)]
pub struct Parts<'a> {
    pub split: &'a Split,
    pub spread: &'a Spread,
}

impl Parts<'_> {
    /// The side padding that turns the spread into the paint shape.
    #[must_use]
    pub fn pad(&self) -> f64 {
        let v = self.split.view;
        let wide = v.h * f64::from(PAINT_ASPECT.0) / f64::from(PAINT_ASPECT.1);
        ((wide - v.w) / 2.0).max(0.0)
    }

    /// The canvas size in source units for a view.
    #[must_use]
    pub fn canvas(&self, view: &View) -> (f64, f64) {
        let v = self.split.view;
        let pad = if *view == View::Source {
            0.0
        } else {
            self.pad()
        };
        (2.0f64.mul_add(pad, v.w), v.h)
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
        let (sx, sy) = (v.w / KIT_SPREAD.0, v.h / KIT_SPREAD.1);
        let r = calm_rect(self.spread);
        Rect {
            x: r.x.mul_add(sx, v.x),
            y: r.y.mul_add(sy, v.y),
            w: r.w * sx,
            h: r.h * sy,
        }
    }

    /// The layered SVG for a view.
    #[must_use]
    pub fn svg(&self, view: &View) -> String {
        let v = self.split.view;
        let pad = if *view == View::Source {
            0.0
        } else {
            self.pad()
        };
        let (w, h) = self.canvas(view);
        let mut out = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" viewBox="0 0 {w} {h}" width="{w}" height="{h}">"#
        );
        let _ = write!(
            out,
            r#"<defs>{}<clipPath id="psy-side-left"><rect width="{pad}" height="{h}"/></clipPath><clipPath id="psy-side-right"><rect x="{}" width="{pad}" height="{h}"/></clipPath></defs>"#,
            self.split.defs,
            pad + v.w
        );
        let shift = format!("translate({} {})", pad - v.x, -v.y);
        let scene_shown = match view {
            View::All | View::Paint => true,
            View::Only(l) => *l == Layer::Scene,
            View::Source => false,
        };
        // The scene is drawn once in <defs> so the sides can mirror it.
        if pad > 0.0 && scene_shown {
            let _ = write!(
                out,
                r#"<defs><g id="psy-scene-art">{}</g></defs>"#,
                self.split.layer(&Layer::Scene).unwrap_or_default()
            );
            let left = format!("translate({} 0) scale(-1 1)", 2.0 * pad);
            let right = format!("translate({} 0) scale(-1 1)", 2.0 * (pad + v.w));
            let _ = write!(
                out,
                r##"<g id="layer-sides" inkscape:groupmode="layer" inkscape:label="sides"><g clip-path="url(#psy-side-left)"><use xlink:href="#psy-scene-art" transform="{left} {shift}"/></g><g clip-path="url(#psy-side-right)"><use xlink:href="#psy-scene-art" transform="{right} {shift}"/></g></g>"##
            );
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
    fn calm_markup(&self) -> String {
        let r = self.calm();
        format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="24" fill="{PAPER}" opacity="0.35"/>"#,
            r.x, r.y, r.w, r.h
        )
    }

    /// The verse as vector text inside the calm area, science words in
    /// orange and powers in purple, as the version 3 books set them.
    fn words_markup(&self) -> String {
        let r = self.calm();
        let lines = &self.spread.lines;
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
        if !self.spread.word.is_empty() {
            let _ = write!(
                out,
                r#"<text x="{:.1}" y="{:.1}" font-weight="700" font-size="21" fill="{SCIENCE}">{}</text>"#,
                r.x + r.w / 2.0,
                r.y + r.h - 6.0,
                escape(&self.spread.word, false)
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
    fn pads_to_21_by_9_and_names_layers() -> Result<()> {
        let s = split(KIT)?;
        let sp = spread();
        let parts = Parts {
            split: &s,
            spread: &sp,
        };
        assert!((parts.pad() - 125.0).abs() < 1e-9);
        let (w, h) = parts.canvas(&View::All);
        assert!((w / h - 21.0 / 9.0).abs() < 1e-9);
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
    fn calm_area_is_on_the_right_page() -> Result<()> {
        let s = split(KIT)?;
        let sp = spread();
        let calm = Parts {
            split: &s,
            spread: &sp,
        }
        .calm();
        assert!(calm.x > 662.5);
        Ok(())
    }
}
