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

/// What the screen shows besides the guide lines and the learner's ink,
/// as the web app's canvas does (its `view`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// The demonstration, drawn by its pen, then with its dots.
    Demonstration,
    /// Only the dots where each stroke starts and ends (the Pattern
    /// technique, and drawing between the dots).
    Marks,
    /// Nothing: the learner draws freeform.
    Blank,
}

/// How the web page asks for a demonstration to be shown (its techniques,
/// `blue_eel/src/technique.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Technique {
    /// The pen draws the whole letter.
    Tracing,
    /// Only the dots show, for a moment each.
    Pattern,
    /// Nothing shows; the learner writes from memory.
    Freeform,
}

impl Technique {
    /// The technique the page names (`Tracing`, `Pattern`, `Freeform`);
    /// Tracing for anything else.
    #[must_use]
    pub fn parse(name: &str) -> Technique {
        match name.trim().to_ascii_lowercase().as_str() {
            "pattern" => Technique::Pattern,
            "freeform" => Technique::Freeform,
            _ => Technique::Tracing,
        }
    }
}

/// Seconds each dot shows for in a Pattern demonstration, and how long a
/// Freeform one waits, as the canvas does.
const PATTERN_DOT: f32 = 0.4;
const FREEFORM_WAIT: f32 = 1.2;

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
    /// What shows besides the lines and the ink.
    pub view: View,
    /// Whether the ink turns orange as it leaves the letter. Always on in
    /// the standalone screen; the web page sets it from its `live-feedback`
    /// mode.
    pub live: bool,
    /// How many demonstrations have finished, so the web page can be told
    /// each time one does.
    pub demonstrated: u32,
    /// Set whenever anything on screen changes; the screen clears it once
    /// it has redrawn.
    pub changed: bool,
    pen_down: bool,
    /// Seconds left of a Pattern or Freeform demonstration.
    wait: f32,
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
            view: View::Demonstration,
            live: true,
            demonstrated: 0,
            changed: true,
            pen_down: false,
            wait: 0.0,
            letters,
        })
    }

    /// Moves the demonstration on by `seconds`; once drawn, the learner's
    /// turn starts.
    pub fn tick(&mut self, seconds: f32) {
        if self.phase != Phase::Watching {
            return;
        }
        let finished = if self.view == View::Demonstration {
            self.pen.advance(seconds);
            self.pen.finished()
        } else {
            self.wait = (self.wait - seconds).max(0.0);
            self.wait <= 0.0
        };
        if finished {
            self.phase = Phase::Drawing;
            self.demonstrated = self.demonstrated.wrapping_add(1);
        }
        self.changed = true;
    }

    /// The learner skips the rest of the demonstration.
    pub fn skip(&mut self) {
        if self.phase == Phase::Watching {
            self.pen.advance(f32::MAX);
            self.wait = 0.0;
            self.tick(0.0);
        }
    }

    /// A screen with only the guide lines, waiting for the web page to ask
    /// for a demonstration ([`Practice::show`]).
    #[must_use]
    pub fn blank() -> Practice {
        let none = Strokes::new();
        Practice {
            expression: String::new(),
            pen: Pen::new(&none),
            corridor: Corridor::new(&none),
            demonstration: none,
            ink: Strokes::new(),
            phase: Phase::Drawing,
            hint: "",
            view: View::Blank,
            live: false,
            demonstrated: 0,
            changed: true,
            pen_down: false,
            wait: 0.0,
            letters: Letters::default(),
        }
    }

    /// The web page's `drawLetter`: shows `demonstration` the way
    /// `technique` does, on clean paper. The learner draws once it has
    /// finished ([`Practice::demonstrated`] counts up).
    pub fn show(&mut self, demonstration: Strokes, technique: Technique) {
        self.pen = Pen::new(&demonstration);
        self.corridor = Corridor::new(&demonstration);
        self.wait = match technique {
            Technique::Tracing => 0.0,
            Technique::Pattern => PATTERN_DOT * crate::num::f32_of(2 * demonstration.len()),
            Technique::Freeform => FREEFORM_WAIT,
        };
        self.view = match technique {
            Technique::Tracing => View::Demonstration,
            Technique::Pattern => View::Marks,
            Technique::Freeform => View::Blank,
        };
        self.demonstration = demonstration;
        self.phase = Phase::Watching;
        self.fresh_paper();
    }

    /// The web page's `clear`: clean paper with only the lines, for drawing
    /// freeform. A demonstration still drawing stops without finishing.
    pub fn clear(&mut self) {
        self.view = View::Blank;
        self.phase = Phase::Drawing;
        self.fresh_paper();
    }

    /// The web page's `showMarks`: clean paper with the dots where each
    /// stroke starts and ends, for drawing between them.
    pub fn show_marks(&mut self) {
        self.view = View::Marks;
        self.phase = Phase::Drawing;
        self.fresh_paper();
    }

    /// The web page's `startRecording`: the ink so far is dropped, so the
    /// recording holds only what is drawn from now on.
    pub fn start_recording(&mut self) {
        self.fresh_paper();
    }

    /// The learner's ink as the web page's checks read it (its
    /// `stopRecording`).
    #[must_use]
    pub fn recording(&self) -> String {
        lesson::recording_json(&self.ink)
    }

    /// No ink, nothing lit and no verdict.
    fn fresh_paper(&mut self) {
        self.ink.clear();
        self.corridor.clear();
        self.hint = "";
        self.pen_down = false;
        self.changed = true;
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
        if self.phase == Phase::Passed {
            self.pen = Pen::new(&self.demonstration);
            self.phase = Phase::Watching;
        } else {
            self.phase = Phase::Drawing;
        }
        self.fresh_paper();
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
    fn strokes_of(word: &str) -> Strokes {
        lesson::demonstration(Letters::default(), word).unwrap_or_default()
    }

    #[test]
    fn the_web_page_s_screen_starts_blank_and_waits_for_a_letter() {
        let p = Practice::blank();
        assert_eq!((p.phase, p.view), (Phase::Drawing, View::Blank));
        assert!(p.demonstration.is_empty() && !p.live);
    }

    #[test]
    fn each_technique_shows_its_demonstration_and_says_when_it_has_finished() {
        let mut p = Practice::blank();
        let i = strokes_of("i");
        let length: f32 = i
            .iter()
            .flat_map(|s| s.windows(2))
            .map(|w| w[0].distance(w[1]))
            .sum();
        for (technique, view, seconds) in [
            (
                Technique::Tracing,
                View::Demonstration,
                length / lesson::PEN_SPEED,
            ),
            // i: two strokes, four dots, 0.4 s each.
            (Technique::Pattern, View::Marks, 1.6),
            (Technique::Freeform, View::Blank, 1.2),
        ] {
            let before = p.demonstrated;
            p.show(strokes_of("i"), technique);
            assert_eq!((p.phase, p.view), (Phase::Watching, view), "{technique:?}");
            p.tick(seconds - 0.05);
            assert_eq!(p.phase, Phase::Watching, "{technique:?} still showing");
            p.tick(0.1);
            assert_eq!(p.phase, Phase::Drawing, "{technique:?} finished");
            assert_eq!(p.demonstrated, before + 1);
        }
    }

    #[test]
    fn clear_and_show_marks_give_clean_paper_for_drawing() {
        let mut p = Practice::blank();
        p.show(strokes_of("o"), Technique::Tracing);
        p.skip();
        let demo = p.demonstration.clone();
        p.press(demo[0][0]);
        p.drag(demo[0][1]);
        p.show_marks();
        assert_eq!((p.phase, p.view), (Phase::Drawing, View::Marks));
        assert!(p.ink.is_empty() && p.corridor.fraction_lit() == 0.0);
        p.press(demo[0][0]);
        p.clear();
        assert_eq!((p.phase, p.view), (Phase::Drawing, View::Blank));
        assert!(p.ink.is_empty());
        assert_eq!(p.demonstration, demo, "kept for live feedback");
    }

    #[test]
    fn clearing_mid_demonstration_stops_it_without_finishing() {
        let mut p = Practice::blank();
        p.show(strokes_of("b"), Technique::Tracing);
        p.tick(0.1);
        p.clear();
        assert_eq!(p.phase, Phase::Drawing);
        assert_eq!(p.demonstrated, 0);
    }

    #[test]
    fn recording_starts_from_clean_paper() {
        let mut p = Practice::blank();
        p.show(strokes_of("l"), Technique::Freeform);
        p.skip();
        p.press(Vec2::ONE);
        p.start_recording();
        assert!(p.ink.is_empty());
        let empty: serde_json::Value = serde_json::from_str(&p.recording()).unwrap_or_default();
        assert_eq!(empty["path"], serde_json::json!([]));
    }

    #[test]
    fn the_page_names_techniques_as_blue_eel_does() {
        assert_eq!(Technique::parse("Pattern"), Technique::Pattern);
        assert_eq!(Technique::parse(" freeform "), Technique::Freeform);
        assert_eq!(Technique::parse("Tracing"), Technique::Tracing);
        assert_eq!(Technique::parse("<script>"), Technique::Tracing);
    }
}
