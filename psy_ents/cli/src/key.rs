//! The key to a whole batch's upload: every picture small, with its name
//! under it. Flow's Agent is told only an ID for each picture, not its
//! file name (Jim, 2026-12-24), so it finds the names by looking.

use std::fmt::Write as _;

use anyhow::Result;
use image::imageops::{self, FilterType};
use image::{DynamicImage, Rgba, RgbaImage};

use crate::scaffold::render::{Renderer, rgba};
use crate::scaffold::split::escape;

/// The key's name among the uploads.
pub const KEY: &str = "key";
const ACROSS: usize = 4;
/// One picture's place, and the room under it for the name.
const CELL: (u32, u32) = (660, 372);
const NAME_H: u32 = 70;
const GAP: u32 = 20;

fn n(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(1)
}

fn corner(index: usize) -> (u32, u32) {
    (
        GAP + n(index % ACROSS) * (CELL.0 + GAP),
        GAP + n(index / ACROSS) * (CELL.1 + NAME_H + GAP),
    )
}

/// The key to these pictures, in this order, four across.
///
/// # Errors
///
/// When the names can't be drawn.
pub fn key(pictures: &[(String, RgbaImage)], renderer: &Renderer) -> Result<RgbaImage> {
    let rows = n(pictures.len().div_ceil(ACROSS).max(1));
    let w = GAP + n(ACROSS) * (CELL.0 + GAP);
    let h = GAP + rows * (CELL.1 + NAME_H + GAP);
    let mut out = RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]));
    let mut names = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><g font-family="Fredoka" font-weight="700" font-size="46" text-anchor="middle" fill="#000">"##
    );
    for (i, (name, picture)) in pictures.iter().enumerate() {
        let (x, y) = corner(i);
        let small = DynamicImage::ImageRgba8(picture.clone())
            .resize(CELL.0, CELL.1, FilterType::Triangle)
            .to_rgba8();
        let left = x + (CELL.0 - small.width()) / 2;
        imageops::overlay(&mut out, &small, i64::from(left), i64::from(y));
        let _ = write!(
            names,
            r#"<text x="{}" y="{}">{}</text>"#,
            x + CELL.0 / 2,
            y + CELL.1 + 48,
            escape(name, false)
        );
    }
    names.push_str("</g></svg>");
    let words = rgba(&renderer.render(&names, w, h, None)?)?;
    imageops::overlay(&mut out, &words, 0, 0);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_has_its_name_under_it() -> Result<()> {
        let page = RgbaImage::from_pixel(320, 180, Rgba([10, 120, 60, 255]));
        let pictures: Vec<_> = (1..=5)
            .map(|k| (format!("spread-{k:02}"), page.clone()))
            .collect();
        let out = key(&pictures, &Renderer::new(None))?;
        for i in 0..5 {
            let (x, y) = corner(i);
            assert_eq!(out.get_pixel(x + 330, y + 180).0, [10, 120, 60, 255]);
            let inked = (x..x + CELL.0)
                .flat_map(|x| (y + CELL.1 + 1..y + CELL.1 + NAME_H).map(move |y| (x, y)))
                .any(|(x, y)| out.get_pixel(x, y).0[0] < 60);
            assert!(inked, "picture {i} has no name");
        }
        assert!(corner(4).1 > corner(3).1, "the fifth starts a new row");
        Ok(())
    }
}
