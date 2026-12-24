//! The ingest step (`psy_ents` decision 0002 point 1): pictures come back
//! from Flow or the Gemini app with any names, in any order, and each is
//! matched to its item by comparing it with the picture that item sent. The
//! model keeps the scaffold's layout, so a small, blurred picture of the
//! layout tells the spreads apart, once what every spread of the book
//! shares (light sky above, dark ground below) is taken out. Everything
//! here works on pictures in memory; `commands/art/ingest.rs` reads and
//! writes the files.

use std::collections::HashMap;

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use crate::scaffold::book::slug;

/// The layout grid a picture is reduced to before comparing. Tried on
/// Jim's pilot pictures of Go Climbing spread 2 against all 12 spreads:
/// brightness on a small grid told them apart best; edges and color did
/// worse once the model repainted.
const GRID_W: u32 = 24;
const GRID_H: u32 = 12;
/// Below this score a picture matches nothing.
pub const MIN_SCORE: f64 = 0.3;
/// The best item must beat the next by this much, or the match is unsure.
pub const MARGIN: f64 = 0.1;
/// With only one item to match, its plain likeness must reach this.
pub const MIN_ALONE: f64 = 0.5;

fn unit(mut v: Vec<f64>) -> Vec<f64> {
    #[expect(clippy::cast_precision_loss, reason = "a small grid")]
    let mean = v.iter().sum::<f64>() / v.len().max(1) as f64;
    for x in &mut v {
        *x -= mean;
    }
    let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > f64::EPSILON {
        for x in &mut v {
            *x /= norm;
        }
    }
    v
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// A picture's layout: its brightness on a small grid, stretched to the
/// grid, with the mean taken out and scaled to length 1, so the overall
/// color and brightness a repaint changes don't count.
#[must_use]
pub fn layout(picture: &RgbaImage) -> Vec<f64> {
    let small = imageops::grayscale(&imageops::resize(
        &imageops::thumbnail(picture, GRID_W * 8, GRID_H * 8),
        GRID_W,
        GRID_H,
        FilterType::Triangle,
    ));
    unit(small.pixels().map(|p| f64::from(p.0[0])).collect())
}

/// Small copies compare pictures: this wide and tall, whatever their shape.
const SMALL: u32 = 128;
/// Two copies of one picture differ by this much of full brightness at
/// most. A JPEG copy measured 0.001, a painted Spread 1 0.11.
const SAME: f64 = 0.015;

/// A small copy for [`same_picture`].
#[must_use]
pub fn small(picture: &RgbaImage) -> RgbaImage {
    imageops::resize(picture, SMALL, SMALL, FilterType::Triangle)
}

/// Whether `picture` is the one `small` was made from, saved again: what
/// was uploaded, not something painted.
#[must_use]
pub fn same_picture(small: &RgbaImage, picture: &RgbaImage) -> bool {
    let other = self::small(picture);
    let sum: u64 = small
        .pixels()
        .zip(other.pixels())
        .flat_map(|(a, b)| (0..3).map(move |k| u64::from(a.0[k].abs_diff(b.0[k]))))
        .sum();
    #[expect(clippy::cast_precision_loss, reason = "a small picture's sum")]
    let part = sum as f64 / f64::from(SMALL * SMALL * 3) / 255.0;
    part < SAME
}

/// The middle of `picture` cut to the shape `w` x `h`.
#[must_use]
pub fn crop_to(picture: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let (pw, ph) = picture.dimensions();
    if w == 0 || h == 0 || pw == 0 || ph == 0 {
        return picture.clone();
    }
    let (cw, ch) = if u64::from(pw) * u64::from(h) > u64::from(ph) * u64::from(w) {
        (
            u32::try_from(u64::from(ph) * u64::from(w) / u64::from(h)).unwrap_or(pw),
            ph,
        )
    } else {
        (
            pw,
            u32::try_from(u64::from(pw) * u64::from(h) / u64::from(w)).unwrap_or(ph),
        )
    };
    imageops::crop_imm(picture, (pw - cw) / 2, (ph - ch) / 2, cw.max(1), ch.max(1)).to_image()
}

/// The sent pictures' layouts, with what they share taken out.
#[derive(Clone, Debug)]
struct Side {
    layouts: Vec<Option<Vec<f64>>>,
    mean: Option<Vec<f64>>,
}

impl Side {
    fn new(layouts: Vec<Option<Vec<f64>>>) -> Self {
        let present: Vec<&Vec<f64>> = layouts.iter().flatten().collect();
        let mean = (present.len() > 1).then(|| {
            #[expect(clippy::cast_precision_loss, reason = "a handful of items")]
            let n = present.len() as f64;
            (0..present[0].len())
                .map(|k| present.iter().map(|v| v[k]).sum::<f64>() / n)
                .collect()
        });
        let layouts = layouts
            .into_iter()
            .map(|l| l.map(|l| distinct(l, mean.as_deref())))
            .collect();
        Self { layouts, mean }
    }
}

/// A layout less what the batch's pictures share, back to length 1.
fn distinct(layout: Vec<f64>, mean: Option<&[f64]>) -> Vec<f64> {
    match mean {
        Some(m) => unit(layout.iter().zip(m).map(|(a, b)| a - b).collect()),
        None => layout,
    }
}

/// Scores returned pictures against every item's sent picture.
#[derive(Debug)]
pub struct Matcher {
    sent: Vec<Option<RgbaImage>>,
    whole: Side,
    /// The sent pictures cut to a returned picture's shape, by shape.
    cut: HashMap<(u32, u32), Side>,
}

impl Matcher {
    /// A matcher for one batch: one entry per item, `None` for an item that
    /// sent no picture (it can only be matched by name).
    #[must_use]
    pub fn new(sent: Vec<Option<RgbaImage>>) -> Self {
        let whole = Side::new(sent.iter().map(|s| s.as_ref().map(layout)).collect());
        Self {
            sent,
            whole,
            cut: HashMap::new(),
        }
    }

    /// Whether only one item can be matched by layout, so there is nothing
    /// to tell it apart from and its plain likeness counts.
    fn alone(&self) -> bool {
        self.whole.mean.is_none()
    }

    /// How well `result` matches each item, from -1 to 1 (`None` for an
    /// item with no picture). The app may hand back another shape (Flow gave
    /// 16:9 in the pilot), so the best of three readings counts: stretched,
    /// each sent picture's middle cut to the result's shape, and the
    /// result's middle cut to each sent picture's shape.
    pub fn scores(&mut self, result: &RgbaImage) -> Vec<Option<f64>> {
        let (rw, rh) = result.dimensions();
        let sent = &self.sent;
        let cut = self.cut.entry((rw, rh)).or_insert_with(|| {
            Side::new(
                sent.iter()
                    .map(|s| s.as_ref().map(|s| layout(&crop_to(s, rw, rh))))
                    .collect(),
            )
        });
        let plain = layout(result);
        let stretched = distinct(plain.clone(), self.whole.mean.as_deref());
        let against_cut = distinct(plain, cut.mean.as_deref());
        let mut crops: HashMap<(u32, u32), Vec<f64>> = HashMap::new();
        self.sent
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let s = s.as_ref()?;
                let whole = self.whole.layouts[i].as_deref()?;
                let shape = s.dimensions();
                let cropped = crops.entry(shape).or_insert_with(|| {
                    distinct(
                        layout(&crop_to(result, shape.0, shape.1)),
                        self.whole.mean.as_deref(),
                    )
                });
                let readings = [
                    dot(&stretched, whole),
                    dot(cropped, whole),
                    cut.layouts[i]
                        .as_deref()
                        .map_or(-1.0, |c| dot(&against_cut, c)),
                ];
                Some(readings.into_iter().fold(f64::NEG_INFINITY, f64::max))
            })
            .collect()
    }

    /// The item for `result`, by layout.
    pub fn pick(&mut self, result: &RgbaImage) -> Match {
        let alone = self.alone();
        pick(
            &self.scores(result),
            if alone { MIN_ALONE } else { MIN_SCORE },
        )
    }
}

/// Which item a picture belongs to.
#[derive(Clone, Debug, PartialEq)]
pub enum Match {
    /// The item at this index, and how it was told.
    Item(usize, Reason),
    /// Nothing clear: the two best candidates, as (index, score).
    Unsure(Vec<(usize, f64)>),
}

/// How a match was made.
#[derive(Clone, Debug, PartialEq)]
pub enum Reason {
    /// The file's name holds the item's id.
    Name,
    /// The layout matched with this score.
    Layout(f64),
}

/// The number of the book a file name says, when several books went up
/// together: `05` in `book-05-cast-dad-painted.jpg`.
#[must_use]
pub fn book_in(file_name: &str) -> Option<String> {
    let name = format!("-{}", slug(file_name));
    let (_, rest) = name.split_once("-book-")?;
    let number: String = rest.chars().take_while(char::is_ascii_digit).collect();
    (!number.is_empty()).then_some(number)
}

/// The item whose id the file name holds, the longest if several do
/// (`cast-miss-willow` before `cast-miss`).
#[must_use]
pub fn by_name(file_name: &str, ids: &[String]) -> Option<usize> {
    let name = file_name.to_lowercase();
    ids.iter()
        .enumerate()
        .filter(|(_, id)| name.contains(id.as_str()))
        .max_by_key(|(_, id)| id.len())
        .map(|(i, _)| i)
}

/// The cast item whose character the file name says, for the names Flow
/// gives its downloads (`Character_sheet_for_Miss_Willow_1a2b.jpg`). None
/// when it names no one, or more than one.
#[must_use]
pub fn by_character(file_name: &str, ids: &[String]) -> Option<usize> {
    let name = format!("-{}-", slug(file_name));
    let mut said = ids.iter().enumerate().filter(|(_, id)| {
        id.strip_prefix("cast-")
            .is_some_and(|who| name.contains(&format!("-{who}-")))
    });
    let (i, _) = said.next()?;
    said.next().is_none().then_some(i)
}

/// Pick the item for a picture from its scores, one per item (`None` for
/// an item that sent no picture and so can't be matched by layout): the
/// best, if it reaches `min` and beats the next by [`MARGIN`].
#[must_use]
pub fn pick(scores: &[Option<f64>], min: f64) -> Match {
    let mut ranked: Vec<(usize, f64)> = scores
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.map(|s| (i, s)))
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranked.truncate(2);
    match ranked.as_slice() {
        [(i, best)] if *best >= min => Match::Item(*i, Reason::Layout(*best)),
        [(i, best), (_, next)] if *best >= min && best - next >= MARGIN => {
            Match::Item(*i, Reason::Layout(*best))
        }
        _ => Match::Unsure(ranked),
    }
}

/// The sent picture and every try beside it, each scaled to `height`, on
/// white with a gap between: one sheet to compare tries at a glance.
#[must_use]
pub fn side_by_side(pictures: &[RgbaImage], height: u32) -> RgbaImage {
    const GAP: u32 = 12;
    let scaled: Vec<RgbaImage> = pictures
        .iter()
        .map(|p| {
            let (w, h) = p.dimensions();
            let width =
                u32::try_from(u64::from(w) * u64::from(height) / u64::from(h.max(1))).unwrap_or(1);
            imageops::resize(p, width.max(1), height, FilterType::Triangle)
        })
        .collect();
    let n = u32::try_from(scaled.len()).unwrap_or(u32::MAX);
    let width = scaled.iter().map(RgbaImage::width).sum::<u32>() + GAP * (n + 1);
    let mut sheet = RgbaImage::from_pixel(width, height + 2 * GAP, Rgba([255, 255, 255, 255]));
    let mut x = GAP;
    for p in &scaled {
        imageops::overlay(&mut sheet, p, i64::from(x), i64::from(GAP));
        x += p.width() + GAP;
    }
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_seat::{apply_tint, tint};
    use crate::seat::Flow;

    /// A white picture with a dark block at a place of our choosing.
    fn block(w: u32, h: u32, x0: u32, y0: u32, bw: u32, bh: u32) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| {
            if (x0..x0 + bw).contains(&x) && (y0..y0 + bh).contains(&y) {
                Rgba([40, 60, 30, 255])
            } else {
                Rgba([250, 250, 250, 255])
            }
        })
    }

    fn scaffolds() -> Vec<RgbaImage> {
        vec![
            block(420, 180, 30, 20, 80, 120),
            block(420, 180, 300, 100, 100, 60),
            block(420, 180, 150, 10, 140, 40),
        ]
    }

    #[test]
    fn a_download_is_matched_by_the_character_it_names() {
        let ids = ["cast-twig", "cast-miss-willow", "cast-ben"].map(str::to_owned);
        let of = |name| by_character(name, &ids);
        assert_eq!(of("Character_sheet_for_Twig_523e7cff.jpg"), Some(0));
        assert_eq!(of("Character_sheet_for_Miss_Willow_1a.jpg"), Some(1));
        assert_eq!(of("park bench.jpg"), None);
        assert_eq!(of("Twig and Ben.jpg"), None);
    }

    #[test]
    fn a_repainted_resized_picture_finds_its_scaffold() {
        let sent = scaffolds();
        let mut matcher = Matcher::new(sent.iter().cloned().map(Some).collect());
        for (want, s) in sent.iter().enumerate() {
            let mut back = imageops::resize(s, 320, 180, FilterType::Triangle);
            apply_tint(&mut back, tint(Flow::Whole));
            match matcher.pick(&back) {
                Match::Item(i, Reason::Layout(_)) => assert_eq!(i, want),
                other => panic!("spread {want}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_stranger_matches_nothing() {
        let sent = scaffolds();
        let stranger = RgbaImage::from_fn(420, 180, |x, y| {
            if (x / 7 + y / 7) % 2 == 0 {
                Rgba([0, 0, 0, 255])
            } else {
                Rgba([255, 255, 255, 255])
            }
        });
        let mut matcher = Matcher::new(sent.into_iter().map(Some).collect());
        let got = matcher.pick(&stranger);
        assert!(matches!(got, Match::Unsure(_)), "{got:?}");
    }

    #[test]
    fn close_scores_are_unsure_and_items_without_pictures_are_skipped() {
        assert!(matches!(
            pick(&[Some(0.9), Some(0.85)], MIN_SCORE),
            Match::Unsure(ref r) if r.len() == 2
        ));
        assert_eq!(
            pick(&[None, Some(0.9), Some(0.2)], MIN_SCORE),
            Match::Item(1, Reason::Layout(0.9))
        );
        assert!(matches!(pick(&[None, None], MIN_SCORE), Match::Unsure(ref r) if r.is_empty()));
    }

    #[test]
    fn one_item_alone_needs_a_plain_likeness() {
        let sent = scaffolds();
        let mut matcher = Matcher::new(vec![None, Some(sent[0].clone())]);
        let mut back = sent[0].clone();
        apply_tint(&mut back, tint(Flow::Clean));
        assert!(matches!(matcher.pick(&back), Match::Item(1, _)));
        assert!(matches!(matcher.pick(&sent[1]), Match::Unsure(_)));
    }

    #[test]
    fn names_win_and_the_longest_id_counts() {
        let ids = vec!["cast-miss".to_owned(), "cast-miss-willow".to_owned()];
        assert_eq!(by_name("Cast-Miss-Willow (2).png", &ids), Some(1));
        assert_eq!(by_name("cast-miss.png", &ids), Some(0));
        assert_eq!(by_name("Gemini_Generated_Image.png", &ids), None);
    }

    #[test]
    fn crops_the_middle_to_a_shape() {
        let wide = RgbaImage::new(210, 90);
        assert_eq!(crop_to(&wide, 16, 9).dimensions(), (160, 90));
        let tall = RgbaImage::new(160, 120);
        assert_eq!(crop_to(&tall, 16, 9).dimensions(), (160, 90));
    }

    #[test]
    fn side_by_side_puts_every_picture_in_a_row() {
        let sheet = side_by_side(&[RgbaImage::new(200, 100), RgbaImage::new(160, 90)], 50);
        // 100 + 88 wide, plus three gaps of 12.
        assert_eq!(sheet.dimensions(), (100 + 88 + 36, 74));
    }

    #[test]
    fn a_copy_of_the_upload_is_told_from_a_repaint() {
        let page = RgbaImage::from_fn(320, 180, |x, y| {
            Rgba([
                if x < 160 { 30 } else { 200 },
                if y < 90 { 60 } else { 150 },
                90,
                255,
            ])
        });
        let near = RgbaImage::from_fn(320, 180, |x, y| {
            let p = page.get_pixel(x, y).0;
            Rgba([p[0].saturating_add(1), p[1], p[2], 255])
        });
        let mut painted = page.clone();
        for p in painted.pixels_mut() {
            p.0[2] = 140;
        }
        assert!(same_picture(&small(&page), &near));
        assert!(!same_picture(&small(&page), &painted));
    }
}
