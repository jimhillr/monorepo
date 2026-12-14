//! The practice screen inside Blue Eel's web page, for the
//! `practice-screen` mode's `bevy` choice (step 3 of
//! `sparkhill/issues/bevy-practice-screen-experiment.md`). The page drives
//! its screen only through `window.eelCanvas` (`init`, `drawLetter`,
//! `clear`, `showMarks`, `startRecording`, `setLive`, `stopRecording`), so
//! the web build answers the same calls: `web.rs` exports them, they wait
//! here as [`Call`]s, and the screen applies them on its next frame. What
//! the page reads back (the recording, the demonstration's path) and the
//! events it waits for are left here by the screen.
//!
//! Plain Rust with no browser in it, so `cargo test` covers it. Nothing
//! here leaves the device (SPRK-006): the page judges the recording itself.

use crate::lesson::Strokes;
use crate::practice::{Practice, Technique};
use crate::stage::Stage;
use serde_json::{Value, json};
use std::cell::RefCell;

/// One of the page's calls, as the screen applies it.
#[derive(Clone, Debug, PartialEq)]
pub enum Call {
    /// `drawLetter`: demonstrate these strokes this way.
    DrawLetter(Strokes, Technique),
    /// `clear`: clean paper, for drawing freeform.
    Clear,
    /// `showMarks`: clean paper with the stroke dots.
    ShowMarks,
    /// `startRecording`: drop the ink so far.
    StartRecording,
    /// `setLive`: whether ink leaving the letter turns orange.
    SetLive(bool),
    /// `stopRecording`: leave the recording, with every stroke drawn so
    /// far in it, and say so ([`RECORDED`]).
    Flush,
}

/// The event the page's `stopRecording` waits for: the recording is ready.
pub const RECORDED: &str = "eel-bevy-recorded";
/// The event that says a demonstration has finished, so the page's
/// `init` callback runs as the canvas's does.
pub const DEMONSTRATED: &str = "eel-bevy-demonstrated";
/// The event that says the screen drew its first frame, so the page stops
/// waiting and gives it the calls it held.
pub const READY: &str = "eel-bevy-ready";

impl Call {
    /// Applies the call to `practice`.
    pub fn apply(self, practice: &mut Practice) {
        match self {
            Call::DrawLetter(strokes, technique) => practice.show(strokes, technique),
            Call::Clear => practice.clear(),
            Call::ShowMarks => practice.show_marks(),
            Call::StartRecording => practice.start_recording(),
            Call::SetLive(on) => {
                practice.live = on;
                practice.changed = true;
            }
            Call::Flush => {}
        }
    }
}

/// What the page and the screen hand each other.
#[derive(Default)]
struct Shared {
    calls: Vec<Call>,
    recording: String,
    path: String,
    events: Vec<&'static str>,
}

thread_local! {
    // The browser runs the page and the screen on one thread.
    static SHARED: RefCell<Shared> = RefCell::default();
}

/// Holds `call` for the screen's next frame.
pub fn send(call: Call) {
    SHARED.with(|s| s.borrow_mut().calls.push(call));
}

/// The calls waiting, oldest first; they are the screen's now.
#[must_use]
pub fn take() -> Vec<Call> {
    SHARED.with(|s| std::mem::take(&mut s.borrow_mut().calls))
}

/// Leaves `event` for the page.
pub fn tell(event: &'static str) {
    SHARED.with(|s| s.borrow_mut().events.push(event));
}

/// The events left for the page, oldest first.
#[must_use]
pub fn events() -> Vec<&'static str> {
    SHARED.with(|s| std::mem::take(&mut s.borrow_mut().events))
}

/// Leaves the practice's recording for the page's `stopRecording`.
pub fn keep_recording(practice: &Practice) {
    let recording = practice.recording();
    SHARED.with(|s| s.borrow_mut().recording = recording);
}

/// The recording last left, or one with no strokes before any is.
#[must_use]
pub fn recording() -> String {
    let kept = SHARED.with(|s| s.borrow().recording.clone());
    if kept.is_empty() {
        crate::lesson::recording_json(&Strokes::new())
    } else {
        kept
    }
}

/// Leaves the demonstration's path, where it is on screen now, for the
/// page's `demonstrationPath`.
pub fn keep_path(practice: &Practice, stage: &Stage) {
    let path = path_json(&practice.demonstration, stage);
    SHARED.with(|s| s.borrow_mut().path = path);
}

/// The demonstration's path last left, or `[]`.
#[must_use]
pub fn path() -> String {
    let kept = SHARED.with(|s| s.borrow().path.clone());
    if kept.is_empty() { "[]".into() } else { kept }
}

/// `strokes` (line units) as the canvas's `demonstrationPath` gives them:
/// CSS pixels from the canvas's top left, each stroke's first point
/// marked `start` and its last `end`. The Playwright tests trace it.
#[must_use]
pub fn path_json(strokes: &Strokes, stage: &Stage) -> String {
    let mut path: Vec<Value> = Vec::new();
    for stroke in strokes.iter().filter(|s| !s.is_empty()) {
        let last = stroke.len() - 1;
        for (i, p) in stroke.iter().enumerate() {
            let w = stage.to_world(*p);
            let mut point = json!({
                "x": w.x + stage.window.x / 2.0,
                "y": stage.window.y / 2.0 - w.y,
            });
            if i == 0 {
                point["type"] = json!("start");
            } else if i == last {
                point["type"] = json!("end");
            }
            path.push(point);
        }
    }
    Value::Array(path).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice::{Phase, View};
    use bevy::math::Vec2;
    use sparkhill_tracing::check_mode::CheckMode;
    use sparkhill_tracing::letters::{Letters, demonstration_json};
    use sparkhill_tracing::tracing_check::judge;

    fn strokes(word: &str) -> Strokes {
        let json = demonstration_json(Letters::default(), word).unwrap_or_default();
        crate::lesson::strokes_from_json(&json).unwrap_or_default()
    }

    #[test]
    fn the_page_s_calls_wait_for_the_screen_in_order() {
        send(Call::Clear);
        send(Call::SetLive(true));
        assert_eq!(take(), [Call::Clear, Call::SetLive(true)]);
        assert_eq!(take(), []);
        tell(READY);
        tell(RECORDED);
        assert_eq!(events(), [READY, RECORDED]);
        assert!(events().is_empty());
    }

    /// The page's round, as `blue_eel/src/components/practice.rs` plays it:
    /// demonstrate, show the dots, record, trace, stop, judge.
    #[test]
    fn a_traced_letter_recorded_through_the_calls_passes_the_page_s_check() {
        let mut p = Practice::blank();
        let b = strokes("b");
        Call::DrawLetter(b.clone(), Technique::Tracing).apply(&mut p);
        assert_eq!((p.phase, p.view), (Phase::Watching, View::Demonstration));
        p.skip();
        assert_eq!(p.demonstrated, 1);
        Call::ShowMarks.apply(&mut p);
        Call::StartRecording.apply(&mut p);
        for stroke in &b {
            p.press(stroke[0]);
            stroke[1..].iter().for_each(|q| p.drag(*q));
            p.lift();
        }
        keep_recording(&p);
        for check in [CheckMode::Curves, CheckMode::Points] {
            let verdict = judge(check, Letters::default(), "b", &recording());
            assert!(verdict.passed, "{check:?}: {}", verdict.hint);
        }
    }

    #[test]
    fn before_any_recording_the_page_reads_one_with_no_strokes() {
        let empty: Value = serde_json::from_str(&recording()).unwrap_or_default();
        assert_eq!(empty["path"], json!([]));
        assert_eq!(path(), "[]");
    }

    #[test]
    fn the_path_is_in_pixels_from_the_canvas_s_top_left_with_each_stroke_s_ends() {
        let stage = Stage::fit(100.0, Vec2::new(400.0, 300.0), 0.0);
        let i = strokes("i");
        let path: Value = serde_json::from_str(&path_json(&i, &stage)).unwrap_or_default();
        let points = path.as_array().cloned().unwrap_or_default();
        assert_eq!(points.len(), i.iter().map(Vec::len).sum::<usize>());
        let starts = points.iter().filter(|p| p["type"] == "start").count();
        assert_eq!(starts, 2, "i's stem and dot");
        for p in &points {
            let (x, y) = (p["x"].as_f64(), p["y"].as_f64());
            assert!(x.is_some_and(|x| (0.0..=400.0).contains(&x)), "{p}");
            assert!(y.is_some_and(|y| (0.0..=300.0).contains(&y)), "{p}");
        }
        // The dot is above the stem's foot: y grows down the page.
        let first = &points[0];
        let stem_end = points.iter().find(|p| p["type"] == "end");
        assert!(stem_end.is_some_and(|e| e["y"].as_f64() > first["y"].as_f64()));
    }

    #[test]
    fn live_feedback_is_the_page_s_to_turn_on() {
        let mut p = Practice::blank();
        assert!(!p.live);
        Call::SetLive(true).apply(&mut p);
        assert!(p.live && p.changed);
    }
}
