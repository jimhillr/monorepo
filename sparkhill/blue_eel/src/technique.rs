//! The practice technique: how much of a letter the demonstration shows.
//!
//! The live app (blue.eel.education) has three, picked under Technique in
//! its settings panel (`settings.rs`) or with a `?tech=` query:
//!
//! - **Tracing** animates every stroke, start dot to end dot.
//! - **Pattern** shows only each stroke's start (green) and end (orange)
//!   dots, which stay on the canvas while the learner draws between them.
//! - **Freeform** shows nothing: the learner writes the letter from memory.
//!
//! Once the learner presses "I'm Ready to Try", Tracing and Pattern both
//! leave the start and end dots on the canvas to draw between (the domain
//! expert's first feedback, Jim 2026-12-08: the live app cleared the canvas
//! after Tracing, so the learner wrote freeform). A small "Hide dots"
//! button then lets the learner try that letter freeform, if they want to
//! (`components/practice.rs`).
//!
//! The choice in Settings is kept in this browser's `localStorage` under
//! `TECHNIQUE_KEY`, with the other settings, as the technique each level
//! starts with; the round each learner is on is kept with their place
//! (`place.rs`). Nothing leaves the device.
//!
//! As on the live app (`completedTechnique` in BlueSteel's store), a level
//! finished with Tracing starts again with Pattern. The live app means to
//! go on to Freeform next but never does (it reads an undefined
//! `this.level`); here Pattern goes on to Freeform, and only a level
//! finished with Freeform opens the next level, back with Tracing
//! (`Technique::next`, SPRK-004).

/// How the demonstration shows the letter, and what stays on the canvas
/// while the learner draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Technique {
    #[default]
    Tracing,
    Pattern,
    Freeform,
}

/// `localStorage` key that holds the chosen technique.
pub const TECHNIQUE_KEY: &str = "blueeel.technique";

impl Technique {
    /// Every technique, in the order the picker lists them.
    pub const ALL: [Technique; 3] = [Technique::Tracing, Technique::Pattern, Technique::Freeform];

    /// The name the live app and the canvas script use.
    pub fn as_str(self) -> &'static str {
        match self {
            Technique::Tracing => "Tracing",
            Technique::Pattern => "Pattern",
            Technique::Freeform => "Freeform",
        }
    }

    /// The technique named `name`, ignoring case and spaces around it.
    pub fn parse(name: &str) -> Option<Technique> {
        let name = name.trim();
        Technique::ALL
            .into_iter()
            .find(|t| t.as_str().eq_ignore_ascii_case(name))
    }

    /// The technique a `?tech=Pattern` query asks for, as in the live app.
    pub fn from_query(query: &str) -> Option<Technique> {
        query
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| pair.strip_prefix("tech="))
            .and_then(Technique::parse)
    }

    /// The technique to practise with: the query's, else the saved one,
    /// else Tracing.
    pub fn choose(query: &str, saved: &str) -> Technique {
        Technique::from_query(query)
            .or_else(|| Technique::parse(saved))
            .unwrap_or_default()
    }

    /// The technique a level is practised with again once it is finished
    /// with this one, or `None` after Freeform, when the next level opens.
    pub fn next(self) -> Option<Technique> {
        match self {
            Technique::Tracing => Some(Technique::Pattern),
            Technique::Pattern => Some(Technique::Freeform),
            Technique::Freeform => None,
        }
    }

    /// Whether the learner draws between the stroke dots once they are
    /// ready to try: after Tracing and Pattern, unless they hid the dots to
    /// try freeform.
    pub fn draws_on_dots(self, dots_hidden: bool) -> bool {
        self != Technique::Freeform && !dots_hidden
    }

    /// JavaScript that sets the canvas up for the learner's drawing: a clean
    /// canvas, with the stroke dots put back unless the learner draws
    /// freeform (`draws_on_dots`).
    pub fn drawing_canvas_js(self, dots_hidden: bool) -> &'static str {
        if self.draws_on_dots(dots_hidden) {
            "window.eelCanvas.showMarks();"
        } else {
            "window.eelCanvas.clear();"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for t in Technique::ALL {
            assert_eq!(Technique::parse(t.as_str()), Some(t));
        }
        assert_eq!(Technique::parse(" pattern "), Some(Technique::Pattern));
        assert_eq!(Technique::parse("FREEFORM"), Some(Technique::Freeform));
        assert_eq!(Technique::parse(""), None);
        assert_eq!(Technique::parse("dots"), None);
    }

    #[test]
    fn the_query_names_the_technique() {
        assert_eq!(
            Technique::from_query("?tech=Pattern"),
            Some(Technique::Pattern)
        );
        assert_eq!(
            Technique::from_query("?practice=b&tech=freeform"),
            Some(Technique::Freeform)
        );
        assert_eq!(Technique::from_query("?tech="), None);
        assert_eq!(Technique::from_query("?technique=Pattern"), None);
        assert_eq!(Technique::from_query(""), None);
    }

    #[test]
    fn the_query_wins_over_the_saved_technique_and_tracing_is_the_default() {
        assert_eq!(
            Technique::choose("?tech=Freeform", "Pattern"),
            Technique::Freeform
        );
        assert_eq!(Technique::choose("", "Pattern"), Technique::Pattern);
        assert_eq!(
            Technique::choose("?tech=nope", "Pattern"),
            Technique::Pattern
        );
        assert_eq!(Technique::choose("", ""), Technique::Tracing);
        assert_eq!(Technique::choose("", "<script>"), Technique::Tracing);
    }

    #[test]
    fn a_finished_level_goes_tracing_then_pattern_then_freeform() {
        assert_eq!(Technique::Tracing.next(), Some(Technique::Pattern));
        assert_eq!(Technique::Pattern.next(), Some(Technique::Freeform));
        assert_eq!(Technique::Freeform.next(), None);
    }

    #[test]
    fn tracing_and_pattern_leave_the_dots_to_draw_between() {
        assert!(
            Technique::Tracing
                .drawing_canvas_js(false)
                .contains("showMarks")
        );
        assert!(
            Technique::Pattern
                .drawing_canvas_js(false)
                .contains("showMarks")
        );
        assert!(
            Technique::Freeform
                .drawing_canvas_js(false)
                .contains("clear")
        );
    }

    #[test]
    fn hiding_the_dots_draws_freeform() {
        for t in Technique::ALL {
            assert!(t.drawing_canvas_js(true).contains("clear"), "{t:?}");
            assert!(!t.draws_on_dots(true), "{t:?}");
        }
        assert!(Technique::Tracing.draws_on_dots(false));
        assert!(!Technique::Freeform.draws_on_dots(false));
    }
}
