//! The stitch step (`psy_ents` decision 0002 points 1 and 3): the Pieces
//! recipe paints the plate, the figures and the diagram insets apart, and
//! this puts them back together through the scaffold's masks into one paint
//! layer, with the eggs on top. It also finds the seams (where one piece
//! meets another), which the clean pass may smooth, and measures how much a
//! cleaned picture changed away from them. Everything here works on
//! pictures in memory; `commands/art/stitch.rs` reads and writes the files.

use image::imageops::{self, FilterType};
use image::{GrayImage, Luma, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::ingest::{crop_to, layout};

/// How far either side of a join counts as the seam, in pixels on the
/// 1530-pixel-tall paint canvas: about a brush stroke, enough for the clean
/// pass to blend a cut-out edge into what is behind it.
pub const SEAM_RADIUS: u32 = 24;
/// A pixel counts as changed by the clean pass when one of its channels
/// moved by more than this, compared on small copies so a stroke that
/// shifted by a pixel or two doesn't count.
pub const CHANGE_STEP: u8 = 40;
/// The height both pictures are shrunk to before comparing.
const CHANGE_HEIGHT: u32 = 360;

/// How a returned picture was laid back on the paint canvas. The app may
/// answer in another shape (Flow gives 16:9 whatever shape it is sent):
/// it either squeezed the whole upload in, or painted only its middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Placement {
    /// Stretched back to the canvas: the whole upload was squeezed in.
    Stretched,
    /// Scaled into the middle: the app painted the middle of the upload,
    /// so the canvas's far edges have nothing from this picture.
    Middle,
}

/// A returned picture on the paint canvas.
#[derive(Clone, Debug)]
pub struct Fitted {
    /// The canvas's size; transparent where the picture doesn't reach.
    pub picture: RgbaImage,
    pub placement: Placement,
    /// How alike the picture's layout and the upload's are, -1 to 1.
    pub score: f64,
}

fn likeness(a: &RgbaImage, b: &RgbaImage) -> f64 {
    layout(a).iter().zip(layout(b)).map(|(x, y)| x * y).sum()
}

/// Lay `result` back on the canvas `sent` was uploaded on, by whichever
/// reading matches the upload's layout better.
#[must_use]
pub fn fit(result: &RgbaImage, sent: &RgbaImage) -> Fitted {
    let (w, h) = sent.dimensions();
    let (rw, rh) = result.dimensions();
    let stretched = if (rw, rh) == (w, h) {
        result.clone()
    } else {
        imageops::resize(result, w, h, FilterType::Triangle)
    };
    let stretch_score = likeness(&stretched, sent);
    let middle = crop_to(sent, rw, rh);
    let (cw, ch) = middle.dimensions();
    if (cw, ch) == (w, h) {
        return Fitted {
            picture: stretched,
            placement: Placement::Stretched,
            score: stretch_score,
        };
    }
    let middle_score = likeness(result, &middle);
    if middle_score <= stretch_score {
        return Fitted {
            picture: stretched,
            placement: Placement::Stretched,
            score: stretch_score,
        };
    }
    let mut picture = RgbaImage::new(w, h);
    let scaled = imageops::resize(result, cw, ch, FilterType::Triangle);
    imageops::replace(
        &mut picture,
        &scaled,
        i64::from((w - cw) / 2),
        i64::from((h - ch) / 2),
    );
    Fitted {
        picture,
        placement: Placement::Middle,
        score: middle_score,
    }
}

/// One piece to lay down: a painted picture on the canvas, and where it
/// shows (`None`: everywhere).
#[derive(Clone, Copy, Debug)]
pub struct Piece<'a> {
    pub picture: &'a RgbaImage,
    pub mask: Option<&'a GrayImage>,
}

/// The stitched picture and what it is made of.
#[derive(Clone, Debug)]
pub struct Stitched {
    /// One opaque paint layer; white paper where no piece reached.
    pub picture: RgbaImage,
    /// Which piece shows at each pixel, counting from 1; 0 where none does.
    pub source: GrayImage,
    /// Share of the canvas no piece reached.
    pub gaps: f64,
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a blend of two bytes stays a byte"
)]
fn blend(under: u8, over: u8, a: f64) -> u8 {
    f64::from(over)
        .mul_add(a, f64::from(under) * (1.0 - a))
        .round() as u8
}

/// Lay the pieces down bottom first, each through its mask.
#[must_use]
pub fn composite(width: u32, height: u32, pieces: &[Piece<'_>]) -> Stitched {
    let mut picture = RgbaImage::new(width, height);
    let mut source = GrayImage::new(width, height);
    for (i, piece) in pieces.iter().enumerate() {
        let mark = u8::try_from(i + 1).unwrap_or(u8::MAX);
        for (x, y, out) in picture.enumerate_pixels_mut() {
            let Some(p) = piece.picture.get_pixel_checked(x, y) else {
                continue;
            };
            let m = piece
                .mask
                .map_or(255, |m| m.get_pixel_checked(x, y).map_or(0, |v| v.0[0]));
            let a = f64::from(m) / 255.0 * f64::from(p.0[3]) / 255.0;
            if a <= 0.0 {
                continue;
            }
            let under = out.0;
            *out = Rgba([
                blend(under[0], p.0[0], a),
                blend(under[1], p.0[1], a),
                blend(under[2], p.0[2], a),
                blend(under[3], 255, a),
            ]);
            if a > 0.5 {
                source.put_pixel(x, y, Luma([mark]));
            }
        }
    }
    let mut gaps = 0_u64;
    for px in picture.pixels_mut() {
        if px.0[3] < 128 {
            gaps += 1;
        }
        let a = f64::from(px.0[3]) / 255.0;
        *px = Rgba([
            blend(255, px.0[0], a),
            blend(255, px.0[1], a),
            blend(255, px.0[2], a),
            255,
        ]);
    }
    Stitched {
        picture,
        source,
        gaps: share(gaps, u64::from(width) * u64::from(height)),
    }
}

#[expect(clippy::cast_precision_loss, reason = "a share of a picture's pixels")]
fn share(part: u64, whole: u64) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64
    }
}

/// Whether any of `row` within `r` of each place is set, in one pass.
fn spread_row(row: &[bool], r: usize) -> Vec<bool> {
    let mut sums = Vec::with_capacity(row.len() + 1);
    sums.push(0_usize);
    for &v in row {
        sums.push(sums.last().copied().unwrap_or(0) + usize::from(v));
    }
    (0..row.len())
        .map(|i| {
            let lo = i.saturating_sub(r);
            let hi = (i + r + 1).min(row.len());
            sums[hi] > sums[lo]
        })
        .collect()
}

/// Every pixel within `radius` of a set one (in a square), for flags of a
/// `w` x `h` picture.
#[must_use]
pub fn grow(set: &[bool], (w, h): (u32, u32), radius: u32) -> Vec<bool> {
    let (wu, hu, r) = (w as usize, h as usize, radius as usize);
    let mut across = Vec::with_capacity(set.len());
    for row in set.chunks(wu.max(1)) {
        across.extend(spread_row(row, r));
    }
    let mut out = vec![false; set.len()];
    for x in 0..wu {
        let column: Vec<bool> = (0..hu).map(|y| across[y * wu + x]).collect();
        for (y, v) in spread_row(&column, r).into_iter().enumerate() {
            out[y * wu + x] = v;
        }
    }
    out
}

/// The seams: every pixel within `radius` of a place where two pieces (or
/// a piece and a gap) meet, white on black.
#[must_use]
pub fn seams(source: &GrayImage, radius: u32) -> GrayImage {
    let (w, h) = source.dimensions();
    let (wu, hu) = (w as usize, h as usize);
    let at = |x: u32, y: u32| source.get_pixel(x, y).0[0];
    let mut edge = vec![false; wu * hu];
    for y in 0..h {
        for x in 0..w {
            let here = at(x, y);
            let right = x + 1 < w && at(x + 1, y) != here;
            let below = y + 1 < h && at(x, y + 1) != here;
            if right || below {
                edge[y as usize * wu + x as usize] = true;
            }
        }
    }
    let near = grow(&edge, (w, h), radius);
    GrayImage::from_fn(w, h, |x, y| {
        Luma([if near[y as usize * wu + x as usize] {
            255
        } else {
            0
        }])
    })
}

/// The share of a mask that is set.
#[must_use]
pub fn coverage(mask: &GrayImage) -> f64 {
    let set = mask.pixels().filter(|p| p.0[0] > 127).count();
    share(
        u64::try_from(set).unwrap_or(0),
        u64::from(mask.width()) * u64::from(mask.height()),
    )
}

/// How much the clean pass changed: the share of pixels that moved, away
/// from the seams and on them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub outside: f64,
    pub inside: f64,
}

/// Compare the stitched picture with its cleaned version, already fitted
/// to the same canvas, outside and inside the seams.
#[must_use]
pub fn change(before: &RgbaImage, after: &RgbaImage, seams: &GrayImage) -> Change {
    let (w, h) = before.dimensions();
    let small_h = CHANGE_HEIGHT.min(h).max(1);
    let small_w = u32::try_from(u64::from(w) * u64::from(small_h) / u64::from(h.max(1)))
        .unwrap_or(1)
        .max(1);
    let shrink = |p: &RgbaImage| imageops::resize(p, small_w, small_h, FilterType::Triangle);
    let (was, now) = (shrink(before), shrink(after));
    let seam = imageops::resize(seams, small_w, small_h, FilterType::Nearest);
    let (mut out_n, mut out_moved, mut in_n, mut in_moved) = (0_u64, 0_u64, 0_u64, 0_u64);
    for ((pa, pb), ps) in was.pixels().zip(now.pixels()).zip(seam.pixels()) {
        // Where the cleaned picture doesn't reach, nothing can be measured.
        if pb.0[3] < 128 {
            continue;
        }
        let moved = (0..3).any(|c| pa.0[c].abs_diff(pb.0[c]) > CHANGE_STEP);
        if ps.0[0] > 127 {
            in_n += 1;
            in_moved += u64::from(moved);
        } else {
            out_n += 1;
            out_moved += u64::from(moved);
        }
    }
    Change {
        outside: share(out_moved, out_n),
        inside: share(in_moved, in_n),
    }
}

/// The layered scaffold SVG with every layer but `keep` switched off, to
/// render one layer alone (the eggs) in its place.
#[must_use]
pub fn only_layer(svg: &str, keep: &str) -> String {
    const OPEN: &str = r#"<g id="layer-"#;
    let mut out = String::with_capacity(svg.len() + 256);
    let mut rest = svg;
    while let Some(i) = rest.find(OPEN) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let name = &rest[OPEN.len()..];
        let shown = name
            .strip_prefix(keep)
            .is_some_and(|after| after.starts_with('"'));
        if shown {
            out.push_str(OPEN);
        } else {
            out.push_str(r#"<g display="none" id="layer-"#);
        }
        rest = &rest[OPEN.len()..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, c: [u8; 4]) -> RgbaImage {
        RgbaImage::from_pixel(w, h, Rgba(c))
    }

    /// Paper with a dark block: a stand-in for a scaffold.
    fn block(w: u32, h: u32, x0: u32, bw: u32) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| {
            if (x0..x0 + bw).contains(&x) && (h / 4..h * 3 / 4).contains(&y) {
                Rgba([30, 40, 50, 255])
            } else {
                Rgba([240, 240, 240, 255])
            }
        })
    }

    #[test]
    fn fit_finds_a_squeezed_picture_and_a_painted_middle() {
        let sent = block(420, 180, 40, 60);
        let squeezed = imageops::resize(&sent, 320, 180, FilterType::Triangle);
        let back = fit(&squeezed, &sent);
        assert_eq!(back.placement, Placement::Stretched);
        assert_eq!(back.picture.dimensions(), (420, 180));
        assert!(back.score > 0.9, "{}", back.score);

        let middle = crop_to(&sent, 320, 180);
        let back = fit(&middle, &sent);
        assert_eq!(back.placement, Placement::Middle, "{}", back.score);
        assert_eq!(back.picture.get_pixel(0, 90).0[3], 0, "the edge is a gap");
        assert_eq!(back.picture.get_pixel(60, 90).0, [30, 40, 50, 255]);
    }

    #[test]
    fn composite_lays_pieces_through_masks_and_marks_gaps() {
        let plate = solid(10, 4, [0, 200, 0, 255]);
        let figure = solid(10, 4, [200, 0, 0, 255]);
        let mask = GrayImage::from_fn(10, 4, |x, _| Luma([if x < 3 { 255 } else { 0 }]));
        let mut half = RgbaImage::new(10, 4);
        imageops::replace(&mut half, &plate, 5, 0);
        let all = composite(
            10,
            4,
            &[
                Piece {
                    picture: &half,
                    mask: None,
                },
                Piece {
                    picture: &figure,
                    mask: Some(&mask),
                },
            ],
        );
        assert_eq!(all.picture.get_pixel(1, 1).0, [200, 0, 0, 255]);
        assert_eq!(all.picture.get_pixel(4, 1).0, [255, 255, 255, 255]);
        assert_eq!(all.picture.get_pixel(8, 1).0, [0, 200, 0, 255]);
        assert_eq!(all.source.get_pixel(1, 1).0[0], 2);
        assert_eq!(all.source.get_pixel(4, 1).0[0], 0);
        assert!((all.gaps - 0.2).abs() < 1e-9, "{}", all.gaps);
    }

    #[test]
    fn seams_follow_the_joins() {
        let source = GrayImage::from_fn(40, 20, |x, _| Luma([if x < 20 { 1 } else { 2 }]));
        let s = seams(&source, 3);
        assert_eq!(s.get_pixel(19, 10).0[0], 255);
        assert_eq!(s.get_pixel(17, 0).0[0], 255);
        assert_eq!(s.get_pixel(22, 19).0[0], 255);
        assert_eq!(s.get_pixel(15, 10).0[0], 0);
        assert_eq!(s.get_pixel(23, 10).0[0], 0);
        assert!((coverage(&s) - 7.0 / 40.0).abs() < 1e-9, "{}", coverage(&s));
    }

    #[test]
    fn change_counts_moves_outside_the_seams_apart() {
        let before = solid(100, 50, [100, 100, 100, 255]);
        let mut after = before.clone();
        // A changed seam, and a changed corner well away from it.
        for y in 0..50 {
            for x in 45..55 {
                after.put_pixel(x, y, Rgba([200, 100, 100, 255]));
            }
        }
        for y in 0..10 {
            for x in 0..10 {
                after.put_pixel(x, y, Rgba([100, 250, 100, 255]));
            }
        }
        let seam = GrayImage::from_fn(100, 50, |x, _| {
            Luma([if (40..60).contains(&x) { 255 } else { 0 }])
        });
        let c = change(&before, &after, &seam);
        assert!(c.inside > 0.4 && c.inside < 0.6, "{c:?}");
        assert!((c.outside - 100.0 / 4000.0).abs() < 0.01, "{c:?}");
        let same = change(&before, &before, &seam);
        assert!(same.outside.abs() < f64::EPSILON && same.inside.abs() < f64::EPSILON);
    }

    #[test]
    fn only_layer_hides_the_rest() {
        let svg = r#"<svg><g id="layer-sides" x="1"/><g id="layer-eggs" a="b"/><g id="layer-eggshell"/><g id="layer-words"/></svg>"#;
        let out = only_layer(svg, "eggs");
        assert_eq!(
            out,
            r#"<svg><g display="none" id="layer-sides" x="1"/><g id="layer-eggs" a="b"/><g display="none" id="layer-eggshell"/><g display="none" id="layer-words"/></svg>"#
        );
    }

    #[test]
    fn eggs_render_alone_from_the_layered_scaffold() -> anyhow::Result<()> {
        use crate::scaffold::book::Spread;
        use crate::scaffold::compose::{Parts, Text, View};
        use crate::scaffold::render::{Renderer, rgba};
        use crate::scaffold::split::split;

        let kit = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1325 675"><rect width="1325" height="675" fill="green"/><g data-layer="figure:pip"><circle cx="600" cy="400" r="30"/></g><g data-layer="eggs"><circle cx="400" cy="300" r="20" fill="#c22"/></g></svg>"##;
        let parts = split(kit)?;
        let spread = Spread {
            word: String::new(),
            lines: vec!["a".into()],
            place: String::new(),
            pic: String::new(),
        };
        let svg = Parts {
            split: &parts,
            text: Text::Verse(&spread),
        }
        .svg(&View::All);
        // 1325 x 745 units (35 above and below) drawn at a third.
        let eggs = rgba(&Renderer::new(None).render(&only_layer(&svg, "eggs"), 442, 248, None)?)?;
        let egg = eggs.get_pixel(400 / 3, (35 + 300) / 3).0;
        assert!(egg[3] == 255 && egg[0] > 150 && egg[1] < 80, "{egg:?}");
        assert_eq!(
            eggs.get_pixel(600 / 3, (35 + 400) / 3).0[3],
            0,
            "Pip is hidden"
        );
        assert_eq!(eggs.get_pixel(10, 10).0[3], 0, "the sides are hidden");
        Ok(())
    }
}
