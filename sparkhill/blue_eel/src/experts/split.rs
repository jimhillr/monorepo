//! The experts' pages as their own small download (standards decision
//! 0044 item 5), so a learner never downloads the experts' views, glyph
//! editor, lab and the rest. The experts' routes stay in the main module
//! with their head, and fetch this one part the first time an adult opens
//! one of them. `crate::parts` says how the release splits.

use super::access::Access;
use super::practice_note::{PracticeNote, PracticeNoteProps};
use super::views::{Page, Shell};
use dioxus::prelude::*;

/// What the split part draws.
#[derive(Clone, PartialEq)]
pub enum Part {
    /// The experts' pages.
    Pages(Frame),
    /// The box a note on the practice is written in, on a practice page.
    Note(PracticeNoteProps),
}

/// The experts' frame and the page open in it.
#[derive(Clone, PartialEq)]
pub struct Frame {
    pub access: Access,
    pub page: Page,
    pub on_sign_in: EventHandler<()>,
    pub on_sign_out: EventHandler<()>,
}

/// The one way in to everything the split part holds. `Shell` and
/// `PracticeNote` are their own components, so their hooks live in their
/// own scopes, not in [`ExpertsPart`]'s.
fn draw(part: Part) -> Element {
    match part {
        Part::Pages(frame) => rsx! {
            Shell {
                access: frame.access,
                page: frame.page,
                on_sign_in: frame.on_sign_in,
                on_sign_out: frame.on_sign_out,
            }
        },
        Part::Note(note) => rsx! { PracticeNote { ..note } },
    }
}

/// The experts' part, fetched from its own wasm file on first use.
#[cfg(all(feature = "split", target_arch = "wasm32"))]
static EXPERTS: wasm_split::LazyLoader<Part, Element> =
    wasm_split::lazy_loader!(extern "experts" fn draw(part: Part) -> Element);

/// `part` once the experts' part has loaded: a short note while it
/// loads, and what to do if it can't.
#[cfg(all(feature = "split", target_arch = "wasm32"))]
#[component]
pub fn ExpertsPart(part: Part) -> Element {
    let loaded = use_resource(|| async { EXPERTS.load().await });
    match loaded() {
        Some(true) => EXPERTS
            .call(part)
            .unwrap_or_else(|_| crate::parts::failed()),
        Some(false) => crate::parts::failed(),
        None => crate::parts::loading(),
    }
}

/// Unsplit, the experts' part is in the one module already.
#[cfg(not(all(feature = "split", target_arch = "wasm32")))]
#[component]
pub fn ExpertsPart(part: Part) -> Element {
    draw(part)
}
