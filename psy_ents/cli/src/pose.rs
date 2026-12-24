//! The drawing a cast sheet starts from: one character alone on white,
//! large and in the middle, drawn from the layered scaffold so nothing that
//! stood in front of or beside them comes along.

use anyhow::{Context, Result};
use image::RgbaImage;
use roxmltree::Document;

use crate::bind::pictures::Sitting;
use crate::scaffold::render::{Renderer, WHITE, rgba};
use crate::stitch::only_layer;

/// The upload's size: Flow's wide shape.
const SIZE: (u32, u32) = (1920, 1080);
/// How much of the upload's height or width the character fills.
const FILLS: f64 = 0.8;

/// Draw the character on `layer` (`figure-miss-willow`) from a scaffold's
/// layered `svg`. `sitting` is where they are on a mask `mask_height` tall.
///
/// # Errors
///
/// When the SVG can't be drawn.
pub fn pose(
    svg: &str,
    layer: &str,
    sitting: Sitting,
    mask_height: u32,
    renderer: &Renderer,
) -> Result<RgbaImage> {
    let units = Document::parse(svg)?
        .root_element()
        .attribute("height")
        .context("the layered scaffold has no height")?
        .parse::<f64>()?;
    let scale = units / f64::from(mask_height.max(1));
    let [x, y, w, h] = sitting.area().map(|n| f64::from(n) * scale);
    let wide = f64::from(SIZE.0) / f64::from(SIZE.1);
    let tall = h.max(w / wide) / FILLS;
    let across = tall * wide;
    let (left, top) = (
        w.mul_add(0.5, x) - across / 2.0,
        h.mul_add(0.5, y) - tall / 2.0,
    );
    let alone = only_layer(svg, layer);
    let framed = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{left} {top} {across} {tall}" width="{across}" height="{tall}">{alone}</svg>"#
    );
    rgba(&renderer.render(&framed, SIZE.0, SIZE.1, Some(WHITE))?)
}
