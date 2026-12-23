//! Render SVG to pixels in Rust (resvg): the picture the model is sent,
//! one mask per layer, and a check that the split kept the picture.

use std::io::Cursor;
use std::sync::Arc;

use anyhow::{Context, Result};
use image::{GrayImage, ImageFormat, Luma, RgbaImage};
use resvg::tiny_skia::{Color, Pixmap, Transform};
use resvg::usvg::{self, FontdbResolver, ImageHrefResolver, Resolvers, fontdb};

use crate::bind::lettering;

/// Renders SVG with one set of fonts, loaded once.
pub struct Renderer {
    fonts: FontdbResolver,
}

impl std::fmt::Debug for Renderer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Renderer")
    }
}

impl Renderer {
    /// A renderer with the system's fonts, the books' own Fredoka and any in
    /// `extra`.
    #[must_use]
    pub fn new(extra: Option<std::path::PathBuf>) -> Self {
        let fonts = FontdbResolver::new(move || {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            for font in lettering::FONTS {
                db.load_font_data(font.to_vec());
            }
            if let Some(dir) = extra {
                db.load_fonts_dir(dir);
            }
            Arc::new(db)
        });
        Self { fonts }
    }

    /// Render `svg` to `width` x `height` pixels, over `background` when one
    /// is given. Linked pictures are never fetched: the kit's SVG is drawn
    /// from its own markup only.
    ///
    /// # Errors
    ///
    /// When the SVG can't be read or the size is zero.
    pub fn render(
        &self,
        svg: &str,
        width: u32,
        height: u32,
        background: Option<Color>,
    ) -> Result<Pixmap> {
        let resolvers = Resolvers {
            image_href: ImageHrefResolver {
                resolve_string: Box::new(|_, _, _| None),
                ..ImageHrefResolver::default()
            },
            font: &self.fonts,
        };
        let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers)
            .context("reading a composed scaffold")?;
        let mut pixmap = Pixmap::new(width, height).context("an empty picture size")?;
        if let Some(color) = background {
            pixmap.fill(color);
        }
        let size = tree.size();
        let scale = Transform::from_scale(
            f32_ratio(width, size.width()),
            f32_ratio(height, size.height()),
        );
        resvg::render(&tree, scale, &mut pixmap.as_mut());
        Ok(pixmap)
    }
}

#[expect(clippy::cast_precision_loss, reason = "picture sizes fit an f32")]
fn f32_ratio(pixels: u32, units: f32) -> f32 {
    pixels as f32 / units
}

/// A rendered picture as PNG bytes.
///
/// # Errors
///
/// When encoding fails.
pub fn png(pixmap: &Pixmap) -> Result<Vec<u8>> {
    let image = rgba(pixmap)?;
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png)?;
    Ok(out.into_inner())
}

/// A rendered picture as straight (not premultiplied) RGBA.
///
/// # Errors
///
/// Never in practice: the buffer is made to the pixmap's size.
pub fn rgba(pixmap: &Pixmap) -> Result<RgbaImage> {
    RgbaImage::from_raw(pixmap.width(), pixmap.height(), demultiply(pixmap))
        .context("a picture of the wrong size")
}

fn demultiply(pixmap: &Pixmap) -> Vec<u8> {
    pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect()
}

/// A layer's mask: white where the layer draws anything, black elsewhere,
/// as PNG bytes, and the share of the picture it covers.
///
/// # Errors
///
/// When encoding fails.
pub fn mask(pixmap: &Pixmap) -> Result<(Vec<u8>, f64)> {
    let mut covered = 0_u64;
    let pixels: Vec<u8> = pixmap
        .pixels()
        .iter()
        .map(|p| {
            if p.alpha() > 0 {
                covered += 1;
                255
            } else {
                0
            }
        })
        .collect();
    let image = GrayImage::from_raw(pixmap.width(), pixmap.height(), pixels)
        .context("a mask of the wrong size")?;
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png)?;
    Ok((out.into_inner(), share(covered, pixmap)))
}

/// The share of pixels that differ by more than a little between two
/// pictures of the same size: how far the layered file drifted from the
/// kit's own picture (wrong stacking order shows up here).
#[must_use]
pub fn drift(a: &Pixmap, b: &Pixmap) -> f64 {
    const TOLERANCE: u8 = 24;
    if a.width() != b.width() || a.height() != b.height() {
        return 1.0;
    }
    let differing = a
        .pixels()
        .iter()
        .zip(b.pixels())
        .filter(|(p, q)| {
            let (p, q) = (p.demultiply(), q.demultiply());
            [
                (p.red(), q.red()),
                (p.green(), q.green()),
                (p.blue(), q.blue()),
                (p.alpha(), q.alpha()),
            ]
            .iter()
            .any(|(x, y)| x.abs_diff(*y) > TOLERANCE)
        })
        .count();
    share(u64::try_from(differing).unwrap_or(u64::MAX), a)
}

#[expect(clippy::cast_precision_loss, reason = "a share of pixels")]
fn share(count: u64, pixmap: &Pixmap) -> f64 {
    let total = u64::from(pixmap.width()) * u64::from(pixmap.height());
    if total == 0 {
        0.0
    } else {
        count as f64 / total as f64
    }
}

/// White, the paper the model paints on.
pub const WHITE: Color = Color::WHITE;

/// Read a mask back, for tests and later steps.
///
/// # Errors
///
/// When the bytes aren't a PNG.
pub fn read_mask(png: &[u8]) -> Result<GrayImage> {
    Ok(image::load_from_memory_with_format(png, ImageFormat::Png)?.to_luma8())
}

/// Whether a mask pixel is set.
#[must_use]
pub fn is_set(mask: &GrayImage, x: u32, y: u32) -> bool {
    mask.get_pixel_checked(x, y)
        .is_some_and(|Luma([v])| *v > 127)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_masks_and_measures_drift() -> Result<()> {
        let r = Renderer::new(None);
        let left = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 10"><rect width="10" height="10" fill="red"/></svg>"#;
        let right = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 10"><rect x="10" width="10" height="10" fill="red"/></svg>"#;
        let a = r.render(left, 40, 20, None)?;
        let (bytes, cover) = mask(&a)?;
        assert!((cover - 0.5).abs() < 0.01);
        let m = read_mask(&bytes)?;
        assert!(is_set(&m, 2, 2) && !is_set(&m, 38, 2));
        let b = r.render(right, 40, 20, None)?;
        assert!((drift(&a, &a)).abs() < f64::EPSILON);
        assert!((drift(&a, &b) - 1.0).abs() < 0.01);
        let white = r.render(left, 40, 20, Some(WHITE))?;
        assert!(png(&white)?.starts_with(b"\x89PNG"));
        Ok(())
    }
}
