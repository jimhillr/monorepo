//! Several characters' approved sheets as one picture, so a page is two
//! uploads however many are on it: Flow takes at most four pictures in a
//! prompt (Jim, 2026-12-24).

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
/// One character's place on the sheet, Flow's wide shape at half its size.
const CELL: (u32, u32) = (1360, 765);
/// White kept around each character's drawings.
const MARGIN: u32 = 30;
/// Darker than this is drawing, not paper: painted paper is a little gray.
const PAPER: u8 = 235;

/// How many characters stand side by side.
pub const ACROSS: usize = 2;

/// A sheet without the empty paper around its drawings.
fn trimmed(sheet: &RgbaImage) -> RgbaImage {
    let drawn = sheet
        .enumerate_pixels()
        .filter(|(_, _, p)| p.0[..3].iter().any(|c| *c < PAPER));
    let found = drawn.fold(None, |found: Option<[u32; 4]>, (x, y, _)| {
        let [x0, y0, x1, y1] = found.unwrap_or([x, y, x, y]);
        Some([x0.min(x), y0.min(y), x1.max(x), y1.max(y)])
    });
    found.map_or_else(
        || sheet.clone(),
        |[x0, y0, x1, y1]| imageops::crop_imm(sheet, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image(),
    )
}

/// The sheets two across, in order from the top left, each as large as its
/// place allows.
#[must_use]
pub fn together(sheets: &[RgbaImage]) -> RgbaImage {
    let across = sheets.len().clamp(1, ACROSS);
    let count = |n: usize| u32::try_from(n).unwrap_or(1);
    let rows = sheets.len().div_ceil(across).max(1);
    let mut out = RgbaImage::from_pixel(CELL.0 * count(across), CELL.1 * count(rows), WHITE);
    for (i, sheet) in sheets.iter().enumerate() {
        let fitted = image::DynamicImage::ImageRgba8(trimmed(sheet))
            .resize(
                CELL.0 - 2 * MARGIN,
                CELL.1 - 2 * MARGIN,
                FilterType::Triangle,
            )
            .to_rgba8();
        let x = count(i % across) * CELL.0 + (CELL.0 - fitted.width()) / 2;
        let y = count(i / across) * CELL.1 + (CELL.1 - fitted.height()) / 2;
        imageops::overlay(&mut out, &fitted, i64::from(x), i64::from(y));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stands_the_characters_two_across_in_order() {
        let sheet = |color: [u8; 3]| {
            RgbaImage::from_fn(400, 200, |x, y| {
                if (150..250).contains(&x) && (75..125).contains(&y) {
                    Rgba([color[0], color[1], color[2], 255])
                } else {
                    Rgba([250, 250, 247, 255])
                }
            })
        };
        let all = together(&[sheet([200, 0, 0]), sheet([0, 200, 0]), sheet([0, 0, 200])]);
        assert_eq!(all.dimensions(), (2720, 1530));
        assert_eq!(all.get_pixel(680, 382).0, [200, 0, 0, 255]);
        assert_eq!(all.get_pixel(2040, 382).0, [0, 200, 0, 255]);
        assert_eq!(all.get_pixel(680, 1147).0, [0, 0, 200, 255]);
        assert_eq!(all.get_pixel(2040, 1147).0, [255, 255, 255, 255]);
        // Trimmed, so they fill their place, not a corner of it.
        assert_eq!(all.get_pixel(60, 382).0, [200, 0, 0, 255]);
        assert_eq!(together(&[]).dimensions(), (1360, 765));
    }
}
