//! Makes the rigid letter set (`tracing/rigid-letters/`) from the traced
//! one (`tracing/letters/`) and the hand list in
//! `tracing/rigid-letters/shapes.txt`, which says which parts of each
//! stroke are straight lines, which are arcs of a circle and which are
//! other smooth curves (Jim, 2026-12-06: "a second set that follows the
//! start and end points of the existing but makes all the straight lines
//! straight and curves perfect circles where normal for English
//! lettering").
//!
//! Generated, never edited by hand: a test fails when the files are out of
//! date. After changing a traced letter or `shapes.txt`, rewrite them with
//! `UPDATE_RIGID_LETTERS=1 cargo test rigid_letters` in `tracing`, then
//! give the rigid set a new lettering version (`versions.rs`).

mod oval;
mod shapes;

use super::fit::{file_stem, title};
use super::{Cubic, Letter, LetterSet, Xy, folder, letter, point_at, svg};

/// Points each traced segment is sampled at to find anchors and fit.
const SAMPLES: u32 = 200;
/// The farthest a piece's end, as written in `shapes.txt`, may be from the
/// traced stroke, in line units.
const SNAP: f64 = 6.0;

/// The kinds of piece a stroke is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// A straight line.
    Line,
    /// An arc of a perfect circle.
    Arc,
    /// An arc of an oval, for round capitals a circle would squash.
    Oval,
    /// A smooth curve.
    Smooth,
    /// The traced curve as it is (a dot); only as a whole stroke.
    Keep,
}

/// One piece of a stroke as `shapes.txt` writes it: its kind, and the point
/// near the traced stroke where it ends (none for the last piece).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    kind: Kind,
    until: Option<Xy>,
}

/// A letter and its strokes, each a list of pieces.
type Shape = (char, Vec<Vec<Piece>>);

/// Every letter's strokes, each its pieces, from `shapes.txt`.
fn read_shapes(text: &str) -> Result<Vec<Shape>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        let at = |e: String| format!("shapes.txt line {}: {e}", n + 1);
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
        out.push((c, strokes));
    }
    Ok(out)
}

/// One stroke's pieces: kinds `L`, `A`, `O`, `S` or `K`, each but the last
/// followed by `x,y`.
fn read_stroke(text: &str) -> Result<Vec<Piece>, String> {
    let mut pieces: Vec<Piece> = Vec::new();
    for token in text.split_whitespace() {
        if let Some((x, y)) = token.split_once(',') {
            let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>()) else {
                return Err(format!("{token:?} isn't a point"));
            };
            match pieces.last_mut() {
                Some(p) if p.until.is_none() => p.until = Some((x, y)),
                _ => return Err(format!("{token:?} has no piece before it")),
            }
            continue;
        }
        let kind = match token {
            "L" => Kind::Line,
            "A" => Kind::Arc,
            "O" => Kind::Oval,
            "S" => Kind::Smooth,
            "K" => Kind::Keep,
            _ => return Err(format!("{token:?} isn't L, A, O, S, K or a point")),
        };
        if let Some(p) = pieces.last()
            && p.until.is_none()
        {
            return Err(format!("the piece before {token} has no end point"));
        }
        pieces.push(Piece { kind, until: None });
    }
    match pieces.last() {
        None => Err("a stroke with no pieces".to_owned()),
        Some(p) if p.until.is_some() => {
            Err("the last piece ends where the stroke ends: drop its point".to_owned())
        }
        _ if pieces.len() > 1 && pieces.iter().any(|p| p.kind == Kind::Keep) => {
            Err("K keeps a whole stroke".to_owned())
        }
        _ => Ok(pieces),
    }
}

/// Points along every segment of a traced stroke, close together.
fn dense(segments: &[Cubic]) -> Vec<Xy> {
    let mut out: Vec<Xy> = Vec::new();
    for (i, seg) in segments.iter().enumerate() {
        let first = u32::from(i > 0);
        out.extend((first..=SAMPLES).map(|k| point_at(seg, f64::from(k) / f64::from(SAMPLES))));
    }
    out
}

fn distance(a: Xy, b: Xy) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The index of each piece's end among `points`: after the last piece's
/// end, the first stretch of the stroke that comes within [`SNAP`] of the
/// piece's `until` after being farther away, and the point nearest it
/// there (so a stroke that goes back over itself, as n does, ends a piece
/// the first time it passes); the stroke's end last.
fn anchors(points: &[Xy], pieces: &[Piece]) -> Result<Vec<usize>, String> {
    let last = points.len() - 1;
    let mut out = vec![0];
    for piece in pieces {
        let from = out.last().copied().unwrap_or(0) + 1;
        let Some(want) = piece.until else {
            out.push(last);
            continue;
        };
        let i = first_pass(points, from, last, want)
            .ok_or_else(|| format!("{want:?} isn't within {SNAP} units of the stroke"))?;
        out.push(i);
    }
    Ok(out)
}

/// The index, from `from` up to `last`, of the point nearest `want` on the
/// first stretch of `points` within [`SNAP`] of it. A loop (an o) passes
/// its end near where it started, so the stroke must first have been
/// farther away.
fn first_pass(points: &[Xy], from: usize, last: usize, want: Xy) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None;
    let mut away = false;
    for (i, &p) in points.iter().enumerate().take(last).skip(from) {
        let d = distance(p, want);
        away |= d > SNAP;
        let near = away && d <= SNAP;
        if near && best.is_none_or(|(b, _)| d < b) {
            best = Some((d, i));
        } else if !near && best.is_some() {
            break;
        }
    }
    best.map(|(_, i)| i)
}

/// The traced stroke's direction at `points[i]`.
fn traced_direction(points: &[Xy], i: usize) -> Xy {
    let (a, b) = (i.saturating_sub(2), (i + 2).min(points.len() - 1));
    shapes::unit((points[b].0 - points[a].0, points[b].1 - points[a].1))
}

/// One rigid stroke from a traced stroke and its pieces.
fn rigid_stroke(traced: &[Cubic], pieces: &[Piece]) -> Result<Vec<Cubic>, String> {
    if pieces.iter().any(|p| p.kind == Kind::Keep) {
        return Ok(traced.to_vec());
    }
    let points = dense(traced);
    let at = anchors(&points, pieces)?;
    // Lines and arcs first, so a smooth piece can leave and arrive the way
    // its neighbours do.
    let mut built: Vec<Option<Vec<Cubic>>> = pieces
        .iter()
        .zip(at.windows(2))
        .map(|(piece, w)| {
            let (a, b) = (points[w[0]], points[w[1]]);
            match piece.kind {
                Kind::Line => Some(vec![shapes::line(a, b)]),
                Kind::Arc => Some(shapes::arc(a, b, &points[w[0]..=w[1]])),
                Kind::Oval => oval::oval_arc(a, b, &points[w[0]..=w[1]]),
                Kind::Smooth | Kind::Keep => None,
            }
        })
        .collect();
    for (n, w) in at.windows(2).enumerate() {
        if built[n].is_some() {
            continue;
        }
        let before = n.checked_sub(1).and_then(|m| built[m].as_ref());
        let after = built.get(n + 1).and_then(Option::as_ref);
        let out_dir = before.map_or_else(
            || traced_direction(&points, w[0]),
            |s| shapes::end_direction(s, false),
        );
        let in_dir = after.map_or_else(
            || traced_direction(&points, w[1]),
            |s| shapes::end_direction(s, true),
        );
        let (a, b) = (points[w[0]], points[w[1]]);
        built[n] = Some(vec![shapes::smooth(
            a,
            b,
            out_dir,
            in_dir,
            &points[w[0]..=w[1]],
        )]);
    }
    Ok(built.into_iter().flatten().flatten().collect())
}

/// Every rigid letter, made from the traced set and `shapes.txt`.
fn rigid_letters() -> Result<Vec<(char, Letter)>, String> {
    let shapes = read_shapes(include_str!("../../../rigid-letters/shapes.txt"))?;
    let mut out = Vec::new();
    for c in ('a'..='z').chain('A'..='Z') {
        let traced = letter(LetterSet::Traced, c).ok_or(format!("{c}: no traced letter"))?;
        let strokes = shapes
            .iter()
            .find(|(l, _)| *l == c)
            .map(|(_, s)| s)
            .ok_or(format!("{c}: not in shapes.txt"))?;
        if strokes.len() != traced.strokes.len() {
            return Err(format!(
                "{c}: shapes.txt has {} strokes, the traced letter {}",
                strokes.len(),
                traced.strokes.len()
            ));
        }
        let strokes = traced
            .strokes
            .iter()
            .zip(strokes)
            .map(|(t, p)| rigid_stroke(t, p))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("{c}: {e}"))?;
        out.push((c, flush_left(&Letter { strokes })));
    }
    Ok(out)
}

/// `letter` moved sideways so its leftmost ink is at x = 0, as in every
/// letter file: a circle can bulge past where the traced ink did.
fn flush_left(letter: &Letter) -> Letter {
    let left = letter
        .strokes
        .iter()
        .flat_map(|s| dense(s))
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

/// What a person opening an rigid file reads as its title.
fn rigid_title(c: char) -> String {
    format!("{}, rigid", title(c))
}

#[test]
fn rigid_letters_are_current() {
    let letters = rigid_letters().unwrap_or_else(|e| panic!("{e}"));
    let dir = folder(LetterSet::Rigid);
    let update = std::env::var_os("UPDATE_RIGID_LETTERS").is_some();
    let mut stale = Vec::new();
    for (c, l) in &letters {
        let file = format!("{dir}/{}.svg", file_stem(*c));
        let fresh = svg::write(l, &rigid_title(*c));
        if update && let Err(e) = std::fs::write(&file, &fresh) {
            panic!("can't write {file}: {e}");
        }
        if std::fs::read_to_string(&file).unwrap_or_default() != fresh {
            stale.push(*c);
        }
    }
    assert!(
        stale.is_empty(),
        "rigid-letters/ is out of date for {stale:?}: run \
         UPDATE_RIGID_LETTERS=1 cargo test rigid_letters"
    );
}

#[test]
fn shapes_txt_reads_and_says_what_is_wrong() {
    assert!(read_shapes("a: A 41,62 L").is_ok());
    assert!(read_shapes("# a comment\n\nt: L | L").is_ok());
    for bad in [
        "a A",
        "ab: L",
        "a: L 3",
        "a: X",
        "a: L L",
        "a: L 1,2",
        "a: 1,2 L",
        "a: K 1,2 L",
        "a: |",
    ] {
        assert!(read_shapes(bad).is_err(), "{bad}");
    }
}
