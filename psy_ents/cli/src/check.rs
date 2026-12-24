//! The code checks (`psy_ents` decision 0002 point 3): what a program can
//! tell about a returned picture before anyone looks at it. Is it big
//! enough and the right shape, did it keep the layout, is the calm area
//! still quiet, is every figure still in its place, are the eggs still
//! there, and did a clean pass leave the rest alone. Everything here works
//! on pictures in memory; `commands/art/check.rs` reads and writes files.

use image::imageops::{self, FilterType};
use image::{GrayImage, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::locate::{self, Spot};
use crate::seat::Flow;
use crate::stitch::{Placement, coverage, fit, grow};

/// Pictures are compared on copies this tall: small enough to be quick and
/// to forgive a brush stroke, big enough to see an otter.
pub const SMALL: u32 = 360;
/// A step in brightness between neighbors that counts as detail.
const DETAIL_STEP: f64 = 8.0;
/// Paper: a pixel this bright in every channel counts as unpainted.
const PAPER: u8 = 225;

/// The limits, `[check]` in `psy_ents/v4/pipeline.toml`. The defaults come
/// from Jim's four pilot pictures of Go Climbing spread 2 (README, "Check").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    /// How many batches an item may go through before it goes to Jim.
    pub tries: u32,
    /// The shorter side must have at least this many pixels.
    pub min_side: u32,
    /// How much wider or narrower than its upload a picture may be.
    pub max_squeeze: f64,
    /// The picture's layout must be this alike its upload's, -1 to 1.
    pub min_layout: f64,
    /// The share of the calm area that may have detail in it.
    pub max_calm_detail: f64,
    /// A figure or egg must be this alike its upload, -1 to 1.
    pub min_match: f64,
    /// How far a figure or egg may move, as a share of the height.
    pub max_shift: f64,
    /// For figures and diagrams on white: the share of the canvas that may
    /// be painted away from their masks.
    pub max_outside: f64,
    /// The share of pixels a clean pass may change away from the seams.
    /// Left out until the first real clean batch sets it; until then the
    /// change is shown and nothing fails on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_clean_change: Option<f64>,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            tries: 3,
            min_side: 1000,
            max_squeeze: 1.4,
            min_layout: 0.5,
            max_calm_detail: 0.15,
            min_match: 0.5,
            max_shift: 0.035,
            max_outside: 0.05,
            max_clean_change: None,
        }
    }
}

/// The settings file, `psy_ents/v4/pipeline.toml`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub check: Limits,
}

/// One check's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub ok: bool,
    /// What was measured, for the review page.
    pub measured: String,
    /// What is wrong, in words that also make sense to the model: it goes
    /// into the next try's prompt. Empty when the check passed.
    pub wrong: String,
}

impl Finding {
    fn new(ok: bool, measured: String, wrong: impl Into<String>) -> Self {
        Self {
            ok,
            measured,
            wrong: if ok { String::new() } else { wrong.into() },
        }
    }
}

/// One returned picture and what the scaffold says about it. Masks are the
/// size of the upload.
#[derive(Clone, Copy, Debug)]
pub struct Subject<'a> {
    pub flow: Flow,
    pub sent: Option<&'a RgbaImage>,
    pub result: &'a RgbaImage,
    /// Each figure that should be in the picture, by name, with its mask.
    pub figures: &'a [(String, GrayImage)],
    pub diagram: Option<&'a GrayImage>,
    pub front: Option<&'a GrayImage>,
    pub calm: Option<&'a GrayImage>,
    /// The eggs' mask, when the upload had eggs in it.
    pub eggs: Option<&'a GrayImage>,
    /// For a clean try: the share it changed away from the seams.
    pub changed: Option<f64>,
}

/// What the checks said, and the picture laid on the paint canvas.
#[derive(Clone, Debug)]
pub struct Checked {
    pub findings: Vec<Finding>,
    /// The picture on the canvas, lost eggs put back on top; the picture
    /// as it came for an item that sent nothing.
    pub paint: RgbaImage,
}

impl Checked {
    /// What was wrong, joined into one note; `None` when all checks passed.
    #[must_use]
    pub fn failed(&self) -> Option<String> {
        let wrong: Vec<&str> = self
            .findings
            .iter()
            .filter(|f| !f.ok)
            .map(|f| f.wrong.as_str())
            .collect();
        (!wrong.is_empty()).then(|| wrong.join("; "))
    }
}

/// Run every check that fits the picture's flow.
#[must_use]
pub fn check(subject: &Subject<'_>, limits: &Limits) -> Checked {
    let mut findings = vec![size(subject.result, limits)];
    let Some(sent) = subject.sent.filter(|_| subject.flow != Flow::Cast) else {
        // A cast sheet is a new layout, so there is nothing to compare.
        return Checked {
            findings,
            paint: subject.result.clone(),
        };
    };
    findings.push(shape(subject.result, sent, limits));
    let fitted = fit(subject.result, sent);
    findings.push(Finding::new(
        fitted.score >= limits.min_layout,
        format!("layout {:.2}", fitted.score),
        "the picture does not keep the layout of the attached picture",
    ));
    if matches!(subject.flow, Flow::Whole | Flow::Clean) {
        findings.push(Finding::new(
            fitted.placement == Placement::Stretched,
            format!("placement {:?}", fitted.placement).to_lowercase(),
            "only the middle of the attached picture was painted; paint all of it, edge to edge",
        ));
    }
    let mut paint = on_paper(fitted.picture);
    let (was, now) = (Small::new(sent), Small::new(&paint));
    if let Some(calm) = subject.calm.filter(|_| calm_counts(subject.flow)) {
        findings.extend(calm_check(subject, calm, &now, limits));
    }
    findings.extend(places(subject, &was, &now, limits));
    findings.extend(outside(subject, &now, limits));
    if let Some(eggs) = subject.eggs {
        findings.extend(put_eggs_back(&mut paint, sent, eggs, &was, &now, limits));
    }
    if let Some(changed) = subject.changed {
        let limit = limits.max_clean_change;
        findings.push(Finding::new(
            limit.is_none_or(|l| changed <= l),
            format!(
                "changed {:.1}% away from the seams{}",
                changed * 100.0,
                if limit.is_none() {
                    " (no limit yet)"
                } else {
                    ""
                }
            ),
            "too much was changed; keep everything but the seams and harsh lines exactly as it is",
        ));
    }
    Checked { findings, paint }
}

fn calm_counts(flow: Flow) -> bool {
    matches!(flow, Flow::Whole | Flow::Scene | Flow::Clean)
}

fn size(result: &RgbaImage, limits: &Limits) -> Finding {
    let (w, h) = result.dimensions();
    Finding::new(
        w.min(h) >= limits.min_side,
        format!("size {w} x {h}"),
        "the picture is too small to print",
    )
}

fn shape(result: &RgbaImage, sent: &RgbaImage, limits: &Limits) -> Finding {
    let aspect = |p: &RgbaImage| f64::from(p.width()) / f64::from(p.height().max(1));
    let ratio = aspect(result) / aspect(sent).max(f64::EPSILON);
    let squeeze = ratio.max(1.0 / ratio.max(f64::EPSILON));
    Finding::new(
        squeeze <= limits.max_squeeze,
        format!("squeeze {squeeze:.2}"),
        "the picture is the wrong shape; keep the wide shape of the attached picture",
    )
}

/// White paper where the picture doesn't reach.
fn on_paper(mut picture: RgbaImage) -> RgbaImage {
    for px in picture.pixels_mut().filter(|p| p.0[3] < 128) {
        *px = Rgba([255, 255, 255, 255]);
    }
    picture
}

/// A picture's small copies: sharp for detail, blurred for finding things.
#[derive(Debug)]
struct Small {
    sharp: RgbaImage,
    soft: RgbaImage,
}

impl Small {
    fn new(picture: &RgbaImage) -> Self {
        let (w, h) = small_size(picture.dimensions());
        let sharp = imageops::resize(picture, w, h, FilterType::Triangle);
        let soft = imageops::blur(&sharp, 2.0);
        Self { sharp, soft }
    }

    /// Whether each pixel is on a step in brightness.
    fn detail(&self) -> Vec<bool> {
        let gray = imageops::grayscale(&self.sharp);
        let (w, h) = gray.dimensions();
        let at = |x: u32, y: u32| f64::from(gray.get_pixel(x, y).0[0]);
        let mut out = Vec::with_capacity(w as usize * h as usize);
        for y in 0..h {
            for x in 0..w {
                let across = at((x + 1).min(w - 1), y) - at(x.saturating_sub(1), y);
                let down = at(x, (y + 1).min(h - 1)) - at(x, y.saturating_sub(1));
                out.push(across.hypot(down) / 2.0 > DETAIL_STEP);
            }
        }
        out
    }
}

fn small_size((w, h): (u32, u32)) -> (u32, u32) {
    let small_h = SMALL.min(h).max(1);
    let small_w = u32::try_from(u64::from(w) * u64::from(small_h) / u64::from(h.max(1)));
    (small_w.unwrap_or(1).max(1), small_h)
}

/// A mask on the small copy's grid; a pixel counts once a quarter of it is
/// covered, so thin parts survive.
fn small_mask(mask: &GrayImage) -> Vec<bool> {
    let (w, h) = small_size(mask.dimensions());
    imageops::resize(mask, w, h, FilterType::Triangle)
        .pixels()
        .map(|p| p.0[0] > 63)
        .collect()
}

#[expect(clippy::cast_precision_loss, reason = "a share of a small picture")]
fn share(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        0.0
    } else {
        part as f64 / whole as f64
    }
}

/// The calm area stays low in detail, apart from where the scaffold itself
/// puts a figure, the diagram or scenery in it.
fn calm_check(
    subject: &Subject<'_>,
    calm: &GrayImage,
    now: &Small,
    limits: &Limits,
) -> Option<Finding> {
    let (w, h) = now.sharp.dimensions();
    let mut area = small_mask(calm);
    let drawn = subject
        .figures
        .iter()
        .map(|(_, m)| m)
        .chain(subject.diagram)
        .chain(subject.front)
        .chain(subject.eggs);
    for mask in drawn {
        for (a, d) in area.iter_mut().zip(grow(&small_mask(mask), (w, h), 4)) {
            *a &= !d;
        }
    }
    let total = area.iter().filter(|a| **a).count();
    if total == 0 {
        return None;
    }
    let busy = now
        .detail()
        .iter()
        .zip(&area)
        .filter(|(d, a)| **d && **a)
        .count();
    let busy = share(busy, total);
    Some(Finding::new(
        busy <= limits.max_calm_detail,
        format!("calm area detail {:.1}%", busy * 100.0),
        "the area kept for the words has too much detail; keep it soft and plain",
    ))
}

/// How far something may move on the small copy, in pixels.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a share of a small picture's height"
)]
fn reach(height: u32, limits: &Limits) -> u32 {
    (f64::from(height) * limits.max_shift.clamp(0.0, 1.0)).round() as u32
}

fn found(spot: &Spot, limits: &Limits) -> bool {
    spot.score >= limits.min_match
}

/// Every figure (or the diagram) is still in its place: its patch of the
/// upload is found in the picture, no further off than the limit.
fn places(subject: &Subject<'_>, was: &Small, now: &Small, limits: &Limits) -> Option<Finding> {
    let pieces: Vec<(String, &GrayImage)> = match subject.flow {
        Flow::Cast | Flow::Scene => return None,
        Flow::Diagram => subject
            .diagram
            .map(|m| ("the diagram".to_owned(), m))
            .into_iter()
            .collect(),
        Flow::Whole | Flow::Figures | Flow::Clean => subject
            .figures
            .iter()
            .map(|(name, m)| (crate::batch::title_name(name), m))
            .collect(),
    };
    let (w, h) = was.soft.dimensions();
    let (mut measured, mut astray) = (Vec::new(), Vec::new());
    for (name, mask) in pieces {
        let area = grow(&small_mask(mask), (w, h), 4);
        let Some(spot) = locate::find(&was.soft, &now.soft, &area, reach(h, limits)) else {
            continue;
        };
        measured.push(format!(
            "{name} {:.2} (moved {}, {})",
            spot.score, spot.dx, spot.dy
        ));
        if !found(&spot, limits) {
            astray.push(name);
        }
    }
    if measured.is_empty() {
        return None;
    }
    Some(Finding::new(
        astray.is_empty(),
        measured.join(", "),
        format!(
            "{} moved, changed or went missing; keep the same poses, places and sizes",
            astray.join(", ")
        ),
    ))
}

/// Figures and diagrams are asked for on plain white, so anything painted
/// away from their masks was made up.
fn outside(subject: &Subject<'_>, now: &Small, limits: &Limits) -> Option<Finding> {
    let (w, h) = now.sharp.dimensions();
    let masks: Vec<&GrayImage> = match subject.flow {
        Flow::Figures => subject.figures.iter().map(|(_, m)| m).collect(),
        Flow::Diagram => subject.diagram.into_iter().collect(),
        _ => return None,
    };
    let mut allowed = vec![false; w as usize * h as usize];
    for mask in masks {
        for (a, m) in allowed.iter_mut().zip(small_mask(mask)) {
            *a |= m;
        }
    }
    let allowed = grow(&allowed, (w, h), reach(h, limits).max(1));
    let stray = now
        .sharp
        .pixels()
        .zip(&allowed)
        .filter(|(p, a)| !**a && p.0[..3].iter().any(|c| *c < PAPER))
        .count();
    let stray = share(stray, allowed.len());
    Some(Finding::new(
        stray <= limits.max_outside,
        format!("painted outside the masks {:.1}%", stray * 100.0),
        "something was painted on the white around it; leave the rest plain white",
    ))
}

/// Every egg the upload had is still at its place, or is put back on top
/// from the upload. A lost egg is never a failure: putting it back is
/// exact, and another try would cost Jim an upload.
fn put_eggs_back(
    paint: &mut RgbaImage,
    sent: &RgbaImage,
    eggs: &GrayImage,
    was: &Small,
    now: &Small,
    limits: &Limits,
) -> Vec<Finding> {
    if coverage(eggs) <= 0.0 {
        return Vec::new();
    }
    let size = was.soft.dimensions();
    let near = grow(&small_mask(eggs), size, 3);
    let (mut kept, mut lost) = (0_usize, 0_usize);
    for egg in locate::islands(&near, size) {
        let spot = locate::find(&was.soft, &now.soft, &egg, reach(size.1, limits));
        if spot.is_none_or(|s| found(&s, limits)) {
            kept += 1;
            continue;
        }
        lost += 1;
        let (w, h) = sent.dimensions();
        for (x, y, m) in eggs.enumerate_pixels() {
            let sx = u64::from(x) * u64::from(size.0) / u64::from(w.max(1));
            let sy = u64::from(y) * u64::from(size.1) / u64::from(h.max(1));
            let i = usize::try_from(sy * u64::from(size.0) + sx).unwrap_or(usize::MAX);
            if m.0[0] > 127 && egg.get(i) == Some(&true) && x < paint.width() && y < paint.height()
            {
                paint.put_pixel(x, y, *sent.get_pixel(x, y));
            }
        }
    }
    vec![Finding::new(
        true,
        format!("eggs {kept} found, {lost} put back"),
        "",
    )]
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
