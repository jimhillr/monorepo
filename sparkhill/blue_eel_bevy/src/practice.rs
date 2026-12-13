//! The practice screen's state, with no drawing in it: the demonstration
//! plays, the learner draws, Done asks the shared check, and the screen
//! shows a pass or what to change. `screen.rs` draws whatever this says,
//! and redraws only when it changes.

use crate::corridor::Corridor;
use crate::lesson::{self, Pen, Strokes};
use bevy::math::Vec2;
use sparkhill_tracing::check_mode::CheckMode;
use sparkhill_tracing::letters::Letters;
use sparkhill_tracing::tracing_check::judge;

/// Where the learner is on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The demonstration is being drawn.
    Watching,
    /// The learner is tracing.
    Drawing,
    /// The last tracing passed.
    Passed,
    /// The last tracing missed; `hint` says what to change.
    Missed,
}

/// One letter or word being practised.
#[derive(Clone, Debug, PartialEq)]
pub struct Practice {
    pub expression: String,
    pub demonstration: Strokes,
    pub pen: Pen,
    pub corridor: Corridor,
    /// The learner's strokes, in line units.
    pub ink: Strokes,
    pub phase: Phase,
    /// What to change, after a miss.
    pub hint: &'static str,
    /// Set whenever anything on screen changes; the screen clears it once
    /// it has redrawn.
    pub changed: bool,
    pen_down: bool,
    letters: Letters,
}

impl Practice {
    /// Practice of `expression` in `letters`, starting with the
    /// demonstration. `None` when a letter has no file.
    #[must_use]
    pub fn new(letters: Letters, expression: &str) -> Option<Practice> {
        let demonstration = lesson::demonstration(letters, expression)?;
        Some(Practice {
            expression: expression.to_string(),
            pen: Pen::new(&demonstration),
            corridor: Corridor::new(&demonstration),
            demonstration,
            ink: Strokes::new(),
            phase: Phase::Watching,
            hint: "",
            changed: true,
            pen_down: false,
            letters,
        })
    }

    /// Moves the demonstration on by `seconds`; once drawn, the learner's
    /// turn starts.
    pub fn tick(&mut self, seconds: f32) {
        if self.phase == Phase::Watching {
            self.pen.advance(seconds);
            if self.pen.finished() {
                self.phase = Phase::Drawing;
            }
            self.changed = true;
        }
    }

    /// The learner skips the rest of the demonstration.
    pub fn skip(&mut self) {
        if self.phase == Phase::Watching {
            self.pen.advance(f32::MAX);
            self.tick(0.0);
        }
    }

    /// The pen touches down at `p` (line units): a new stroke.
    pub fn press(&mut self, p: Vec2) {
        if self.phase != Phase::Drawing {
            return;
        }
        self.pen_down = true;
        self.ink.push(vec![p]);
        self.corridor.pass(p);
        self.changed = true;
    }

    /// The pen moves to `p` while down.
    pub fn drag(&mut self, p: Vec2) {
        if !self.pen_down || self.phase != Phase::Drawing {
            return;
        }
        if let Some(stroke) = self.ink.last_mut() {
            stroke.push(p);
            self.corridor.pass(p);
            self.changed = true;
        }
    }

    /// The pen lifts.
    pub fn lift(&mut self) {
        self.pen_down = false;
    }

    /// Whether the last point drawn is inside the corridor, for the ink's
    /// color.
    #[must_use]
    pub fn on_the_letter(&self) -> bool {
        self.ink
            .last()
            .and_then(|s| s.last())
            .is_none_or(|p| self.corridor.holds(*p))
    }

    /// Done: the shared `curves` check judges the ink.
    pub fn done(&mut self) {
        if self.phase != Phase::Drawing || self.ink.is_empty() {
            return;
        }
        self.pen_down = false;
        let verdict = judge(
            CheckMode::Curves,
            self.letters,
            &self.expression,
            &lesson::recording_json(&self.ink),
        );
        self.phase = if verdict.passed {
            Phase::Passed
        } else {
            Phase::Missed
        };
        self.hint = verdict.hint;
        self.changed = true;
    }

    /// After a miss, try again with clean paper; after a pass, watch the
    /// demonstration again from the start.
    pub fn again(&mut self) {
        self.ink.clear();
        self.corridor.clear();
        self.hint = "";
        self.pen_down = false;
        if self.phase == Phase::Passed {
            self.pen = Pen::new(&self.demonstration);
            self.phase = Phase::Watching;
        } else {
            self.phase = Phase::Drawing;
        }
        self.changed = true;
    }

    /// What the button at the bottom does now.
    pub fn press_button(&mut self) {
        match self.phase {
            Phase::Watching => self.skip(),
            Phase::Drawing => self.done(),
            Phase::Passed | Phase::Missed => self.again(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn watched(word: &str) -> Practice {
        let mut p = Practice::new(Letters::default(), word).unwrap_or_else(|| panic!("{word}"));
        p.skip();
        p
    }

    fn trace(p: &mut Practice, strokes: &Strokes) {
        for stroke in strokes {
            p.press(stroke[0]);
            for point in &stroke[1..] {
                p.drag(*point);
            }
            p.lift();
        }
    }

    #[test]
    fn the_demonstration_plays_before_the_learner_draws() {
        let mut p = Practice::new(Letters::default(), "b").unwrap_or_else(|| panic!("b"));
        assert_eq!(p.phase, Phase::Watching);
        p.press(Vec2::ZERO);
        assert!(p.ink.is_empty(), "no ink while watching");
        for _ in 0..1000 {
            p.tick(0.05);
        }
        assert_eq!(p.phase, Phase::Drawing);
    }

    #[test]
    fn tracing_the_letter_lights_the_corridor_and_passes() {
        let mut p = watched("b");
        let demo = p.demonstration.clone();
        trace(&mut p, &demo);
        assert_eq!(p.corridor.fraction_lit(), 1.0);
        assert!(p.on_the_letter());
        p.press_button();
        assert_eq!(p.phase, Phase::Passed);
        p.press_button();
        assert_eq!(
            p.phase,
            Phase::Watching,
            "a pass plays the demonstration again"
        );
        assert_eq!(p.ink, Strokes::new());
    }

    #[test]
    fn a_scribble_misses_says_why_and_can_be_tried_again() {
        let mut p = watched("b");
        trace(
            &mut p,
            &vec![vec![Vec2::new(300.0, 140.0), Vec2::new(310.0, 150.0)]],
        );
        assert!(!p.on_the_letter());
        assert_eq!(p.corridor.fraction_lit(), 0.0);
        p.done();
        assert_eq!(p.phase, Phase::Missed);
        assert_ne!(p.hint, "");
        p.again();
        assert_eq!(p.phase, Phase::Drawing);
        assert!(p.ink.is_empty() && p.hint.is_empty());
    }

    #[test]
    fn done_with_no_ink_does_nothing() {
        let mut p = watched("o");
        p.changed = false;
        p.done();
        assert_eq!(p.phase, Phase::Drawing);
        assert!(!p.changed);
    }

    #[test]
    fn dragging_without_pressing_draws_nothing() {
        let mut p = watched("o");
        p.drag(Vec2::ONE);
        assert_eq!(p.ink, Strokes::new());
        p.press(Vec2::ONE);
        p.lift();
        p.drag(Vec2::new(5.0, 5.0));
        assert_eq!(p.ink, vec![vec![Vec2::ONE]]);
    }

    #[test]
    fn an_unknown_letter_has_no_practice() {
        assert!(Practice::new(Letters::default(), "#").is_none());
    }
}
