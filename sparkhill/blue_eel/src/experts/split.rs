//! The experts' pages as their own small download (standards decision
//! 0044 item 5): the release splits the app's wasm with Dioxus 0.7's
//! wasm splitter, so a learner never downloads the experts' views, glyph
//! editor, lab and the rest. The experts' routes stay in the main module
//! with their head, and fetch this one part the first time an adult opens
//! one of them.
//!
//! Off since 2026-12-23: the splitter dropped text the main module still
//! used and broke sign-in (`../issues/blue-eel-experts-lazy-bundle.md`).
//! Only a build with `dx bundle --wasm-split` and the `experts-split`
//! feature splits. `dx serve`, the tests and the
//! prerender (native) draw the frame straight away, with no loader: the
//! splitter's own stand-in for an unsplit build calls the function through
//! the C calling convention, which corrupts its argument off wasm.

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
#[cfg(all(feature = "experts-split", target_arch = "wasm32"))]
static EXPERTS: wasm_split::LazyLoader<Part, Element> =
    wasm_split::lazy_loader!(extern "experts" fn draw(part: Part) -> Element);

/// `part` once the experts' part has loaded: a short note while it
/// loads, and what to do if it can't.
#[cfg(all(feature = "experts-split", target_arch = "wasm32"))]
#[component]
pub fn ExpertsPart(part: Part) -> Element {
    let loaded = use_resource(|| async { EXPERTS.load().await });
    match loaded() {
        Some(true) => EXPERTS.call(part).unwrap_or_else(|_| failed()),
        Some(false) => failed(),
        None => loading(),
    }
}

/// Unsplit, the experts' part is in the one module already.
#[cfg(not(all(feature = "experts-split", target_arch = "wasm32")))]
#[component]
pub fn ExpertsPart(part: Part) -> Element {
    draw(part)
}

/// While the experts' part downloads.
#[cfg_attr(
    not(all(feature = "experts-split", target_arch = "wasm32")),
    allow(dead_code)
)]
fn loading() -> Element {
    rsx! {
        div { class: "manage-main",
            p { role: "status", "Loading the experts' pages…" }
        }
    }
}

/// The experts' part didn't arrive, such as on a dropped connection.
#[cfg_attr(
    not(all(feature = "experts-split", target_arch = "wasm32")),
    allow(dead_code)
)]
fn failed() -> Element {
    rsx! {
        div { class: "manage-main",
            section { class: "manage-card", role: "alert",
                h1 { "The experts' pages didn't load" }
                p { "Check the connection, then reload the page." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn the_loading_note_is_announced() {
        let html = render(loading);
        assert!(html.contains(r#"role="status""#));
        assert!(html.contains("Loading the experts"));
    }

    #[test]
    fn a_failed_load_says_what_to_do() {
        let html = render(failed);
        assert!(html.contains(r#"role="alert""#));
        assert!(html.contains("reload the page"));
    }
}
