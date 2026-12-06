//! The letters as curves: one SVG file per letter in `tracing/letters/`
//! (`lower-a.svg` to `upper-z.svg`), design section 1 of the tracing
//! accuracy plan (`docs/plans/2026-12-tracing-accuracy.md`).
//!
//! Each file has one `<path>` per stroke, in the order the strokes are
//! written; a path runs the way its stroke is drawn. A path uses only "move
//! to" and cubic Bézier commands, in line units: cap line at y = 0, base
//! line at y = 100, leftmost ink at x = 0. A domain expert can open a file
//! in a browser or a drawing tool, and a change to one letter is a small
//! diff. The first set was fitted from `patterns.json` by `fit.rs`; the
//! files are the truth from then on.
//!
//! The `curves` check reads the letters from here. The app's demonstration
//! still draws `patterns.json` until phase 4 of the plan.

mod files;
#[cfg(test)]
mod fit;
mod layout;
#[cfg(test)]
mod sheet;
mod svg;

pub use layout::demonstration_json;
#[cfg(test)]
mod tests;

use crate::tracing_check::{Boundary, Path, Point};
use std::sync::LazyLock;

/// A point in line units, (x, y).
pub type Xy = (f64, f64);

/// A cubic Bézier segment: start, two control points, end.
pub type Cubic = [Xy; 4];

/// One letter: its strokes in writing order, each a run of joined cubic
/// segments.
#[derive(Clone, Debug, PartialEq)]
pub struct Letter {
    pub strokes: Vec<Vec<Cubic>>,
}

/// Points each segment is flattened to for the checks; they resample by
/// length anyway, so this only needs to follow the curve closely.
const POINTS_PER_SEGMENT: u32 = 16;

static LETTERS: LazyLock<Vec<(char, Letter)>> = LazyLock::new(|| {
    files::FILES
        .iter()
        .filter_map(|&(c, file)| svg::parse(file).ok().map(|l| (c, l)))
        .collect()
});

/// The letter `c`, when there is a file for it that parses.
pub fn letter(c: char) -> Option<&'static Letter> {
    LETTERS
        .iter()
        .find(|(l, _)| *l == c)
        .map(|(_, letter)| letter)
}

impl Letter {
    /// Each stroke as points along its curves, in line units.
    #[must_use]
    pub fn points(&self) -> Vec<Vec<Xy>> {
        self.strokes
            .iter()
            .map(|segments| {
                let mut out = Vec::new();
                for (i, seg) in segments.iter().enumerate() {
                    // A joined run: each segment starts where the last ended.
                    let first = u32::from(i > 0);
                    out.extend(
                        (first..=POINTS_PER_SEGMENT)
                            .map(|k| point_at(seg, f64::from(k) / f64::from(POINTS_PER_SEGMENT))),
                    );
                }
                out
            })
            .collect()
    }

    /// The letter as a pattern the checks take: points on guide lines that
    /// are the line units themselves.
    #[must_use]
    pub fn as_path(&self) -> Path {
        let mut path = Vec::new();
        for stroke in self.points() {
            let last = stroke.len().saturating_sub(1);
            for (i, (x, y)) in stroke.into_iter().enumerate() {
                let kind = match i {
                    0 => Some("start".to_owned()),
                    i if i == last => Some("end".to_owned()),
                    _ => None,
                };
                path.push(Point { x, y, kind });
            }
        }
        Path {
            boundary: Boundary {
                cap_line: 0.0,
                base_line: 100.0,
            },
            path,
        }
    }
}

/// The letters of `expression` as patterns, or `None` when one has no file.
#[must_use]
pub fn patterns(expression: &str) -> Option<Vec<Path>> {
    let paths: Option<Vec<Path>> = expression
        .chars()
        .map(|c| letter(c).map(Letter::as_path))
        .collect();
    paths.filter(|p| !p.is_empty())
}

/// The point at `t` (0 to 1) along a cubic segment.
#[must_use]
pub fn point_at(seg: &Cubic, t: f64) -> Xy {
    let rest = 1.0 - t;
    // The Bernstein weights of the four points.
    let weights = [
        rest * rest * rest,
        3.0 * rest * rest * t,
        3.0 * rest * t * t,
        t * t * t,
    ];
    seg.iter()
        .zip(weights)
        .fold((0.0, 0.0), |(x, y), (p, w)| (x + w * p.0, y + w * p.1))
}
