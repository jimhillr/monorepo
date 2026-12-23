//! Finding a piece of one picture in another: is Pip still where the
//! scaffold put him? The piece's colors are compared with the same shape
//! at every place nearby, which holds up when the model repaints it in
//! watercolor and fails when the piece moved, changed or went missing.

use image::RgbaImage;

/// At most this many of a piece's pixels are compared.
const SAMPLES: usize = 2000;

/// Where a piece was found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// How alike it is, -1 to 1.
    pub score: f64,
    pub dx: i64,
    pub dy: i64,
}

/// The colors at `points` moved by (dx, dy), each channel less its mean;
/// `None` when a point falls off the picture.
fn patch(picture: &RgbaImage, points: &[(i64, i64)], dx: i64, dy: i64) -> Option<Vec<f64>> {
    let mut out = Vec::with_capacity(points.len() * 3);
    let mut sums = [0.0_f64; 3];
    for (x, y) in points {
        let (x, y) = (u32::try_from(x + dx).ok()?, u32::try_from(y + dy).ok()?);
        let p = picture.get_pixel_checked(x, y)?;
        for (sum, c) in sums.iter_mut().zip(&p.0[..3]) {
            *sum += f64::from(*c);
            out.push(f64::from(*c));
        }
    }
    #[expect(clippy::cast_precision_loss, reason = "a few thousand points")]
    let n = points.len().max(1) as f64;
    for px in out.as_chunks_mut::<3>().0 {
        for (c, sum) in px.iter_mut().zip(sums) {
            *c -= sum / n;
        }
    }
    Some(out)
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Find the piece of `was` under `area` (one flag per pixel) in `now`, up
/// to `reach` pixels away. `None` when the piece is empty or one flat
/// color, which can't be told apart from anything.
#[must_use]
pub fn find(was: &RgbaImage, now: &RgbaImage, area: &[bool], reach: u32) -> Option<Spot> {
    let w = usize::try_from(was.width()).ok()?.max(1);
    let all: Vec<(i64, i64)> = area
        .iter()
        .enumerate()
        .filter(|(_, set)| **set)
        .filter_map(|(i, _)| Some((i64::try_from(i % w).ok()?, i64::try_from(i / w).ok()?)))
        .collect();
    let step = all.len().div_ceil(SAMPLES).max(1);
    let points: Vec<(i64, i64)> = all.into_iter().step_by(step).collect();
    let before = patch(was, &points, 0, 0)?;
    let strength = dot(&before, &before);
    if strength < 1.0 {
        return None;
    }
    let r = i64::from(reach);
    let mut best = Spot {
        score: -1.0,
        dx: 0,
        dy: 0,
    };
    for dy in -r..=r {
        for dx in -r..=r {
            let Some(after) = patch(now, &points, dx, dy) else {
                continue;
            };
            let score = dot(&before, &after) / (strength * dot(&after, &after)).sqrt().max(1.0);
            if score > best.score {
                best = Spot { score, dx, dy };
            }
        }
    }
    Some(best)
}

/// The separate islands of set pixels, each as its own flags.
#[must_use]
pub fn islands(area: &[bool], (w, _): (u32, u32)) -> Vec<Vec<bool>> {
    let w = usize::try_from(w).unwrap_or(1).max(1);
    let mut left = area.to_vec();
    let mut out = Vec::new();
    for start in 0..left.len() {
        if !left[start] {
            continue;
        }
        let mut island = vec![false; left.len()];
        let mut todo = vec![start];
        left[start] = false;
        while let Some(i) = todo.pop() {
            island[i] = true;
            let sides = [
                (i % w > 0).then(|| i - 1),
                (i % w + 1 < w).then(|| i + 1),
                i.checked_sub(w),
                Some(i + w),
            ];
            for next in sides.into_iter().flatten() {
                if left.get(next) == Some(&true) {
                    left[next] = false;
                    todo.push(next);
                }
            }
        }
        out.push(island);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn dotted(cx: u32, cy: u32) -> RgbaImage {
        RgbaImage::from_fn(60, 40, |x, y| {
            if x.abs_diff(cx) + y.abs_diff(cy) < 6 {
                Rgba([200, 40, 30, 255])
            } else {
                Rgba([90, 160, 220, 255])
            }
        })
    }

    fn around(cx: usize, cy: usize) -> Vec<bool> {
        (0..60 * 40)
            .map(|i| (i % 60_usize).abs_diff(cx) < 9 && (i / 60_usize).abs_diff(cy) < 9)
            .collect()
    }

    #[test]
    fn finds_a_piece_that_moved_a_little_and_misses_one_that_left() {
        let was = dotted(30, 20);
        let near = find(&was, &dotted(33, 18), &around(30, 20), 5);
        assert!(
            near.is_some_and(|s| s.score > 0.99 && (s.dx, s.dy) == (3, -2)),
            "{near:?}"
        );
        let gone = find(&was, &dotted(5, 5), &around(30, 20), 5);
        assert!(gone.is_some_and(|s| s.score < 0.5), "{gone:?}");
        // Plain sky can't be found anywhere in particular.
        assert_eq!(find(&was, &was, &around(50, 9), 0), None);
    }

    #[test]
    fn islands_are_kept_apart() {
        let area = [true, true, false, false, false, true];
        let got = islands(&area, (3, 2));
        assert_eq!(got.len(), 2);
        assert_eq!(got[0], [true, true, false, false, false, false]);
        assert_eq!(got[1], [false, false, false, false, false, true]);
        // The end of one row is not beside the start of the next.
        assert_eq!(
            islands(&[false, false, true, true, false, false], (3, 2)).len(),
            2
        );
    }
}
