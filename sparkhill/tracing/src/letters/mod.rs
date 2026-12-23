//! The letters as curves: one SVG file per letter in `tracing/letters/`
//! (`lower-a.svg` to `upper-z.svg`), design section 1 of the tracing
//! accuracy plan (`docs/plans/2026-12-tracing-accuracy.md`), and the same
//! letters made rigid in `tracing/rigid-letters/` (`rigid/`) and drawn like a
//! font's in `tracing/ideal-letters/` (`ideal/`), see `set.rs`.
//!
//! Each file has one `<path>` per stroke, in the order the strokes are
//! written; a path runs the way its stroke is drawn. A path uses only "move
//! to" and cubic Bézier commands, in line units: cap line at y = 0, base
//! line at y = 100, leftmost ink at x = 0. A domain expert can open a file
//! in a browser or a drawing tool, and a change to one letter is a small
//! diff. The first set was fitted from `patterns.json` by `fit.rs`; the
//! files are the truth from then on.
//!
//! The demonstration, the `curves` check and the letters font read the
//! letters from here, from the set the `letters` mode picks.

pub mod aligned;
mod files;
#[cfg(test)]
mod fit;
#[cfg(test)]
mod ideal;
mod layout;
#[cfg(test)]
mod rigid;
mod set;
pub mod sheet;
mod svg;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod versions;

pub use layout::demonstration_json;
#[cfg(test)]
pub use layout::laid_out;
pub use set::{ALIGNED, LETTER_SET, LetterSet, Lettering, Letters};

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

/// The letters of a set that parse.
fn parsed(set: LetterSet) -> Vec<(char, Letter)> {
    files::files(set)
        .iter()
        .filter_map(|&(c, file)| svg::parse(file).ok().map(|l| (c, l)))
        .collect()
}

/// Every set's letters that parse, in `LetterSet::ALL`'s order, as they
/// are and aligned to the guide lines.
static PARSED: LazyLock<Vec<Vec<(char, Letter)>>> =
    LazyLock::new(|| LetterSet::ALL.into_iter().map(parsed).collect());
static ALIGNED_SETS: LazyLock<Vec<Vec<(char, Letter)>>> =
    LazyLock::new(|| PARSED.iter().map(|set| aligned_all(set)).collect());

/// `letters`, each aligned to the guide lines.
fn aligned_all(letters: &[(char, Letter)]) -> Vec<(char, Letter)> {
    letters
        .iter()
        .map(|(c, l)| (*c, aligned::aligned(*c, l)))
        .collect()
}

/// The file name for `c`: `lower-a` or `upper-a`.
#[must_use]
pub fn file_stem(c: char) -> String {
    let case = if c.is_uppercase() { "upper" } else { "lower" };
    format!("{case}-{}", c.to_ascii_lowercase())
}

/// The letter `c` in `letters` (a set, aligned or not), when there is a
/// file for it that parses.
#[must_use]
pub fn letter(letters: impl Into<Letters>, c: char) -> Option<&'static Letter> {
    let letters = letters.into();
    let sets = if letters.aligned {
        &ALIGNED_SETS
    } else {
        &PARSED
    };
    let i = LetterSet::ALL.iter().position(|s| *s == letters.set)?;
    sets.get(i)?
        .iter()
        .find(|(l, _)| *l == c)
        .map(|(_, letter)| letter)
}

#[cfg(test)]
/// The folder that holds `set`'s files.
#[must_use]
pub fn folder(set: LetterSet) -> String {
    let dir = match set {
        LetterSet::Traced => "letters",
        LetterSet::Rigid => "rigid-letters",
        LetterSet::Ideal => "ideal-letters",
    };
    format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"))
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

/// The letters of `expression` in `letters` as patterns, or `None` when one
/// has no file.
#[must_use]
pub fn patterns(letters: impl Into<Letters>, expression: &str) -> Option<Vec<Path>> {
    let set = letters.into();
    let paths: Option<Vec<Path>> = expression
        .chars()
        .map(|c| letter(set, c).map(Letter::as_path))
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
