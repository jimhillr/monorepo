//! The setup a note on the practice is about, in the words the Practice
//! lab uses, for the note box (before it is sent), the Feedback page and
//! an answer to a question.

use dioxus::prelude::*;
use sparkhill_tracing::modes::{ALIGNED, DECLARED, LETTER_SET};
use sparkhill_tracing::setup_link::Setup;

use super::wire::{Input, Practice, Width};
use crate::experts::lab::lettering_version;
use crate::experts::questions::lab_words;

/// Each thing `practice` holds, in the lab's order: what was on screen,
/// the lettering version, the other modes and the kind of device.
#[must_use]
pub fn setup_words(practice: &Practice) -> Vec<String> {
    let setup = practice
        .modes
        .iter()
        .fold(Setup::default(), |s, (mode, choice)| s.with(mode, choice));
    let mut words = Vec::new();
    if let Some(shown) = &practice.on_screen {
        words.push(format!("On screen: {shown}"));
    }
    words.push(format!("Lettering version {}", lettering_version(&setup)));
    words.extend(
        DECLARED
            .iter()
            .filter(|m| m.key != LETTER_SET.key && m.key != ALIGNED.key)
            .filter_map(|m| practice.modes.get(m.key).map(|c| lab_words(m.key, c))),
    );
    words.push(device_words(practice.width, practice.input));
    words
}

/// `Medium screen (600 to 1023 px), pen`.
fn device_words(width: Width, input: Input) -> String {
    let width = match width {
        Width::Narrow => "Narrow screen (under 600 px)",
        Width::Medium => "Medium screen (600 to 1023 px)",
        Width::Wide => "Wide screen (1024 px or more)",
    };
    let input = match input {
        Input::Touch => "touch",
        Input::Pen => "pen",
        Input::Mouse => "mouse",
    };
    format!("{width}, {input}")
}

/// [`setup_words`], as chips.
#[component]
pub fn SetupChips(practice: Practice) -> Element {
    rsx! {
        ul { class: "practice-setup", "aria-label": "Practice setup",
            for words in setup_words(&practice) {
                li { key: "{words}", class: "feedback-chip", "{words}" }
            }
        }
    }
}
