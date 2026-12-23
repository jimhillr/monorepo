//! The contact sheet: every spread of a book on one page, framed by where
//! it stands, for the agent's review and for Jim's approval (`psy_ents`
//! decision 0002 point 3).

use std::fmt::Write as _;

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use crate::review::Standing;
use crate::scaffold::split::escape;

const COLUMNS: usize = 3;
const TILE_W: u32 = 640;
const TILE_H: u32 = 280;
const LABEL_H: u32 = 36;
const FRAME: u32 = 6;
const GAP: u32 = 16;

/// One item on the sheet.
#[derive(Clone, Debug)]
pub struct Tile {
    pub label: String,
    pub standing: Standing,
    /// `None` when there is no picture yet.
    pub picture: Option<RgbaImage>,
}

const fn color(standing: Standing) -> Rgba<u8> {
    Rgba(match standing {
        Standing::Passed(_) => [46, 125, 50, 255],
        Standing::NeedsClean(_) => [2, 119, 189, 255],
        Standing::Review => [249, 168, 37, 255],
        Standing::Waiting => [158, 158, 158, 255],
        Standing::Again | Standing::ForJim => [198, 40, 40, 255],
    })
}

fn u(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A tile's top left corner.
fn corner(index: usize) -> (u32, u32) {
    (
        GAP + u(index % COLUMNS) * (TILE_W + GAP),
        GAP + u(index / COLUMNS) * (TILE_H + LABEL_H + GAP),
    )
}

fn sheet_size(count: usize) -> (u32, u32) {
    let columns = u(count.clamp(1, COLUMNS));
    let rows = u(count.div_ceil(COLUMNS).max(1));
    (
        GAP + columns * (TILE_W + GAP),
        GAP + rows * (TILE_H + LABEL_H + GAP),
    )
}

/// The sheet without its labels.
#[must_use]
pub fn sheet(tiles: &[Tile]) -> RgbaImage {
    let (w, h) = sheet_size(tiles.len());
    let mut out = RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]));
    for (i, tile) in tiles.iter().enumerate() {
        let (x, y) = corner(i);
        let top = y + LABEL_H;
        let frame = RgbaImage::from_pixel(TILE_W, TILE_H, color(tile.standing));
        imageops::replace(&mut out, &frame, i64::from(x), i64::from(top));
        let (iw, ih) = (TILE_W - 2 * FRAME, TILE_H - 2 * FRAME);
        let mut inner = RgbaImage::from_pixel(iw, ih, Rgba([250, 250, 250, 255]));
        if let Some(p) = &tile.picture {
            let (pw, ph) = p.dimensions();
            let fit = |a: u32, b: u32, c: u32| {
                u32::try_from(u64::from(a) * u64::from(b) / u64::from(c.max(1))).unwrap_or(1)
            };
            let (tw, th) = if fit(pw, ih, ph) <= iw {
                (fit(pw, ih, ph).max(1), ih)
            } else {
                (iw, fit(ph, iw, pw).max(1))
            };
            let small = imageops::resize(p, tw, th, FilterType::Triangle);
            imageops::overlay(
                &mut inner,
                &small,
                i64::from((iw - tw) / 2),
                i64::from((ih - th) / 2),
            );
        }
        imageops::replace(
            &mut out,
            &inner,
            i64::from(x + FRAME),
            i64::from(top + FRAME),
        );
    }
    out
}

/// The labels as an SVG the sheet's size, to lay on top.
#[must_use]
pub fn labels(tiles: &[Tile]) -> (String, u32, u32) {
    let (w, h) = sheet_size(tiles.len());
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><g font-family="Fredoka, DejaVu Sans, sans-serif" font-size="20" fill="#3A2A22">"##
    );
    for (i, tile) in tiles.iter().enumerate() {
        let (x, y) = corner(i);
        let _ = write!(
            svg,
            r#"<text x="{x}" y="{}">{}: {}</text>"#,
            y + LABEL_H - 11,
            escape(&tile.label, false),
            tile.standing.name()
        );
    }
    svg.push_str("</g></svg>");
    (svg, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lays_tiles_out_in_rows_framed_by_standing() {
        let tile = |standing| Tile {
            label: "spread-01 <a>".into(),
            standing,
            picture: Some(RgbaImage::from_pixel(210, 90, Rgba([1, 2, 3, 255]))),
        };
        let tiles = [
            tile(Standing::Passed(1)),
            tile(Standing::Review),
            tile(Standing::Again),
            tile(Standing::Waiting),
        ];
        let out = sheet(&tiles);
        let (svg, w, h) = labels(&tiles);
        assert_eq!(out.dimensions(), (w, h));
        let at = |i: usize, dx: u32, dy: u32| {
            let (x, y) = corner(i);
            *out.get_pixel(x + dx, y + LABEL_H + dy)
        };
        assert_eq!(at(0, 1, 1), color(Standing::Passed(1)));
        assert_eq!(at(3, 1, 1), color(Standing::Waiting));
        assert_eq!(at(3, TILE_W / 2, TILE_H / 2).0, [1, 2, 3, 255]);
        assert!(corner(3).1 > corner(2).1, "the fourth starts a new row");
        assert!(svg.contains("spread-01 &lt;a&gt;: passed"), "{svg}");
        assert_eq!(sheet(&[]).height(), GAP + TILE_H + LABEL_H + GAP);
    }
}
