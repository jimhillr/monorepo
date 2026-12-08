//! Draws the ideal letter set (`tracing/ideal-letters/`) from the hand list
//! `tracing/ideal-letters/design.txt` (Jim, 2026-12-08: "use the ideal term
//! for something in which it looks and feels like a computer font but still
//! has the same stroke start and end and directions"). The list says, for
//! each stroke, its lines and the parts of ovals it is made of, drawn on the
//! guide lines; this turns them into the cubic Bézier curves every letter
//! file holds.
//!
//! Generated, never edited by hand: a test fails when the files are out of
//! date. After changing `design.txt`, rewrite them with
//! `UPDATE_IDEAL_LETTERS=1 cargo test ideal_letters` in `tracing`, then give
//! the set a new lettering version (`versions.rs`).

use super::aligned::aligned;
use super::fit::{file_stem, title};
use super::{Cubic, Letter, LetterSet, Xy, folder, letter, point_at, svg};

/// How much squarer than an ellipse an oval is: its control points sit this
/// much farther out than an ellipse's, as a font's bowls do.
const SQUARENESS: f64 = 1.1;
/// The farthest an oval may start from where its stroke is, in line units.
const JOIN: f64 = 0.6;

/// Every letter's strokes, from `design.txt`.
fn read_design(text: &str) -> Result<Vec<(char, Letter)>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let at = |e: String| format!("design.txt line {}: {e}", n + 1);
        let (c, strokes) = line
            .split_once(':')
            .ok_or_else(|| at("no \"letter:\"".to_owned()))?;
        let mut chars = c.trim().chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return Err(at(format!("{c:?} isn't one letter")));
        };
        let strokes = strokes
            .split('|')
            .map(read_stroke)
            .collect::<Result<Vec<_>, _>>()
            .map_err(at)?;
        out.push((c, flush_left(&Letter { strokes })));
    }
    Ok(out)
}

/// A point written `x,y`.
fn point(token: Option<&str>) -> Result<Xy, String> {
    let token = token.ok_or("a point is missing")?;
    let (x, y) = token
        .split_once(',')
        .ok_or_else(|| format!("{token:?} isn't x,y"))?;
    match (x.parse::<f64>(), y.parse::<f64>()) {
        (Ok(x), Ok(y)) => Ok((x, y)),
        _ => Err(format!("{token:?} isn't x,y")),
    }
}

/// A number, such as an angle.
fn number(token: Option<&str>) -> Result<f64, String> {
    let token = token.ok_or("a number is missing")?;
    token
        .parse::<f64>()
        .map_err(|_| format!("{token:?} isn't a number"))
}

/// One stroke: `M x,y` and its pieces.
fn read_stroke(text: &str) -> Result<Vec<Cubic>, String> {
    let mut tokens = text.split_whitespace();
    if tokens.next() != Some("M") {
        return Err("a stroke starts with M".to_owned());
    }
    let mut at = point(tokens.next())?;
    let mut out: Vec<Cubic> = Vec::new();
    while let Some(kind) = tokens.next() {
        match kind {
            "L" => {
                let to = point(tokens.next())?;
                out.push(line(at, to));
                at = to;
            }
            "E" => {
                let center = point(tokens.next())?;
                let radii = point(tokens.next())?;
                let (from, to) = (number(tokens.next())?, number(tokens.next())?);
                let start = on_oval(center, radii, from);
                if distance(start, at) > JOIN {
                    return Err(format!(
                        "the oval starts at {start:?}, not where the stroke is, {at:?}"
                    ));
                }
                let arc = oval(center, radii, from, to);
                if let Some(last) = arc.last() {
                    at = last[3];
                }
                out.extend(arc);
            }
            _ => return Err(format!("{kind:?} isn't L or E")),
        }
    }
    if out.is_empty() {
        return Err("a stroke with no pieces".to_owned());
    }
    Ok(out)
}

fn distance(a: Xy, b: Xy) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// A straight line as a cubic segment, its control points a third of the
/// way along.
fn line(a: Xy, b: Xy) -> Cubic {
    let at = |t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    [a, at(1.0 / 3.0), at(2.0 / 3.0), b]
}

/// The point at `degrees` on the oval.
fn on_oval(center: Xy, radii: Xy, degrees: f64) -> Xy {
    let a = degrees.to_radians();
    (center.0 + radii.0 * a.cos(), center.1 + radii.1 * a.sin())
}

/// Part of an oval from `from` to `to` degrees, cut at its top, bottom and
/// sides (so the squarer curve never pokes past a guide line it touches),
/// its control points `SQUARENESS` times farther out than an ellipse's.
fn oval(center: Xy, radii: Xy, from: f64, to: f64) -> Vec<Cubic> {
    let up = to > from;
    // The cuts: `from`, each multiple of 90 degrees strictly between, `to`.
    let mut cuts = vec![from];
    let mut q = if up {
        (from / 90.0).floor() + 1.0
    } else {
        (from / 90.0).ceil() - 1.0
    };
    while (up && q * 90.0 < to - 1e-9) || (!up && q * 90.0 > to + 1e-9) {
        cuts.push(q * 90.0);
        q += if up { 1.0 } else { -1.0 };
    }
    cuts.push(to);
    // The direction of travel at an angle, as a step along the oval.
    let tangent = |degrees: f64| {
        let a = degrees.to_radians();
        (-radii.0 * a.sin(), radii.1 * a.cos())
    };
    cuts.windows(2)
        .filter(|w| (w[1] - w[0]).abs() > 1e-9)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let k = SQUARENESS * 4.0 / 3.0 * ((b - a).to_radians() / 4.0).tan();
            let (p0, p3) = (on_oval(center, radii, a), on_oval(center, radii, b));
            let (t0, t3) = (tangent(a), tangent(b));
            [
                p0,
                (p0.0 + k * t0.0, p0.1 + k * t0.1),
                (p3.0 - k * t3.0, p3.1 - k * t3.1),
                p3,
            ]
        })
        .collect()
}

/// `letter` moved sideways so its leftmost ink is at x = 0, as in every
/// letter file.
fn flush_left(letter: &Letter) -> Letter {
    let left = letter
        .points()
        .concat()
        .iter()
        .map(|p| p.0)
        .fold(f64::INFINITY, f64::min);
    let shift = |p: Xy| (p.0 - left, p.1);
    Letter {
        strokes: letter
            .strokes
            .iter()
            .map(|s| s.iter().map(|seg| seg.map(shift)).collect())
            .collect(),
    }
}

/// What a person opening an ideal file reads as its title.
fn ideal_title(c: char) -> String {
    format!("{}, ideal", title(c))
}

fn design() -> Vec<(char, Letter)> {
    read_design(include_str!("../../../ideal-letters/design.txt")).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn ideal_letters_are_current() {
    let letters = design();
    let dir = folder(LetterSet::Ideal);
    let update = std::env::var_os("UPDATE_IDEAL_LETTERS").is_some();
    let mut stale = Vec::new();
    for (c, l) in &letters {
        let file = format!("{dir}/{}.svg", file_stem(*c));
        let fresh = svg::write(l, &ideal_title(*c));
        if update && let Err(e) = std::fs::write(&file, &fresh) {
            panic!("can't write {file}: {e}");
        }
        if std::fs::read_to_string(&file).unwrap_or_default() != fresh {
            stale.push(*c);
        }
    }
    assert!(
        stale.is_empty(),
        "ideal-letters/ is out of date for {stale:?}: run \
         UPDATE_IDEAL_LETTERS=1 cargo test ideal_letters"
    );
}

#[test]
fn every_letter_is_designed_once() {
    let letters = design();
    let mut chars: Vec<char> = letters.iter().map(|(c, _)| *c).collect();
    chars.sort_unstable();
    let mut want: Vec<char> = ('A'..='Z').chain('a'..='z').collect();
    want.sort_unstable();
    assert_eq!(chars, want);
}

/// The farthest an ideal stroke starts or ends from the traced stroke
/// aligned to the guide lines (`aligned.rs`), in line units: the ideal
/// letters are drawn on the lines, so they are compared with the traced
/// ones put there too.
const ENDS_APART: f64 = 17.0;

/// Twice the area a stroke's points wind round, signed: positive when the
/// stroke turns clockwise on the screen.
fn winding(points: &[Xy]) -> f64 {
    points
        .windows(2)
        .map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1)
        .sum()
}

#[test]
fn ideal_strokes_start_end_and_run_as_the_traced_ones_do() {
    for (c, ideal) in design() {
        let Some(traced) = letter(LetterSet::Traced, c) else {
            panic!("{c}: no traced letter");
        };
        let traced = aligned(c, traced);
        assert_eq!(ideal.strokes.len(), traced.strokes.len(), "{c}: strokes");
        // The traced letter put where the ideal one sits sideways.
        let left = |l: &Letter| {
            l.points()
                .concat()
                .iter()
                .map(|p| p.0)
                .fold(f64::INFINITY, f64::min)
        };
        let dx = left(&ideal) - left(&traced);
        for (n, (i, t)) in ideal.points().iter().zip(traced.points()).enumerate() {
            let t: Vec<Xy> = t.iter().map(|p| (p.0 + dx, p.1)).collect();
            let (Some(i0), Some(t0), Some(i1), Some(t1)) =
                (i.first(), t.first(), i.last(), t.last())
            else {
                continue;
            };
            assert!(
                distance(*i0, *t0) <= ENDS_APART,
                "{c} stroke {}: starts at {i0:?}, traced {t0:?}",
                n + 1
            );
            assert!(
                distance(*i1, *t1) <= ENDS_APART,
                "{c} stroke {}: ends at {i1:?}, traced {t1:?}",
                n + 1
            );
            // A loop (an o) turns the same way round.
            let (wi, wt) = (winding(i), winding(&t));
            if wi.abs() > 800.0 && wt.abs() > 800.0 {
                assert!(
                    wi.signum() == wt.signum(),
                    "{c} stroke {}: turns the other way",
                    n + 1
                );
            }
        }
    }
}

#[test]
fn strokes_that_go_back_over_themselves_lie_on_one_line() {
    // d goes up its stem and back down it; the two must be one line.
    let Some(d) = design()
        .into_iter()
        .find(|(c, _)| *c == 'd')
        .map(|(_, l)| l)
    else {
        panic!("no d");
    };
    let stem: Vec<Xy> = d.strokes[0]
        .iter()
        .rev()
        .take(2)
        .flat_map(|seg| [seg[0], seg[3]])
        .collect();
    let xs: Vec<f64> = stem.iter().map(|p| p.0).collect();
    for x in &xs {
        assert!((x - xs[0]).abs() < 0.01, "d's stem: {xs:?}");
    }
}

#[test]
fn small_letters_reach_the_mean_line_and_tails_the_beard_line() {
    let extent = |l: &Letter| {
        let ys: Vec<f64> = l.points().concat().iter().map(|p| p.1).collect();
        (
            ys.iter().copied().fold(f64::MAX, f64::min),
            ys.iter().copied().fold(f64::MIN, f64::max),
        )
    };
    for (c, l) in design() {
        let (top, bottom) = extent(&l);
        let near = |y: f64, line: f64| (y - line).abs() <= 0.5;
        if "acemnorsuvwxz".contains(c) {
            assert!(
                near(top, 50.0) && near(bottom, 100.0),
                "{c}: {top} to {bottom}"
            );
        }
        if "bdhklt".contains(c) || (c.is_ascii_uppercase() && c != 'Q') {
            assert!(near(top, 0.0), "{c}: top {top}");
        }
        if "gjpqy".contains(c) {
            assert!(near(bottom, 150.0), "{c}: bottom {bottom}");
        }
    }
}

#[test]
fn design_txt_reads_and_says_what_is_wrong() {
    assert!(read_design("l: M 0,0 L 0,100").is_ok());
    assert!(read_design("o: M 36,75 E 18,75 18,25 0 360").is_ok());
    for bad in [
        "l M 0,0 L 0,100",
        "lo: M 0,0 L 0,100",
        "l: L 0,100",
        "l: M 0,0",
        "l: M 0,0 L 0",
        "l: M 0,0 X 1,1",
        "o: M 0,0 E 18,75 18,25 0 360",
        "o: M 36,75 E 18,75 18,25 0",
    ] {
        assert!(read_design(bad).is_err(), "{bad}");
    }
}

#[test]
fn an_oval_is_closed_and_smooth() {
    let o = oval((18.0, 75.0), (18.0, 25.0), 0.0, 360.0);
    assert_eq!(o.len(), 4);
    let (first, last) = (o[0][0], o[3][3]);
    assert!(distance(first, last) < 1e-9);
    // Each join's control points lie on one line through it.
    for w in o.windows(2) {
        let (a, j, b) = (w[0][2], w[0][3], w[1][1]);
        let cross = (j.0 - a.0) * (b.1 - j.1) - (j.1 - a.1) * (b.0 - j.0);
        assert!(cross.abs() < 1e-6);
    }
    assert!((point_at(&o[0], 0.5).0 - 18.0).abs() > 10.0);
}
