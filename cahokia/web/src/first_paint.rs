//! The page before the app runs (WEB-201, WEB-306). Release writes each
//! page's HTML into `#first-paint` (`site.rs`), so it shows at once; when the
//! app has drawn the same page, this takes the copy away. The two swap in one
//! step, so nothing blinks: while the copy is there, `header.css` keeps the
//! app's own page hidden.

/// Shows the app's page in place of the copy.
#[cfg(target_arch = "wasm32")]
pub fn done() {
    let document = web_sys::window().and_then(|window| window.document());
    if let Some(copy) = document.and_then(|document| document.get_element_by_id("first-paint")) {
        copy.remove();
    }
}

/// Outside a browser there is no copy.
#[cfg(not(target_arch = "wasm32"))]
pub fn done() {}
