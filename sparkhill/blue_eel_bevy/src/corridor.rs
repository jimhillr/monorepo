//! The corridor: the band around the demonstration a tracing should stay
//! in. As the learner's pen passes along it, the part they have covered
//! lights up, so they see their progress through the letter as they draw.
//! Ink far from the letter lights nothing.

use crate::lesson::Strokes;
use bevy::math::Vec2;

/// How near the pen must come to a demonstration point to light it, in
/// line units. Half the curves check's leash (`sparkhill_tracing`'s
/// `LEASH`), so a lit corridor means ink the check will accept.
#[allow(clippy::cast_possible_truncation)]
pub const REACH: f32 = (sparkhill_tracing::tracing_check::LEASH / 2.0) as f32;

/// The demonstration's points and which of them the pen has passed.
#[derive(Clone, Debug, PartialEq)]
pub struct Corridor {
    strokes: Strokes,
    lit: Vec<Vec<bool>>,
}

impl Corridor {
    /// A corridor along `strokes`, nothing lit.
    #[must_use]
    pub fn new(strokes: &Strokes) -> Corridor {
        Corridor {
            lit: strokes.iter().map(|s| vec![false; s.len()]).collect(),
            strokes: strokes.clone(),
        }
    }

    /// Lights every point within [`REACH`] of the pen at `p` (line units),
    /// and says whether anything new lit up.
    pub fn pass(&mut self, p: Vec2) -> bool {
        let mut changed = false;
        for (stroke, lit) in self.strokes.iter().zip(self.lit.iter_mut()) {
            for (point, on) in stroke.iter().zip(lit.iter_mut()) {
                if !*on && point.distance(p) <= REACH {
                    *on = true;
                    changed = true;
                }
            }
        }
        changed
    }

    /// Whether the pen at `p` is inside the corridor.
    #[must_use]
    pub fn holds(&self, p: Vec2) -> bool {
        self.strokes
            .iter()
            .flatten()
            .any(|q| q.distance(p) <= REACH * 2.0)
    }

    /// The lit stretches of the demonstration, each as its run of points.
    #[must_use]
    pub fn lit_runs(&self) -> Strokes {
        let mut runs = Strokes::new();
        for (stroke, lit) in self.strokes.iter().zip(&self.lit) {
            let mut run: Vec<Vec2> = Vec::new();
            for (point, on) in stroke.iter().zip(lit) {
                if *on {
                    run.push(*point);
                } else if !run.is_empty() {
                    runs.push(std::mem::take(&mut run));
                }
            }
            if !run.is_empty() {
                runs.push(run);
            }
        }
        runs
    }

    /// How much of the demonstration is lit, from 0 to 1.
    #[must_use]
    pub fn fraction_lit(&self) -> f32 {
        let total = self.lit.iter().map(Vec::len).sum::<usize>();
        let on = self.lit.iter().flatten().filter(|on| **on).count();
        if total == 0 {
            0.0
        } else {
            on as f32 / total as f32
        }
    }

    /// Puts every light out, for another try.
    pub fn clear(&mut self) {
        self.lit.iter_mut().flatten().for_each(|on| *on = false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line() -> Strokes {
        vec![(0..=10).map(|i| Vec2::new(i as f32 * 10.0, 0.0)).collect()]
    }

    #[test]
    fn the_pen_lights_the_points_it_passes_and_only_those() {
        let mut c = Corridor::new(&line());
        assert!(c.pass(Vec2::new(0.0, 3.0)));
        assert!(!c.pass(Vec2::new(0.0, 3.0)), "nothing new the second time");
        assert_eq!(c.lit_runs(), vec![vec![Vec2::ZERO]]);
        assert!(c.pass(Vec2::new(50.0, 0.0)));
        assert_eq!(c.lit_runs().len(), 2, "two separate lit stretches");
        assert!((c.fraction_lit() - 2.0 / 11.0).abs() < 1e-6);
    }

    #[test]
    fn ink_far_from_the_letter_lights_nothing_and_is_outside() {
        let mut c = Corridor::new(&line());
        assert!(!c.pass(Vec2::new(50.0, 60.0)));
        assert!(!c.holds(Vec2::new(50.0, 60.0)));
        assert!(c.holds(Vec2::new(50.0, 10.0)));
        assert_eq!(c.fraction_lit(), 0.0);
    }

    #[test]
    fn a_whole_tracing_lights_the_whole_corridor_and_clear_puts_it_out() {
        let mut c = Corridor::new(&line());
        for p in &line()[0] {
            c.pass(*p + Vec2::new(0.0, 4.0));
        }
        assert_eq!(c.fraction_lit(), 1.0);
        assert_eq!(c.lit_runs(), line());
        c.clear();
        assert_eq!(c.fraction_lit(), 0.0);
        assert_eq!(Corridor::new(&Strokes::new()).fraction_lit(), 0.0);
    }

    #[test]
    fn the_reach_is_half_the_checks_leash() {
        assert!((REACH - 9.0).abs() < 1e-6);
    }
}
