//! The page's words before the app runs (WEB-201, WEB-306). Release writes
//! each page's HTML into `#first-paint` (`site.rs`), so it reads at once;
//! once the app has drawn the same page, this takes the copy away. The two
//! swap in one step, so nothing blinks: while the copy is there,
//! `header.css` keeps the app's own page hidden.

/// The class of the words shown while a page's own words are on their way.
/// The copy stays until they have arrived.
pub const WAITING_CLASS: &str = "is-waiting";

/// Shows the app's page in place of the copy, unless the app is still
/// waiting for the page's words.
#[cfg(target_arch = "wasm32")]
pub fn done() {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if let Ok(None) = document.query_selector(&format!("#main .{WAITING_CLASS}"))
        && let Some(copy) = document.get_element_by_id("first-paint")
    {
        copy.remove();
    }
}

/// Outside a browser there is no copy.
#[cfg(not(target_arch = "wasm32"))]
pub fn done() {}
