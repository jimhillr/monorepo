//! The app's own small downloads (SPRK-013): the release splits the app's
//! wasm with Dioxus 0.7's wasm splitter, so a learner's first visit leaves
//! out what only a grown-up opens (`crate::grown_ups`) and the
//! experts' pages (`crate::experts::split`, standards decision 0044 item
//! 5). Each is fetched the first time someone opens it.
//!
//! Only a build with `dx bundle --wasm-split` and the `split` feature
//! splits. `dx serve`, the tests and the prerender (native) draw each part
//! straight away, with no loader: the splitter's own stand-in for an
//! unsplit build calls the function through the C calling convention,
//! which corrupts its argument off wasm.
//!
//! The splitter blanks, in the main file, the text only a part uses. It
//! goes by symbol, so when the linker stores one text inside another's
//! tail, blanking the longer one also blanks a shorter one the main file
//! still needs. That emptied Auth0's address and broke sign-in on
//! 2026-12-22. `build.rs` turns that merging off for a split build, and
//! `../blue_eel_cloudflare`'s release fails if any two texts still overlap
//! (`split_check`).
//!
//! The splitter can also put a whole part back into the main file, which
//! `src/low_numbers.rs` prevents and `split_check` looks for too.

#![cfg_attr(not(all(feature = "split", target_arch = "wasm32")), allow(dead_code))]

use dioxus::prelude::*;

/// While a part downloads. The splitter never says when a download fails
/// (its loader only logs it), so this also says what to do then.
pub fn loading() -> Element {
    rsx! {
        p { role: "status", class: "eel-plain eel-quiet eel-pad-8",
            "Loading… If this takes more than a few seconds, check the connection, then reload the page."
        }
    }
}

/// The part didn't arrive.
pub fn failed() -> Element {
    rsx! {
        p { role: "alert", class: "eel-failed eel-pad-8",
            "This part of Blue Eel didn't load. Check the connection, then reload the page."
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
    fn the_loading_note_is_announced_and_says_what_to_do() {
        let html = render(loading);
        assert!(html.contains(r#"role="status""#));
        assert!(html.contains("reload the page"));
    }

    #[test]
    fn a_failed_load_says_what_to_do() {
        let html = render(failed);
        assert!(html.contains(r#"role="alert""#));
        assert!(html.contains("reload the page"));
    }
}
