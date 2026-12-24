//! The painted pictures of a book: each spread cut from the middle of its
//! paint canvas, the covers, and the psy-ents' portraits for the Meet
//! page.

use std::io::Cursor;

use anyhow::{Context, Result, bail};
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, GrayImage, RgbImage, RgbaImage, imageops};

use super::{PAGE, SPREAD_W, Side};
use crate::scaffold::book::{KIT_SPREAD, Rect};

/// Near the point where a JPEG's losses stop showing in print.
const QUALITY: u8 = 90;
/// A portrait shows this much more than the character, side to side.
const ROOM: f64 = 1.15;

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a small positive picture size"
)]
fn px(x: f64) -> u32 {
    x.round().max(0.0) as u32
}

/// The spread in the middle of a paint canvas: what is left is where the
/// model carried the scene on past the pages.
///
/// # Errors
///
/// When the picture has no size.
pub fn spread(paint: &RgbaImage) -> Result<RgbImage> {
    let (w, h) = paint.dimensions();
    if w == 0 || h == 0 {
        bail!("the paint layer is {w} x {h}");
    }
    let wide = px(f64::from(h) * SPREAD_W / PAGE).min(w);
    let tall = px(f64::from(w) * PAGE / SPREAD_W).min(h);
    let cut = imageops::crop_imm(paint, (w - wide) / 2, (h - tall) / 2, wide, tall).to_image();
    Ok(on_white(&cut))
}

/// A picture without see-through parts: white paper shows there.
fn on_white(picture: &RgbaImage) -> RgbImage {
    let mut paper = RgbaImage::from_pixel(
        picture.width(),
        picture.height(),
        image::Rgba([255, 255, 255, 255]),
    );
    imageops::overlay(&mut paper, picture, 0, 0);
    DynamicImage::ImageRgba8(paper).to_rgb8()
}

/// One page of a spread's picture, square.
#[must_use]
pub fn page(spread: &RgbImage, side: Side) -> RgbImage {
    let (w, h) = spread.dimensions();
    let x = match side {
        Side::Left => 0,
        Side::Right => w.saturating_sub(h),
    };
    imageops::crop_imm(spread, x, 0, h.min(w), h).to_image()
}

/// The middle square of a cover picture of any shape.
#[must_use]
pub fn cover(picture: &RgbaImage) -> RgbImage {
    let (w, h) = picture.dimensions();
    let d = w.min(h);
    on_white(&imageops::crop_imm(picture, (w - d) / 2, (h - d) / 2, d, d).to_image())
}

/// A picture as the PDF holds it.
///
/// # Errors
///
/// When the picture is empty.
pub fn jpeg(picture: &RgbImage) -> Result<Vec<u8>> {
    let mut out = Cursor::new(Vec::new());
    JpegEncoder::new_with_quality(&mut out, QUALITY)
        .encode_image(picture)
        .context("encoding a picture")?;
    Ok(out.into_inner())
}

/// Where a character stands on a spread's paint canvas, and how good a
/// portrait that would make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sitting {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    pub score: f64,
}

impl Sitting {
    /// Their x, y, width and height on the mask.
    #[must_use]
    pub const fn area(self) -> [u32; 4] {
        [self.x, self.y, self.w, self.h]
    }
}

/// Find a character by their mask. The more of the page they fill the
/// better, but someone cut off by the page's edge, or standing in the
/// verse's calm area, makes a poor portrait. `None` when they aren't there.
#[must_use]
pub fn sitting(mask: &GrayImage, calm: Rect) -> Option<Sitting> {
    let (w, h) = mask.dimensions();
    let (mut x0, mut y0, mut x1, mut y1, mut count) = (w, h, 0, 0, 0_u32);
    for (x, y, p) in mask.enumerate_pixels() {
        if p.0[0] > 127 {
            (x0, y0) = (x0.min(x), y0.min(y));
            (x1, y1) = (x1.max(x), y1.max(y));
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    // The spread is the largest that fits in the middle of the canvas.
    let scale = (f64::from(w) / KIT_SPREAD.0).min(f64::from(h) / KIT_SPREAD.1);
    let edge = f64::from(w).mul_add(0.5, -KIT_SPREAD.0 * scale / 2.0);
    let head = f64::from(h).mul_add(0.5, -KIT_SPREAD.1 * scale / 2.0);
    let (left, right) = (f64::from(x0), f64::from(x1));
    let (top, bottom) = (f64::from(y0), f64::from(y1));
    let cut = left <= edge + 1.0
        || right >= f64::from(w) - edge - 2.0
        || top <= head + 1.0
        || bottom >= f64::from(h) - head - 2.0;
    let under = right > calm.x.mul_add(scale, edge)
        && left < (calm.x + calm.w).mul_add(scale, edge)
        && bottom > calm.y.mul_add(scale, head)
        && top < (calm.y + calm.h).mul_add(scale, head);
    let share = f64::from(count) / (f64::from(w) * f64::from(h));
    let poor = |yes: bool| if yes { 0.1 } else { 1.0 };
    Some(Sitting {
        x: x0,
        y: y0,
        w: x1 - x0 + 1,
        h: y1 - y0 + 1,
        score: share * poor(cut) * poor(under),
    })
}

/// The portrait: a square around the character, kept inside the picture.
#[must_use]
pub fn portrait(paint: &RgbaImage, sitting: Sitting) -> RgbImage {
    let (w, h) = paint.dimensions();
    let side = px(f64::from(sitting.w.max(sitting.h)) * ROOM).min(w).min(h);
    let at = |start: u32, size: u32, all: u32| {
        (start + size / 2).saturating_sub(side / 2).min(all - side)
    };
    let (x, y) = (at(sitting.x, sitting.w, w), at(sitting.y, sitting.h, h));
    on_white(&imageops::crop_imm(paint, x, y, side, side).to_image())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Luma, Rgba};

    const NO_VERSE: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
    };

    #[test]
    fn cuts_the_spread_and_its_pages_from_the_middle() -> Result<()> {
        let paint = RgbaImage::from_fn(1575, 675, |x, _| match x {
            0..125 | 1450.. => Rgba([255, 0, 0, 255]),
            _ if x < 787 => Rgba([0, 255, 0, 255]),
            _ => Rgba([0, 0, 255, 255]),
        });
        let s = spread(&paint)?;
        assert_eq!(s.dimensions(), (1325, 675));
        assert!(s.pixels().all(|p| p.0[0] == 0));
        let (l, r) = (page(&s, Side::Left), page(&s, Side::Right));
        assert_eq!((l.dimensions(), r.dimensions()), ((675, 675), (675, 675)));
        assert_eq!(l.get_pixel(5, 5).0, [0, 255, 0]);
        assert_eq!(r.get_pixel(670, 5).0, [0, 0, 255]);
        // Flow's shape: strips above and below go.
        let tall = spread(&RgbaImage::new(2720, 1530))?;
        assert_eq!(tall.dimensions(), (2720, 1386));
        assert!(spread(&RgbaImage::new(0, 0)).is_err());
        assert_eq!(cover(&paint).dimensions(), (675, 675));
        Ok(())
    }

    #[test]
    fn a_portrait_prefers_a_whole_character_clear_of_the_verse() -> Result<()> {
        let at = |x0: u32, y0: u32, d: u32| {
            GrayImage::from_fn(1575, 675, |x, y| {
                let inside = (x0..x0 + d).contains(&x) && (y0..y0 + d).contains(&y);
                Luma([if inside { 255 } else { 0 }])
            })
        };
        let verse = Rect {
            x: 45.0,
            y: 36.0,
            w: 575.0,
            h: 200.0,
        };
        let score = |m: &GrayImage| sitting(m, verse).map_or(0.0, |s| s.score);
        let whole = at(900, 300, 100);
        assert!(score(&whole) > score(&at(900, 575, 100)), "cut off below");
        assert!(score(&whole) > score(&at(125, 300, 100)), "cut off left");
        assert!(score(&whole) > score(&at(300, 100, 100)), "under the verse");
        assert!(
            score(&at(900, 300, 200)) > score(&whole),
            "bigger is better"
        );
        assert_eq!(sitting(&GrayImage::new(1575, 675), NO_VERSE), None);

        let paint = RgbaImage::from_pixel(1575, 675, Rgba([9, 9, 9, 255]));
        let s = sitting(&at(900, 575, 100), NO_VERSE).context("nobody there")?;
        assert_eq!(portrait(&paint, s).dimensions(), (115, 115));
        Ok(())
    }
}
