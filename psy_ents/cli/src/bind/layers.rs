//! The arrows, powers and eggs of a spread, taken as vector from its layered
//! scaffold SVG and moved from the paint canvas onto the spread.

use anyhow::{Context, Result};
use image::imageops::crop_imm;
use roxmltree::{Document, Node};

use super::sheets::document;
use super::{PAGE, SPREAD_W};
use crate::scaffold::render::{Renderer, rgba};

/// The layers put back over the paint, bottom first.
const OVER: [&str; 3] = ["layer-arrows", "layer-powers", "layer-eggs"];

/// A spread's vector layers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlay {
    /// The definitions the layers use (gradients, filters, clip paths).
    pub defs: String,
    pub body: String,
}

/// A drawing that uses a filter, as a picture. A PDF can't hold a filter, so
/// it would be drawn again for every page it is on, a few seconds each.
#[derive(Clone, Debug)]
pub struct Flat {
    /// The picture where the drawing has something, with a clear background.
    pub png: Vec<u8>,
    /// Its x, y, width and height on the spread.
    pub at: [f64; 4],
}

/// Pixels a hundredth of an inch of a [`Flat`]: 300 dpi.
const DENSITY: u32 = 3;

impl Overlay {
    /// The overlay as a picture if it uses a filter; `None` when it can stay
    /// vector.
    ///
    /// # Errors
    ///
    /// When it can't be drawn.
    pub fn flat(&self, renderer: &Renderer) -> Result<Option<Flat>> {
        if !self.body.contains("filter") {
            return Ok(None);
        }
        let svg = document(&self.defs, &self.body, [0.0, 0.0, SPREAD_W, PAGE]);
        let drawn = rgba(&renderer.render(&svg, 1325 * DENSITY, 675 * DENSITY, None)?)?;
        let seen = drawn.enumerate_pixels().filter(|(_, _, p)| p[3] > 0);
        let Some([x0, y0, x1, y1]) = seen.fold(None, |found: Option<[u32; 4]>, (x, y, _)| {
            let [x0, y0, x1, y1] = found.unwrap_or([x, y, x, y]);
            Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)])
        }) else {
            return Ok(None);
        };
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let mut out = std::io::Cursor::new(Vec::new());
        crop_imm(&drawn, x0, y0, w, h)
            .to_image()
            .write_to(&mut out, image::ImageFormat::Png)?;
        Ok(Some(Flat {
            png: out.into_inner(),
            at: [x0, y0, w, h].map(|n| f64::from(n) / f64::from(DENSITY)),
        }))
    }

    /// The overlay that shows a [`Flat`] kept under `name`.
    #[must_use]
    pub fn showing(name: &str, [x, y, w, h]: [f64; 4]) -> Self {
        Self {
            defs: String::new(),
            body: format!(
                r#"<image href="{name}" x="{x}" y="{y}" width="{w}" height="{h}" preserveAspectRatio="none"/>"#
            ),
        }
    }
}

/// Take the arrows, powers and eggs out of a scaffold's `spread-NN.svg`.
///
/// # Errors
///
/// When the text isn't a scaffold's SVG.
pub fn overlay(svg: &str) -> Result<Overlay> {
    let doc = Document::parse(svg).context("reading the layered scaffold")?;
    let root = doc.root_element();
    let size: Vec<f64> = root
        .attribute("viewBox")
        .context("the layered scaffold has no viewBox")?
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .context("the layered scaffold's viewBox is not numbers")?;
    let [_, _, w, h] = size[..] else {
        anyhow::bail!("the layered scaffold's viewBox is not four numbers");
    };
    let found = |id: &str| {
        root.children()
            .find(|n| n.attribute("id") == Some(id) && n.has_children())
    };
    let layers: Vec<Node> = OVER.iter().filter_map(|id| found(id)).collect();
    if layers.is_empty() {
        return Ok(Overlay::default());
    }
    let scale = (PAGE / h).max(SPREAD_W / w);
    let (across, down) = (
        w.mul_add(scale, -SPREAD_W) / 2.0,
        h.mul_add(scale, -PAGE) / 2.0,
    );
    let mut body = format!(
        r#"<g transform="translate({} {}) scale({scale})">"#,
        0.0 - across,
        0.0 - down
    );
    for layer in layers {
        body.push_str(&svg[layer.range()]);
    }
    body.push_str("</g>");
    let defs = root
        .children()
        .filter(|n| n.has_tag_name(("http://www.w3.org/2000/svg", "defs")))
        // The scene, kept there for the mirrored sides, is painted now.
        .filter(|n| {
            !n.children()
                .any(|c| c.attribute("id") == Some("psy-scene-art"))
        })
        .map(|n| &svg[n.range()])
        .collect();
    Ok(Overlay { defs, body })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scaffold::book::Spread;
    use crate::scaffold::compose::{Parts, Text, View};
    use crate::scaffold::split::split;

    #[test]
    fn takes_only_the_arrows_powers_and_eggs_and_their_definitions() -> Result<()> {
        let kit = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1325 675"><defs><linearGradient id="glow"/></defs><rect width="9" height="9" fill="green"/><g data-layer="eggs"><circle r="5" fill="url(#glow)"/></g><g data-layer="arrows"><path d="M0 0 L0 9"/></g></svg>"#;
        let spread = Spread {
            word: String::new(),
            lines: vec!["a line".into()],
            place: String::new(),
            pic: String::new(),
        };
        let made = split(kit)?;
        let svg = Parts {
            split: &made,
            text: Text::Verse(&spread),
        }
        .svg(&View::All);
        let over = overlay(&svg)?;
        assert!(over.defs.contains("glow") && !over.defs.contains("psy-scene-art"));
        assert!(over.body.contains("<circle") && !over.body.contains("<rect"));
        assert!(!over.body.contains("a line"));
        // The model rubs arrows out, so the book has to put them back.
        assert!(over.body.contains("M0 0 L0 9"), "{}", over.body);
        // The canvas is 35 taller than the spread above and below.
        assert!(
            over.body
                .starts_with(r#"<g transform="translate(0 -35.15625) scale(1)">"#)
        );

        assert_eq!(
            overlay(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 21 9"/>"#)?,
            Overlay::default()
        );
        assert!(overlay("<svg/>").is_err());
        Ok(())
    }

    #[test]
    fn only_a_filtered_drawing_becomes_a_picture() -> Result<()> {
        let renderer = Renderer::new(None);
        let plain = r#"<rect x="100" y="50" width="20" height="10" fill="red"/>"#;
        let mut over = Overlay {
            defs: String::new(),
            body: plain.into(),
        };
        assert!(over.flat(&renderer)?.is_none());
        over.defs = r#"<filter id="f"><feOffset dx="0" dy="0"/></filter>"#.into();
        over.body = format!(r#"<g filter="url(#f)">{plain}</g>"#);
        let flat = over.flat(&renderer)?.context("a filter needs a picture")?;
        assert_eq!(flat.at.map(f64::round), [100.0, 50.0, 20.0, 10.0]);
        let picture = image::load_from_memory(&flat.png)?.to_rgba8();
        assert_eq!(picture.get_pixel(30, 15).0, [255, 0, 0, 255]);
        Ok(())
    }
}
