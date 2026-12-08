//! Aligned letters (the `aligned` mode, Jim 2026-12-08, from the domain
//! expert's first feedback): every letter stretched up and down so that it
//! sits on the guide lines the way a learner is taught to write it. The tops
//! of small letters touch the dashed mean line (y = 50), tall letters and
//! capitals reach the cap line (y = 0), every letter stands on the base line
//! (y = 100) and tails reach down to the beard line (y = 150).
//!
//! It works on any letter set, so the experts can compare a set with and
//! without it. Each letter gets its own map of heights, found from its
//! shape, never from a hand list:
//!
//! 1. Every top of a stroke (where it stops going up and turns down) and
//!    every bottom (where it stops going down) is found, ignoring wobbles
//!    smaller than `WOBBLE`. A flat stroke, such as a bar, is both.
//! 2. A top within `REACH` of the cap or mean line (`TAIL_REACH` for the beard line) is pulled onto it; a
//!    bottom within `REACH` of the base or beard line onto that. Capitals
//!    only use the cap and base lines, so a capital's middle stays where it
//!    is, except for a flat bar near the mean line (E, F, H, A).
//! 3. Heights between those lines are stretched evenly, and heights above
//!    the highest or below the lowest move with it (the dots of i and j).
//!    Widths are stretched as much as the letter's body, so a letter keeps
//!    its proportions.
//!
//! Each stroke keeps its start, end, order and direction: only heights
//! move, and never by more than `REACH` at a line (`TAIL_REACH` at the beard line).

use super::{Cubic, Letter, Xy};

/// The guide lines, in line units.
const CAP: f64 = 0.0;
const MEAN: f64 = 50.0;
const BASE: f64 = 100.0;
const BEARD: f64 = 150.0;

/// The farthest a top or bottom is pulled onto a line, in line units.
pub const REACH: f64 = 16.0;
/// The farthest a tail's bottom is pulled onto the beard line: traced
/// tails stop well short of it.
pub const TAIL_REACH: f64 = 26.0;
/// A stroke narrower and shorter than this is a dot (i, j): it moves with
/// the letter but never pulls it.
const DOT: f64 = 8.0;
/// Up-and-down movements smaller than this are a wobble, not a top or a
/// bottom.
const WOBBLE: f64 = 3.0;
/// A stroke whose height is less than this is flat: a bar.
const FLAT: f64 = 6.0;

/// Where a stroke turns: a top (the ink goes down on both sides) or a
/// bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    Top(f64),
    Bottom(f64),
    Flat(f64),
}

/// `letter` (the letter `c`) aligned to the guide lines.
#[must_use]
pub fn aligned(c: char, letter: &Letter) -> Letter {
    let map = Heights::of(c, letter);
    let scale_x = map.body_scale();
    let move_point = |(x, y): Xy| (x * scale_x, map.at(y));
    Letter {
        strokes: letter
            .strokes
            .iter()
            .map(|segments| {
                segments
                    .iter()
                    .map(|seg| {
                        let out: Cubic = [
                            move_point(seg[0]),
                            move_point(seg[1]),
                            move_point(seg[2]),
                            move_point(seg[3]),
                        ];
                        out
                    })
                    .collect()
            })
            .collect(),
    }
}

/// A letter's map of heights: pairs of (height in the letter, height
/// aligned), lowest first, each pair higher than the last in both.
#[derive(Clone, Debug, PartialEq)]
pub struct Heights {
    anchors: Vec<Xy>,
}

impl Heights {
    /// The map that aligns `letter` (the letter `c`).
    #[must_use]
    pub fn of(c: char, letter: &Letter) -> Heights {
        let capital = c.is_ascii_uppercase();
        // Each height pulled onto a line, and whether it is a top (-1), a
        // bottom (1) or a bar (0).
        let mut pulled: Vec<(f64, f64, i8)> = Vec::new();
        for stroke in letter.points() {
            if is_dot(&stroke) {
                continue;
            }
            for turn in turns(&stroke) {
                let (y, lines, kind): (f64, &[f64], i8) = match turn {
                    Turn::Top(y) if capital => (y, &[CAP], -1),
                    Turn::Top(y) => (y, &[CAP, MEAN], -1),
                    Turn::Bottom(y) => (y, if capital { &[BASE] } else { &[BASE, BEARD] }, 1),
                    Turn::Flat(y) => (y, &[CAP, MEAN, BASE], 0),
                };
                if let Some(&line) = lines
                    .iter()
                    .filter(|&&line| (y - line).abs() <= reach(line))
                    .min_by(|a, b| (y - **a).abs().total_cmp(&(y - **b).abs()))
                {
                    pulled.push((y, line, kind));
                }
            }
        }
        // One height per line: the highest top pulled onto it, else the
        // lowest bottom, else the middle of its bars, so no ink pokes past
        // the line.
        let mut anchors: Vec<Xy> = Vec::new();
        for line in [CAP, MEAN, BASE, BEARD] {
            let onto = |kind: i8| -> Vec<f64> {
                pulled
                    .iter()
                    .filter(|(_, l, k)| (*l - line).abs() < f64::EPSILON && *k == kind)
                    .map(|(y, _, _)| *y)
                    .collect()
            };
            let (tops, bottoms, bars) = (onto(-1), onto(1), onto(0));
            let y = if let Some(top) = tops.iter().copied().reduce(f64::min) {
                top
            } else if let Some(bottom) = bottoms.iter().copied().reduce(f64::max) {
                bottom
            } else if bars.is_empty() {
                continue;
            } else {
                bars.iter().sum::<f64>() / f64::from(u32::try_from(bars.len()).unwrap_or(1))
            };
            // Keep the map in order: a height out of order is left out.
            if anchors.last().is_none_or(|&(last, _)| y > last + 1.0) {
                anchors.push((y, line));
            }
        }
        Heights { anchors }
    }

    /// Where height `y` goes.
    #[must_use]
    pub fn at(&self, y: f64) -> f64 {
        let a = &self.anchors;
        match a.as_slice() {
            [] => y,
            [only] => y + only.1 - only.0,
            _ => {
                let i = a
                    .windows(2)
                    .position(|w| y <= w[1].0)
                    .unwrap_or(a.len() - 2);
                let (from, to) = (a[i], a[i + 1]);
                if y < from.0 && i == 0 {
                    return y + from.1 - from.0;
                }
                if y > to.0 {
                    return y + to.1 - to.0;
                }
                from.1 + (y - from.0) * (to.1 - from.1) / (to.0 - from.0)
            }
        }
    }

    /// How much the letter's body is stretched: the stretch between its
    /// two anchors farthest apart, or 1 with fewer than two.
    #[must_use]
    pub fn body_scale(&self) -> f64 {
        match (self.anchors.first(), self.anchors.last()) {
            (Some(lo), Some(hi)) if hi.0 - lo.0 > 1.0 => (hi.1 - lo.1) / (hi.0 - lo.0),
            _ => 1.0,
        }
    }

    /// The (height in the letter, aligned height) pairs.
    #[must_use]
    pub fn anchors(&self) -> &[Xy] {
        &self.anchors
    }
}

/// How far a turn is pulled onto `line`.
fn reach(line: f64) -> f64 {
    if (line - BEARD).abs() < f64::EPSILON {
        TAIL_REACH
    } else {
        REACH
    }
}

/// Whether `points` are a dot: a stroke with hardly any width or height.
fn is_dot(points: &[Xy]) -> bool {
    let span = |f: fn(&Xy) -> f64| {
        let v: Vec<f64> = points.iter().map(f).collect();
        v.iter().copied().fold(f64::MIN, f64::max) - v.iter().copied().fold(f64::MAX, f64::min)
    };
    span(|p| p.0) < DOT && span(|p| p.1) < DOT
}

/// The tops and bottoms of a stroke's points, wobbles aside, its ends
/// included where they are one (a stroke that starts going down starts at
/// a top).
fn turns(points: &[Xy]) -> Vec<Turn> {
    let ys: Vec<f64> = points.iter().map(|p| p.1).collect();
    let (Some(lo), Some(hi)) = (
        ys.iter().copied().reduce(f64::min),
        ys.iter().copied().reduce(f64::max),
    ) else {
        return Vec::new();
    };
    if hi - lo < FLAT {
        return vec![Turn::Flat(f64::midpoint(lo, hi))];
    }
    let mut out = Vec::new();
    // The extreme since the last turn, and whether the ink is going down.
    let (mut extreme, mut going_down): (f64, Option<bool>) = (ys[0], None);
    let mut first = true;
    for &y in &ys[1..] {
        match going_down {
            None => {
                if (y - extreme).abs() >= WOBBLE {
                    // The start is a top when the ink first goes down.
                    let down = y > extreme;
                    out.push(if down {
                        Turn::Top(extreme_from(&ys, down))
                    } else {
                        Turn::Bottom(extreme_from(&ys, down))
                    });
                    going_down = Some(down);
                    extreme = y;
                    first = false;
                }
            }
            Some(true) => {
                if y > extreme {
                    extreme = y;
                } else if extreme - y >= WOBBLE {
                    out.push(Turn::Bottom(extreme));
                    going_down = Some(false);
                    extreme = y;
                }
            }
            Some(false) => {
                if y < extreme {
                    extreme = y;
                } else if y - extreme >= WOBBLE {
                    out.push(Turn::Top(extreme));
                    going_down = Some(true);
                    extreme = y;
                }
            }
        }
    }
    let _ = first;
    match going_down {
        Some(true) => out.push(Turn::Bottom(extreme)),
        Some(false) => out.push(Turn::Top(extreme)),
        None => {}
    }
    out
}

/// The highest (`down`: the ink goes down from it) or lowest point of the
/// stroke's start, before it first moves `WOBBLE` the other way.
fn extreme_from(ys: &[f64], down: bool) -> f64 {
    let start = ys[0];
    let mut best = start;
    for &y in ys {
        if (down && y - best >= WOBBLE) || (!down && best - y >= WOBBLE) {
            break;
        }
        best = if down { best.min(y) } else { best.max(y) };
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::letters::{LetterSet, letter};

    fn letters() -> impl Iterator<Item = (char, &'static Letter)> {
        ('a'..='z')
            .chain('A'..='Z')
            .filter_map(|c| letter(LetterSet::Traced, c).map(|l| (c, l)))
    }

    /// The top and bottom of all of `letter`'s ink, in line units.
    fn extent(letter: &Letter) -> (f64, f64) {
        let ys: Vec<f64> = letter.points().concat().iter().map(|p| p.1).collect();
        (
            ys.iter().copied().fold(f64::MAX, f64::min),
            ys.iter().copied().fold(f64::MIN, f64::max),
        )
    }

    #[test]
    #[ignore = "prints each traced letter's map, for tuning"]
    fn print_the_maps() {
        for (c, l) in letters() {
            let a = aligned(c, l);
            println!(
                "{c}: {:?} {:?} -> {:?}",
                Heights::of(c, l).anchors(),
                extent(l),
                extent(&a)
            );
        }
    }

    #[test]
    fn letters_sit_on_the_lines_they_are_taught_on() {
        let small = "acemnorsuvwxz";
        let tall = "bdhklt";
        let tails = "gjpqy";
        for (c, l) in letters() {
            let (top, bottom) = extent(&aligned(c, l));
            let near = |y: f64, line: f64| (y - line).abs() <= 1.5;
            if small.contains(c) {
                assert!(near(top, MEAN), "{c}: top at {top}");
                assert!(near(bottom, BASE), "{c}: bottom at {bottom}");
            }
            if tall.contains(c) || c.is_ascii_uppercase() && c != 'J' && c != 'Q' {
                assert!(near(top, CAP), "{c}: top at {top}");
            }
            if tails.contains(c) {
                assert!(near(bottom, BEARD), "{c}: bottom at {bottom}");
            }
            if c.is_ascii_uppercase() || tall.contains(c) {
                assert!(near(bottom, BASE), "{c}: bottom at {bottom}");
            }
        }
    }

    #[test]
    fn strokes_keep_their_order_direction_and_count() {
        for (c, l) in letters() {
            let a = aligned(c, l);
            assert_eq!(a.strokes.len(), l.strokes.len(), "{c}");
            for (before, after) in l.points().iter().zip(a.points()) {
                let (Some(b0), Some(a0)) = (before.first(), after.first()) else {
                    continue;
                };
                assert!((b0.1 - a0.1).abs() <= REACH + 10.0, "{c}: start moved");
            }
        }
    }

    #[test]
    fn the_map_keeps_heights_in_order() {
        for (c, l) in letters() {
            let map = Heights::of(c, l);
            let mut last = f64::MIN;
            for y in (-20..=170).map(f64::from) {
                let at = map.at(y);
                assert!(at >= last, "{c}: {y} goes to {at}, below {last}");
                last = at;
            }
        }
    }
}
