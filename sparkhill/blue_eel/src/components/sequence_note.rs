//! The words under a Sequence field: what was typed there that won't be
//! practiced, as it is typed, and why the form didn't go on
//! (`left_out.rs`).

use crate::left_out::{left_out, refusal};
use crate::pages::start_session::Level;
use dioxus::prelude::*;

/// The note's `id`, for the field's `aria-describedby`.
pub const SEQUENCE_NOTE: &str = "sequence-note";

/// What `sequence` leaves out of `level`, or of every level. `pressed` is
/// whether the form's button was pressed: it goes on only once
/// [`refusal`] has nothing to say.
#[component]
pub fn SequenceNote(sequence: String, level: Option<Level>, pressed: bool) -> Element {
    let why = refusal(&sequence, level).filter(|_| pressed);
    rsx! {
        div {
            id: SEQUENCE_NOTE,
            class: "sequence-note",
            // On the page while empty, so a screen reader says its words.
            p { role: "status", {left_out(&sequence, level)} }
            if let Some(why) = why {
                p { class: "sequence-refused", role: "alert", "{why}" }
            }
        }
    }
}
