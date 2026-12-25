//! A caption with its Alt-key letter underlined.

use dioxus::prelude::*;

use crate::layout;

/// The words of a caption. The letter after `&` is underlined, as
/// Windows drew it; `####` is filled in with "Campaign".
#[component]
pub fn Caption(
    /// The caption as the original form has it.
    text: String,
) -> Element {
    let filled = layout::filled(&text);
    let (before, letter, after) = layout::caption_parts(&filled);
    rsx! {
        "{before}"
        if let Some(letter) = letter {
            u { "{letter}" }
        }
        "{after}"
    }
}
